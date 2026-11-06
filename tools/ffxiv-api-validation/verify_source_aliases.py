#!/usr/bin/env python3
"""Verify one genuine source-field alias through the production generator."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
from pathlib import Path
from typing import Any


PRIMITIVES = {
    "bool": ("bool", 1, True), "byte": ("u8", 1, False), "sbyte": ("i8", 1, False),
    "short": ("i16", 2, False), "ushort": ("u16", 2, False), "int": ("i32", 4, False),
    "uint": ("u32", 4, False), "long": ("i64", 8, False), "ulong": ("u64", 8, False),
    "float": ("f32", 4, False), "double": ("f64", 8, False), "char": ("u16", 2, False),
}
ALIASES = {
    "System.Boolean": "bool", "System.Byte": "byte", "System.SByte": "sbyte",
    "System.Int16": "short", "System.UInt16": "ushort", "System.Int32": "int",
    "System.UInt32": "uint", "System.Int64": "long", "System.UInt64": "ulong",
    "System.Single": "float", "System.Double": "double", "System.Char": "char",
}
RELEVANT_ENV = ("PATH", "DOTNET_ROOT", "WINEPREFIX", "WINEARCH", "RUSTFLAGS", "RUSTUP_TOOLCHAIN", "HOME")


def canonical(value: str) -> str:
    return ALIASES.get(value.replace("global::", "").strip(), value.replace("global::", "").strip())


def sha_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def sha_text(value: str) -> str:
    return sha_bytes(value.encode("utf-8"))


def sha_file(path: Path) -> str:
    return sha_bytes(path.read_bytes())


def is_sha(value: Any) -> bool:
    return isinstance(value, str) and re.fullmatch(r"[0-9a-fA-F]{64}", value) is not None


def source_file(clone: Path, source_path: str) -> Path:
    relative = Path(source_path.replace("/", os.sep))
    direct = clone / relative
    if direct.is_file():
        return direct
    matches = [p for p in clone.rglob(relative.name) if p.as_posix().endswith(relative.as_posix())]
    if len(matches) != 1:
        raise RuntimeError(f"source path is not uniquely resolvable: {source_path}")
    return matches[0]


def body_text(path: Path, line: int) -> str:
    """Read only the retained direct-arrow body form, with original trivia.

    Roslyn's Extraction.Body uses ExpressionBodySyntax.ToFullString().  This
    verifier intentionally supports only the known one-line ``=> expression;``
    family.  Other forms fail closed rather than pretending to parse C#.
    """
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    if line < 1 or line > len(lines):
        raise RuntimeError(f"body source line is out of range: {path}:{line}")
    source_line = lines[line - 1]
    arrow = source_line.find("=>")
    if arrow < 0:
        raise RuntimeError(f"unsupported non-arrow body at {path}:{line}")
    semi = source_line.find(";", arrow + 2)
    if semi < 0 or source_line[semi + 1:].strip() and not source_line[semi + 1:].lstrip().startswith("//"):
        raise RuntimeError(f"unsupported multiline/compound arrow body at {path}:{line}")
    return source_line[arrow:semi]


def source_field_declaration(path: Path, line: int, name: str, typ: str) -> int:
    """Bind the retained field record to its exact source declaration."""
    lines = path.read_text(encoding="utf-8").splitlines()
    if line < 1 or line > len(lines):
        raise RuntimeError(f"field source line is out of range: {path}:{line}")
    source_line = lines[line - 1]
    match = re.search(r"\b([A-Za-z_][A-Za-z0-9_.]*)\s+" + re.escape(name) + r"\s*;", source_line)
    if not match or canonical(match.group(1)) != canonical(typ):
        raise RuntimeError(f"exact source field declaration not found: {path}:{line}:{typ} {name}")
    offset = re.search(r"\bFieldOffset(?:Attribute)?\s*\(\s*(0[xX][0-9A-Fa-f]+|\d+)\s*\)", source_line)
    if not offset:
        raise RuntimeError(f"source field has no exact FieldOffset declaration: {path}:{line}:{name}")
    return int(offset.group(1), 0)


def member_maps(ir: dict[str, Any]) -> tuple[dict[str, dict[str, Any]], dict[str, dict[str, Any]], dict[str, dict[str, Any]]]:
    return (
        {x["id"]: x for x in ir.get("types", [])},
        {x["id"]: x for x in ir.get("members", [])},
        {x["memberId"]: x for x in ir.get("nativeHelperBodies", [])},
    )


def target_record(ir: dict[str, Any], clone: Path) -> dict[str, Any]:
    types, members, bodies = member_maps(ir)
    getter = next((m for m in ir.get("members", []) if m.get("name") == "get_IsPrefixTitle"), None)
    if getter is None:
        raise RuntimeError("NamePlateInfo.get_IsPrefixTitle is absent from retained IR")
    owner = types.get(getter.get("containingTypeId"))
    body = bodies.get(getter.get("id"))
    if owner is None or owner.get("name") != "NamePlateInfo" or body is None:
        raise RuntimeError("retained target owner/body identity is not NamePlateInfo")
    nodes = body.get("nodes", [])
    field = members.get(nodes[0].get("fieldId")) if len(nodes) == 1 else None
    reason = ""
    if getter.get("kind") != "Accessor" or getter.get("methodKind") != "PropertyGet" or getter.get("isStatic") or getter.get("parameters"):
        reason = "getter shape"
    elif getter.get("bindingKind", "none") != "none" or getter.get("origin") != "source":
        reason = "getter binding/origin"
    elif owner.get("origin") != "source" or owner.get("genericArity", 0) or owner.get("isGenericInstance"):
        reason = "owner origin/generic"
    elif body.get("memberId") != getter.get("id") or body.get("sourcePath") != getter.get("sourcePath") or body.get("sourceLine") != getter.get("sourceLine") or body.get("origin") != getter.get("origin"):
        reason = "body provenance"
    elif body.get("status") != "supported" or len(nodes) != 1 or nodes[0].get("nodeId") != "0" or nodes[0].get("kind") != "field-read" or nodes[0].get("children"):
        reason = "body node shape"
    elif field is None or field.get("id") != nodes[0].get("fieldId") or field.get("containingTypeId") != owner.get("id") or field.get("kind") != "Field" or field.get("isStatic") or field.get("constantValue") is not None:
        reason = "field identity"
    elif field.get("origin") != "source" or field.get("sourcePath") != owner.get("sourcePath") or field.get("sourceSha256") != owner.get("sourceSha256"):
        reason = "field provenance"
    elif not field.get("fieldOffsetVerified") or not isinstance(field.get("fieldOffset"), int) or field["fieldOffset"] < 0:
        reason = "field offset"
    elif canonical(field.get("type", "")) not in PRIMITIVES or canonical(field.get("type")) != canonical(field.get("typeShape")) or canonical(field.get("type")) != canonical(getter.get("type")) or canonical(getter.get("type")) != canonical(getter.get("returnType")) or canonical(getter.get("type")) != canonical(getter.get("typeShape")) or canonical(nodes[0].get("type", "")) != canonical(field.get("type")):
        reason = "primitive type identity"
    elif not is_sha(getter.get("bodySha256")) or getter.get("bodySha256") != body.get("bodySha256"):
        reason = "body hash identity"
    try:
        source = source_file(clone, owner["sourcePath"])
        source_hash = sha_bytes(source.read_bytes())
        for record in (owner, getter, field):
            if record.get("sourcePath") != owner.get("sourcePath") or record.get("sourceSha256") != source_hash or not record.get("sourceLine", 0) > 0:
                reason = "source hash/provenance"
        if not reason:
            expression = body_text(source, int(getter["sourceLine"]))
            direct = re.fullmatch(r"=>\s*(?:this\.)?([A-Za-z_][A-Za-z0-9_]*)\s*", expression)
            if not direct or direct.group(1) != field.get("name"):
                reason = "source body field identity"
            elif sha_text(expression) != getter.get("bodySha256"):
                reason = "Roslyn body hash"
            elif source_field_declaration(source, int(field["sourceLine"]), field["name"], field["type"]) != field["fieldOffset"]:
                reason = "source field offset"
    except Exception as exc:
        reason = str(exc)
    extent = owner.get("effectiveSize")
    size = PRIMITIVES[canonical(field.get("type", ""))][1] if field and canonical(field.get("type", "")) in PRIMITIVES else 0
    if not reason and (not isinstance(extent, int) or extent <= 0 or field["fieldOffset"] + size > extent):
        reason = "owner extent"
    if reason:
        raise RuntimeError(f"genuine target rejected: {reason}")
    rust_type, size, boolean = PRIMITIVES[canonical(field["type"])]
    return {"member": getter, "owner": owner, "field": field, "body": body, "rustType": rust_type, "size": size, "boolean": boolean}


def family_metric(ir: dict[str, Any]) -> int:
    """Count exact IR-shaped source aliases without claiming source execution."""
    types, members, bodies = member_maps(ir)
    total = 0
    for member in ir.get("members", []):
        owner = types.get(member.get("containingTypeId"))
        body = bodies.get(member.get("id"))
        nodes = body.get("nodes", []) if body else []
        field = members.get(nodes[0].get("fieldId")) if len(nodes) == 1 else None
        if (member.get("kind") == "Accessor" and member.get("methodKind") == "PropertyGet" and member.get("name", "").startswith("get_") and not member.get("isStatic") and not member.get("parameters") and member.get("bindingKind", "none") == "none" and member.get("origin") == "source" and owner and owner.get("origin") == "source" and not owner.get("genericArity", 0) and not owner.get("isGenericInstance") and body and body.get("status") == "supported" and len(nodes) == 1 and nodes[0].get("nodeId") == "0" and nodes[0].get("kind") == "field-read" and not nodes[0].get("children") and field and field.get("containingTypeId") == owner.get("id") and field.get("kind") == "Field" and not field.get("isStatic") and field.get("constantValue") is None and field.get("fieldOffsetVerified") and isinstance(field.get("fieldOffset"), int) and canonical(field.get("type", "")) in PRIMITIVES and canonical(field.get("type")) == canonical(field.get("typeShape")) and canonical(field.get("type")) == canonical(member.get("type")) and canonical(member.get("type")) == canonical(member.get("returnType")) and canonical(member.get("type")) == canonical(member.get("typeShape")) and canonical(nodes[0].get("type", "")) == canonical(field.get("type"))):
            total += 1
    return total


def build_slice(ir: dict[str, Any], target: dict[str, Any]) -> dict[str, Any]:
    """Retain exact records for the owner and recursively required type IDs."""
    types, members, _ = member_maps(ir)
    selected_types: set[str] = {target["owner"]["id"]}
    queue = [target["owner"]["id"]]
    while queue:
        type_id = queue.pop()
        record = types[type_id]
        for dependency in record.get("baseTypes", []) + [x.get("targetId") for x in record.get("dependencyEdges", []) if x.get("targetId")]:
            if dependency in types and dependency not in selected_types:
                selected_types.add(dependency)
                queue.append(dependency)
    selected_members = [m for m in ir.get("members", []) if m.get("containingTypeId") in selected_types and (m.get("kind") == "Field" or m.get("id") == target["member"]["id"])]
    selected_ids = {m["id"] for m in selected_members}
    selected_bodies = [b for b in ir.get("nativeHelperBodies", []) if b.get("memberId") in selected_ids]
    source_paths = {x.get("sourcePath") for x in list(types.values()) + selected_members if x.get("sourcePath")}
    result = {key: value for key, value in ir.items() if key not in {"types", "members", "nativeHelperBodies", "sources", "closedGenericLayouts"}}
    result["types"] = [types[x] for x in sorted(selected_types)]
    result["members"] = selected_members
    result["nativeHelperBodies"] = selected_bodies
    result["sources"] = [x for x in ir.get("sources", []) if x.get("path") in source_paths]
    result["closedGenericLayouts"] = [x for x in ir.get("closedGenericLayouts", []) if x.get("typeId") in selected_types]
    return result


def run_command(command: list[str], cwd: Path, stem: Path, timeout: int) -> dict[str, Any]:
    env = {key: os.environ.get(key, "") for key in RELEVANT_ENV}
    rendered = subprocess.list2cmdline([str(x) for x in command])
    process = subprocess.Popen(command, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    try:
        stdout, stderr = process.communicate(timeout=timeout)
        exit_code = process.returncode
        timed_out = False
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            stdout, stderr = process.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            stdout, stderr = process.communicate()
        exit_code = None
        timed_out = True
    result = {"command": rendered, "cwd": str(cwd), "environment": env, "exit": exit_code, "timeout": timeout, "timedOut": timed_out, "stdout": stdout, "stderr": stderr}
    stem.with_suffix(".stdout").write_text(stdout)
    stem.with_suffix(".stderr").write_text(stderr)
    return result


def generator_command(generator: Path, ir: Path, output: Path, clone: Path) -> list[str]:
    prefix = ["dotnet", str(generator)] if generator.suffix.lower() == ".dll" else [str(generator)]
    return prefix + ["--ir", str(ir), "--clone", str(clone), "--emit", "--skip-rust-check", "--output", str(output)]


def coverage(output: Path, member_id: str) -> tuple[dict[str, Any], int]:
    document = json.loads((output / "coverage.json").read_text(encoding="utf-8"))
    return next(x for x in document["members"] if x.get("id") == member_id), sum(x.get("reason") == "exact-source-field-alias" for x in document["members"])


def emitted_alias(output: Path, source_name: str) -> tuple[Path, str, str]:
    needle = f"source-name: {source_name}"
    for path in (output / "rust").rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        match = re.search(r"#\[inline\]\s+pub fn\s+([A-Za-z0-9_]+_from_bytes)\s*\(bytes: &\[u8\]\)", text)
        if match and needle in text[max(0, match.start() - 500):match.end() + 500]:
            return path, text, match.group(1)
    raise RuntimeError(f"emitted alias source-name not found: {source_name}")


def runtime_harness(output: Path, selected: list[dict[str, Any]]) -> str:
    client_mod = (output / "rust" / "src" / "native" / "client" / "mod.rs").resolve()
    interop_mod = (output / "rust" / "src" / "native" / "interop" / "mod.rs").resolve()
    if not client_mod.is_file() or not interop_mod.is_file():
        raise RuntimeError("production output has no genuine client module")
    paths = []
    tests = ["#[test]\nfn source_alias_body_executes() {", "    let mut bytes = vec![0xA5u8; 0x260];"]
    for record in selected:
        _, _, method = emitted_alias(output, record["member"]["name"])
        # Keep the generated owner and dependencies unchanged; only this test
        # crate imports the actual generated native module tree.
        owner_path = None
        for path in (output / "rust").rglob("*.rs"):
            text = path.read_text(encoding="utf-8")
            if f"pub fn {method}" in text and f"source-name: {record['member']['name']}" in text:
                m = re.search(r"impl\s+(crate::native::[A-Za-z0-9_:]+" + re.escape(record["owner"]["name"]) + r")\s*\{", text)
                if m:
                    owner_path = m.group(1).replace("crate::native::", "native::")
                    break
        if owner_path is None:
            raise RuntimeError(f"genuine owner path for {record['member']['name']} is absent")
        off, end = record["field"]["fieldOffset"], record["field"]["fieldOffset"] + record["size"]
        tests.append(f"    bytes[{off}] = 0;")
        if record["boolean"]:
            tests.append(f"    assert_eq!({owner_path}::{method}(&bytes), Some(false));")
            for value in (1, 2, 255):
                tests += [f"    bytes[{off}] = {value};", f"    assert_eq!({owner_path}::{method}(&bytes), Some(true));"]
        else:
            value = {"f32": "1.25f32", "f64": "1.25f64", "i32": "-123456i32", "u32": "0x5Au32"}[record["rustType"]]
            tests += [f"    bytes[{off}..{end}].copy_from_slice(({value}).to_ne_bytes().as_ref());", f"    assert_eq!({owner_path}::{method}(&bytes), Some({value}));"]
        if off:
            tests += [f"    bytes[{off - 1}] = 0;", f"    assert!({owner_path}::{method}(&bytes).is_some());"]
        tests += [f"    assert!({owner_path}::{method}(&bytes[..{off}]).is_none());", f"    assert!({owner_path}::{method}(&bytes[..{max(off, end - 1)}]).is_none());"]
    tests += ["    println!(\"SOURCE_ALIAS_BODY_EXECUTED\");", "}"]
    # Import the generated client tree directly.  The generated support module
    # is an external crate facade and is intentionally not part of this
    # standalone ABI test; no generated declaration or owner is rewritten.
    return f'#![allow(dead_code, unused_imports)]\nmod native {{\n#[path = "{client_mod}"]\npub mod client;\n#[path = "{interop_mod}"]\npub mod interop;\n}}\n' + "\n".join(tests) + "\n"


def mutate_input(slice_ir: dict[str, Any], target: dict[str, Any], mutation: str) -> dict[str, Any]:
    import copy
    value = copy.deepcopy(slice_ir)
    member = next(x for x in value["members"] if x["id"] == target["member"]["id"])
    body = next(x for x in value["nativeHelperBodies"] if x["memberId"] == target["member"]["id"])
    field = next(x for x in value["members"] if x["id"] == target["field"]["id"])
    if mutation == "empty-nodes": body["nodes"] = []
    elif mutation == "unverified-offset": field["fieldOffsetVerified"] = False
    elif mutation == "body-hash-mismatch": member["bodySha256"] = "0" * 64
    elif mutation == "same-owner-field":
        replacement = next((x for x in value["members"] if x.get("containingTypeId") == target["owner"]["id"] and x.get("name") == "IsDirty"), None)
        if replacement is None:
            raise RuntimeError("same-owner mutation field is absent")
        body["nodes"][0]["fieldId"] = replacement["id"]
    elif mutation == "in-bounds-offset": field["fieldOffset"] = 0
    else: raise ValueError(mutation)
    return value


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ir", required=True, type=Path)
    parser.add_argument("--clone", required=True, type=Path)
    parser.add_argument("--generator", required=True, type=Path)
    parser.add_argument("--baseline-generator", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--wine", default="wine")
    parser.add_argument("--target", default="x86_64-pc-windows-gnu")
    args = parser.parse_args()
    summary: dict[str, Any] = {"status": "failed", "commands": [], "inputs": {key: str(getattr(args, key)) for key in ("ir", "clone", "generator", "baseline_generator", "output")}}
    summary_written = False
    try:
        if not args.ir.is_file() or not args.clone.is_dir() or not args.generator.is_file() or not args.baseline_generator.is_file():
            raise RuntimeError("all explicit input paths must exist")
        if args.output.exists() and any(args.output.iterdir()):
            raise RuntimeError("output destination must be new and empty; refusing destructive cleanup")
        args.output.mkdir(parents=True, exist_ok=True)
        summary_written = True
        summary["inputHashes"] = {"irSha256": sha_file(args.ir), "generatorSha256": sha_file(args.generator), "baselineGeneratorSha256": sha_file(args.baseline_generator), "verifierSha256": sha_file(Path(__file__).resolve())}
        ir = json.loads(args.ir.read_text(encoding="utf-8"))
        if ir.get("schemaVersion") != 2:
            raise RuntimeError("IR schema is not v2")
        git_result = run_command(["git", "rev-parse", "HEAD"], args.clone, args.output / "source-git", 30)
        summary["commands"].append(git_result)
        if git_result["exit"] != 0:
            raise RuntimeError("unable to verify pinned clone commit")
        commit = git_result["stdout"].strip()
        if ir.get("cloneCommit") and ir["cloneCommit"] != commit:
            raise RuntimeError(f"clone commit mismatch: {commit} != {ir['cloneCommit']}")
        target = target_record(ir, args.clone)
        sliced = build_slice(ir, target)
        slice_path = args.output / "target-slice.ir.v2.json"
        slice_path.write_text(json.dumps(sliced, indent=2) + "\n", encoding="utf-8")
        summary["sourceEvidence"] = {"path": target["owner"]["sourcePath"], "sha256": target["owner"]["sourceSha256"], "bodySha256": target["body"]["bodySha256"], "field": target["field"]["id"], "node": target["body"]["nodes"][0], "fieldOffset": target["field"]["fieldOffset"], "sliceSha256": sha_bytes(slice_path.read_bytes())}
        summary["metrics"] = {"sourceAliasFamilyStructuralEligible": family_metric(ir), "semanticCaptureEligible": ir.get("semanticCapture", {}).get("eligibleHelpers"), "sliceMembers": len(sliced.get("members", [])), "sliceTypes": len(sliced.get("types", []))}
        runs = {}
        for label, generator in (("baseline", args.baseline_generator), ("current", args.generator)):
            out = args.output / label
            out.mkdir()
            result = run_command(generator_command(generator, slice_path, out, args.clone), Path.cwd(), args.output / label, 300)
            summary["commands"].append(result)
            if result["exit"] != 0:
                raise RuntimeError(f"{label} generator failed")
            record, alias_count = coverage(out, target["member"]["id"])
            runs[label] = {"coverage": record, "exactAliasCount": alias_count, "output": str(out)}
            if label == "current":
                emitted_path, emitted_text, emitted_method = emitted_alias(out, target["member"]["name"])
                method_start = emitted_text.find(f"pub fn {emitted_method}")
                runs[label]["emittedAliasFileSha256"] = sha_bytes(emitted_path.read_bytes())
                runs[label]["emittedAliasSnippetSha256"] = sha_text(emitted_text[method_start:method_start + 300])
        if runs["baseline"]["coverage"].get("status") == "emitted" or runs["baseline"]["exactAliasCount"] != 0:
            raise RuntimeError("baseline unexpectedly emitted source alias")
        if runs["current"]["coverage"].get("status") != "emitted" or runs["current"]["coverage"].get("reason") != "exact-source-field-alias" or runs["current"]["exactAliasCount"] != 1:
            raise RuntimeError("current did not emit exactly the selected source alias")
        summary["generatorRuns"] = runs
        summary["exactAliasDelta"] = runs["current"]["exactAliasCount"] - runs["baseline"]["exactAliasCount"]
        selected = [target]
        harness_path = args.output / "runtime.rs"
        harness_path.write_text(runtime_harness(args.output / "current", selected), encoding="utf-8")
        exe = args.output / "runtime.exe"
        compile_result = run_command([args.rustc, "--edition", "2021", "--test", "--target", args.target, str(harness_path), "-o", str(exe)], Path.cwd(), args.output / "rustc", 180)
        summary["commands"].append(compile_result)
        if compile_result["exit"] != 0:
            raise RuntimeError("GNU Windows rustc compile failed")
        wine_result = run_command([args.wine, str(exe), "--nocapture"], Path.cwd(), args.output / "wine", 120)
        summary["commands"].append(wine_result)
        if wine_result["exit"] != 0 or (wine_result["stdout"] + wine_result["stderr"]).count("SOURCE_ALIAS_BODY_EXECUTED") != 1:
            raise RuntimeError("positive Wine execution failed/body marker absent")
        summary["runtime"] = {"compile": "passed", "wine": "passed", "bodyMarker": True}
        negatives = {}
        for mutation in ("empty-nodes", "unverified-offset", "body-hash-mismatch", "same-owner-field", "in-bounds-offset"):
            mutated = mutate_input(sliced, target, mutation)
            try:
                target_record(mutated, args.clone)
            except RuntimeError:
                negatives[mutation] = {"status": "rejected", "evidence": "independent-target-validator", "reason": "structural verifier rejected mutation"}
            else:
                raise RuntimeError(f"input mutation was accepted: {mutation}")
        summary["inputNegatives"] = negatives
        mutant = args.output / "body-mutant"
        shutil.copytree(args.output / "current", mutant)
        path, text, method = emitted_alias(mutant, target["member"]["name"])
        old = "!= 0"
        position = text.find(f"pub fn {method}")
        changed = text.find(old, position)
        if position < 0 or changed < 0:
            raise RuntimeError("actual emitted bool body was not found for mutation")
        path.write_text(text[:changed] + "== 0" + text[changed + len(old):], encoding="utf-8")
        mutant_harness = args.output / "body-mutant.rs"
        mutant_harness.write_text(runtime_harness(mutant, selected), encoding="utf-8")
        mutant_exe = args.output / "body-mutant.exe"
        mutant_compile = run_command([args.rustc, "--edition", "2021", "--test", "--target", args.target, str(mutant_harness), "-o", str(mutant_exe)], Path.cwd(), args.output / "body-mutant-rustc", 180)
        summary["commands"].append(mutant_compile)
        if mutant_compile["exit"] != 0:
            raise RuntimeError("body mutant did not compile")
        mutant_wine = run_command([args.wine, str(mutant_exe), "--nocapture"], Path.cwd(), args.output / "body-mutant-wine", 120)
        summary["commands"].append(mutant_wine)
        mutant_output = mutant_wine["stdout"] + mutant_wine["stderr"]
        assertion_failed = mutant_wine["exit"] == 101 and ("assertion `left == right` failed" in mutant_output or "test result: FAILED" in mutant_output)
        summary["bodyMutant"] = {"compileExit": mutant_compile["exit"], "wineExit": mutant_wine["exit"], "assertionsFailed": assertion_failed}
        if not assertion_failed:
            raise RuntimeError("corrupted emitted body unexpectedly passed positive assertions")
        summary["status"] = "passed"
    except Exception as exc:
        summary["error"] = str(exc)
        summary["status"] = "blocked-or-failed"
    finally:
        if summary_written:
            (args.output / "summary.json").write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2, sort_keys=True))
    return 0 if summary["status"] == "passed" else 2


if __name__ == "__main__":
    sys.exit(main())
