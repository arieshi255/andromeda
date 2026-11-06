#!/usr/bin/env python3
"""Independent evidence lane for the 46 source-owned primitive constants."""

from __future__ import annotations

import argparse
import copy
import hashlib
import json
import os
import re
import shutil
import signal
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any

PRIMITIVES = {
    "byte": ("u8", 0, 255), "sbyte": ("i8", -(1 << 7), (1 << 7) - 1),
    "short": ("i16", -(1 << 15), (1 << 15) - 1), "ushort": ("u16", 0, (1 << 16) - 1),
    "int": ("i32", -(1 << 31), (1 << 31) - 1), "uint": ("u32", 0, (1 << 32) - 1),
    "long": ("i64", -(1 << 63), (1 << 63) - 1), "ulong": ("u64", 0, (1 << 64) - 1),
    "float": ("f32", None, None), "double": ("f64", None, None), "bool": ("bool", None, None),
}
ALIASES = {"System." + name: name for name in PRIMITIVES}
ENV_KEYS = ("PATH", "HOME", "DOTNET_ROOT", "RUSTUP_TOOLCHAIN", "RUSTFLAGS", "WINEPREFIX", "WINEARCH")


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha_file(path: Path) -> str:
    return sha(path.read_bytes())


def canon(value: str) -> str:
    value = value.replace("global::", "").strip()
    return ALIASES.get(value, value)


def numeric_bits(typ: str, value: str) -> tuple[int, str]:
    typ = canon(typ)
    if typ in PRIMITIVES and typ not in ("float", "double", "bool"):
        if not re.fullmatch(r"[+-]?\d+", value):
            raise RuntimeError(f"non-decimal IR integer constant: {value}")
        integer = int(value, 10)
        lo, hi = PRIMITIVES[typ][1:]
        if integer < lo or integer > hi:
            raise RuntimeError(f"IR integer out of range: {value} for {typ}")
        return integer, str(integer)
    if typ in ("float", "double"):
        if not re.fullmatch(r"[+-]?(?:(?:\d+(?:\.\d*)?)|(?:\.\d+))(?:[eE][+-]?\d+)?", value):
            raise RuntimeError(f"non-literal IR float constant: {value}")
        parsed = float(value)
        if not (parsed == parsed and abs(parsed) != float("inf")):
            raise RuntimeError(f"non-finite IR float constant: {value}")
        if typ == "float":
            return struct.unpack("<I", struct.pack("<f", parsed))[0], f"{struct.unpack('<f', struct.pack('<f', parsed))[0].hex()}f32"
        return struct.unpack("<Q", struct.pack("<d", parsed))[0], f"{parsed.hex()}f64"
    raise RuntimeError(f"unsupported primitive for evidence: {typ}")


def clone_source(clone: Path, member: dict[str, Any], owner: dict[str, Any]) -> tuple[Path, str]:
    source_path = member["sourcePath"]
    direct = clone / source_path
    if direct.is_file():
        return direct, "direct-clone-source"
    raise RuntimeError(f"source file is not available in pinned clone: {source_path}")


def declaration(source: Path, name: str, typ: str, line_number: int) -> tuple[int, str]:
    lines = source.read_text(encoding="utf-8").splitlines()
    if line_number < 1 or line_number > len(lines):
        raise RuntimeError(f"source declaration line is out of range: {source}:{line_number}")
    line = lines[line_number - 1]
    type_pattern = re.escape(typ)
    match = re.search(r"\bconst\s+(?:global::)?" + type_pattern + r"\s+" + re.escape(name) + r"\s*=\s*([^;]+)\s*;", line)
    if not match:
        raise RuntimeError(f"exact source declaration not found: {source}:{line_number}:{typ} {name}")
    return line_number, match.group(1).strip()


def source_expression_check(typ: str, expression: str, expected_bits: int) -> dict[str, Any]:
    """Check only direct numeric source literals; never evaluate C# expressions."""
    integer = canon(typ) not in ("float", "double")
    if integer:
        match = re.fullmatch(r"([+-]?(?:0[xX][0-9a-fA-F]+|\d+))[uUlL]*", expression.strip())
    else:
        match = re.fullmatch(r"([+-]?(?:(?:\d+(?:\.\d*)?)|(?:\.\d+))(?:[eE][+-]?\d+)?)[fFdD]?", expression.strip())
    if not match:
        return {
            "kind": "complex-expression",
            "independentlyEvaluated": False,
            "parity": "IR-value-only",
        }
    literal = match.group(1)
    if integer:
        parsed = int(literal, 16 if literal.lower().lstrip("+-").startswith("0x") else 10)
        actual_bits = parsed
    else:
        parsed = float(literal)
        actual_bits = struct.unpack("<I", struct.pack("<f", parsed))[0] if canon(typ) == "float" else struct.unpack("<Q", struct.pack("<d", parsed))[0]
    if actual_bits != expected_bits:
        raise RuntimeError(f"direct source literal disagrees with IR: {typ} {expression} != {expected_bits}")
    return {
        "kind": "direct-literal",
        "independentlyEvaluated": True,
        "parity": "source-literal-equals-IR",
    }


def records(ir: dict[str, Any], clone: Path) -> list[dict[str, Any]]:
    types = {x["id"]: x for x in ir.get("types", [])}
    result = []
    for member in ir.get("members", []):
        owner = types.get(member.get("containingTypeId"))
        if member.get("kind") != "Field" or member.get("constantValue") is None or member.get("origin") != "source" or not member.get("isStatic") or not owner or owner.get("kind") == "enum":
            continue
        typ = canon(member.get("type", ""))
        if typ not in PRIMITIVES or canon(member.get("typeShape", "")) != typ or member.get("bindingKind", "none") != "none" or not is_sha(member.get("sourceSha256")) or member.get("sourcePath") != owner.get("sourcePath") or member.get("sourceSha256") != owner.get("sourceSha256"):
            raise RuntimeError(f"constant failed exact IR eligibility: {member.get('id')}")
        expected_bits, _ = numeric_bits(typ, member["constantValue"])
        source, source_kind = clone_source(clone, member, owner)
        source_hash = sha_file(source)
        if sha_file(source).lower() != member["sourceSha256"].lower() or sha_file(source).lower() != owner["sourceSha256"].lower():
            raise RuntimeError(f"retained clone source hash mismatch: {member['id']}")
        line, expression = declaration(source, member["name"], typ, member["sourceLine"])
        expression_check = source_expression_check(typ, expression, expected_bits)
        withheld = bool(owner.get("genericArity", 0) or owner.get("isGenericInstance"))
        result.append({"member": member, "owner": owner, "type": typ, "rustType": PRIMITIVES[typ][0], "expectedBits": expected_bits, "source": str(source), "sourceKind": source_kind, "cloneSourceSha256": source_hash, "sourceDeclarationLine": line, "sourceExpression": expression, "sourceExpressionCheck": expression_check, "eligible": not withheld, "withheldReason": "generic-owner" if withheld else ""})
    if len(result) != 46:
        raise RuntimeError(f"expected 46 source primitive constants, found {len(result)}")
    return result


def make_slice(ir: dict[str, Any], selected: list[dict[str, Any]]) -> dict[str, Any]:
    types, members, _ = ({x["id"]: x for x in ir.get("types", [])}, {x["id"]: x for x in ir.get("members", [])}, {})
    selected_types = {x["owner"]["id"] for x in selected}
    queue = list(selected_types)
    while queue:
        type_id = queue.pop()
        owner = types[type_id]
        deps = owner.get("baseTypes", []) + [edge.get("targetId") for edge in owner.get("dependencyEdges", [])]
        for dep in deps:
            if dep in types and dep not in selected_types:
                selected_types.add(dep)
                queue.append(dep)
    # Keep only genuine field records.  The runtime witness needs generated
    # owners and their by-value type dependencies, not unrelated callable
    # bodies that pull in the production support/binding graph.
    selected_members = [m for m in ir.get("members", []) if m.get("containingTypeId") in selected_types and m.get("kind") == "Field"]
    paths = {x.get("sourcePath") for x in [types[x] for x in selected_types] + selected_members if x.get("sourcePath")}
    out = {key: value for key, value in ir.items() if key not in {"types", "members", "nativeHelperBodies", "sources", "closedGenericLayouts"}}
    out["types"] = [types[x] for x in sorted(selected_types)]
    out["members"] = selected_members
    out["nativeHelperBodies"] = []
    out["sources"] = [source for source in ir.get("sources", []) if source.get("path") in paths]
    out["closedGenericLayouts"] = [x for x in ir.get("closedGenericLayouts", []) if x.get("typeId") in selected_types]
    return out


def is_sha(value: Any) -> bool:
    return isinstance(value, str) and re.fullmatch(r"[0-9a-fA-F]{64}", value) is not None


def run(command: list[str], cwd: Path, log: Path, timeout: int) -> dict[str, Any]:
    process = subprocess.Popen(command, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    timed_out = False
    try:
        stdout, stderr = process.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        timed_out = True
        os.killpg(process.pid, signal.SIGTERM)
        try:
            stdout, stderr = process.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            stdout, stderr = process.communicate()
    result = {"command": subprocess.list2cmdline([str(x) for x in command]), "cwd": str(cwd), "environment": {key: os.environ.get(key, "") for key in ENV_KEYS}, "exit": None if timed_out else process.returncode, "timedOut": timed_out, "timeout": timeout, "stdout": stdout, "stderr": stderr}
    log.with_suffix(".stdout").write_text(stdout)
    log.with_suffix(".stderr").write_text(stderr)
    return result


def generator_command(path: Path, ir: Path, output: Path, clone: Path) -> list[str]:
    prefix = ["dotnet", str(path)] if path.suffix.lower() == ".dll" else [str(path)]
    return prefix + ["--ir", str(ir), "--clone", str(clone), "--emit", "--skip-rust-check", "--output", str(output)]


def coverage(output: Path) -> dict[str, Any]:
    return json.loads((output / "coverage.json").read_text(encoding="utf-8"))


def source_constant(output: Path, record: dict[str, Any], coverage_record: dict[str, Any]) -> tuple[Path, str, str, str]:
    source_name = record["member"]["name"]
    owner_path = coverage_record.get("emittedPath") or coverage_record.get("rustPath")
    if not owner_path:
        raise RuntimeError(f"constant has no emitted owner path: {record['member']['id']}")
    needle = f"source-name: {source_name}"
    for path in (output / "rust").rglob("*.rs"):
        text = path.read_text(encoding="utf-8")
        if needle not in text:
            continue
        for owner_match in re.finditer(r"impl\s+" + re.escape(owner_path) + r"\s*\{", text):
            end = text.find("\n}", owner_match.end())
            segment = text[owner_match.end():] if end < 0 else text[owner_match.end():end]
            match = re.search(r"source-name: " + re.escape(source_name) + r".*?pub const\s+([A-Za-z_][A-Za-z0-9_]*)\s*:\s*([A-Za-z0-9_]+)\s*=\s*([^;]+);", segment, re.S)
            if match:
                return path, match.group(1), match.group(2), match.group(3).strip()
    raise RuntimeError(f"generated constant not found: {record['member']['id']}")


def rust_path(coverage_record: dict[str, Any], constant: str) -> str:
    return (coverage_record.get("emittedPath") or coverage_record["rustPath"]).replace("crate::", "") + "::" + constant


def harness(output: Path, runtime_records: list[tuple[dict[str, Any], dict[str, Any], str]]) -> str:
    native = output / "rust" / "src" / "native"
    modules = []
    for child in sorted(native.iterdir()):
        if child.is_dir() and child.name != "support" and (child / "mod.rs").is_file():
            modules.append(f'#[path = "{(child / "mod.rs").resolve()}"] pub mod {child.name};')
    tests = ["#[test]\nfn emitted_source_constants_execute() {", "    let mut count = 0u32;"]
    for record, cov, constant in runtime_records:
        typ = record["type"]
        path = rust_path(cov, constant)
        bits = record["expectedBits"]
        if typ == "float":
            tests.append(f"    assert_eq!({path}.to_bits(), {bits}u32);")
        elif typ == "double":
            tests.append(f"    assert_eq!({path}.to_bits(), {bits}u64);")
        else:
            tests.append(f"    assert_eq!({path}, {record['member']['constantValue']}{record['rustType']});")
        tests.append("    count += 1;")
    tests += ["    assert_eq!(count, %du32);" % len(runtime_records), "    println!(\"SOURCE_CONSTANTS_EXECUTED count={}\", count);", "}"]
    return "#![allow(dead_code, unused_imports)]\nmod native {\n" + "\n".join(modules) + "\n}\n" + "\n".join(tests) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("ir", "clone", "generator", "baseline-generator", "output"):
        parser.add_argument("--" + name, required=True, type=Path)
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--wine", default="wine")
    parser.add_argument("--target", default="x86_64-pc-windows-gnu")
    args = parser.parse_args()
    summary: dict[str, Any] = {"status": "failed", "commands": [], "inputs": {"ir": str(args.ir), "clone": str(args.clone), "generator": str(args.generator), "baselineGenerator": str(args.baseline_generator), "output": str(args.output)}}
    writable = False
    try:
        if not args.ir.is_file() or not args.clone.is_dir() or not args.generator.is_file() or not args.baseline_generator.is_file():
            raise RuntimeError("all explicit input paths must exist")
        if args.output.exists() and any(args.output.iterdir()):
            raise RuntimeError("output must be new and empty")
        args.output.mkdir(parents=True, exist_ok=True)
        writable = True
        summary["inputHashes"] = {"irSha256": sha_file(args.ir), "generatorSha256": sha_file(args.generator), "baselineGeneratorSha256": sha_file(args.baseline_generator), "verifierSha256": sha_file(Path(__file__).resolve())}
        ir = json.loads(args.ir.read_text(encoding="utf-8"))
        if ir.get("schemaVersion") != 2:
            raise RuntimeError("IR schema is not v2")
        clone_commit = run(["git", "rev-parse", "HEAD"], args.clone, args.output / "clone-git", 30)
        summary["commands"].append(clone_commit)
        expected_commit = ir.get("cloneCommit")
        actual_commit = clone_commit["stdout"].strip()
        if clone_commit["exit"] != 0 or not expected_commit or actual_commit != expected_commit:
            raise RuntimeError(f"pinned clone commit mismatch: {actual_commit} != {expected_commit}")
        summary["cloneCommit"] = {"expected": expected_commit, "actual": actual_commit}
        records_all = records(ir, args.clone)
        slice_ir = make_slice(ir, records_all)
        slice_path = args.output / "constants-slice.ir.v2.json"
        slice_path.write_text(json.dumps(slice_ir, indent=2) + "\n", encoding="utf-8")
        summary["metrics"] = {"genuineSourcePrimitiveConstants": len(records_all), "directSourceLiteralChecks": sum(record["sourceExpressionCheck"]["kind"] == "direct-literal" for record in records_all), "complexExpressionProvenanceOnly": sum(record["sourceExpressionCheck"]["kind"] == "complex-expression" for record in records_all), "sliceTypes": len(slice_ir["types"]), "sliceMembers": len(slice_ir["members"]), "sliceSha256": sha_file(slice_path)}
        summary["sourceExpressionSemantics"] = "Complex source expressions are retained as provenance and checked only for IR-value parity; this verifier does not independently evaluate C# expressions."
        runs: dict[str, Any] = {}
        cov_by_label: dict[str, dict[str, Any]] = {}
        for label, generator in (("baseline", args.baseline_generator), ("current", args.generator)):
            out = args.output / label
            out.mkdir()
            result = run(generator_command(generator, slice_path, out, args.clone), Path.cwd(), args.output / label, 300)
            summary["commands"].append(result)
            if result["exit"] != 0:
                raise RuntimeError(f"{label} generator failed")
            cov = coverage(out)
            cov_by_label[label] = cov
            exact = [x for x in cov["members"] if x.get("reason") == "source-associated-constant"]
            runs[label] = {"output": str(out), "sourceAssociatedConstantCount": len(exact)}
        if runs["baseline"]["sourceAssociatedConstantCount"] != 0:
            raise RuntimeError("baseline emitted source-associated constants")
        eligible = [record for record in records_all if record["eligible"]]
        withheld = [record for record in records_all if not record["eligible"]]
        if len(eligible) != 43 or len(withheld) != 3:
            raise RuntimeError(f"expected 43 eligible and 3 generic withheld constants, got {len(eligible)} and {len(withheld)}")
        if runs["current"]["sourceAssociatedConstantCount"] != len(eligible):
            raise RuntimeError(f"current emitted {runs['current']['sourceAssociatedConstantCount']} source-associated constants, expected {len(eligible)}")
        evidence = []
        for record in records_all:
            member_id = record["member"]["id"]
            current_cov = next(x for x in cov_by_label["current"]["members"] if x.get("id") == member_id)
            baseline_cov = next(x for x in cov_by_label["baseline"]["members"] if x.get("id") == member_id)
            if record["eligible"] and (current_cov.get("status") != "emitted-constant" or current_cov.get("reason") != "source-associated-constant" or baseline_cov.get("reason") == "source-associated-constant"):
                raise RuntimeError(f"baseline/current constant coverage mismatch: {member_id}")
            if not record["eligible"]:
                if current_cov.get("status") != "native-constant" or current_cov.get("reason") != "excluded-from-object-storage" or baseline_cov.get("status") != "native-constant":
                    raise RuntimeError(f"generic constant was not withheld: {member_id}")
                evidence.append({"id": member_id, "owner": record["owner"]["id"], "type": record["type"], "value": record["member"]["constantValue"], "sourcePath": record["member"]["sourcePath"], "sourceSha256": record["member"]["sourceSha256"], "cloneSource": record["source"], "cloneSourceSha256": record["cloneSourceSha256"], "sourceDeclarationLine": record["sourceDeclarationLine"], "sourceExpression": record["sourceExpression"], "sourceExpressionCheck": record["sourceExpressionCheck"], "withheldReason": record["withheldReason"]})
                continue
            path, name, rust_type, literal = source_constant(args.output / "current", record, current_cov)
            if rust_type != record["rustType"]:
                raise RuntimeError(f"generated Rust type mismatch: {member_id}")
            expected_bits = record["expectedBits"]
            if record["type"] in ("float", "double"):
                actual = float(literal.rsplit("_", 1)[0])
                actual_bits = struct.unpack("<I", struct.pack("<f", actual))[0] if record["type"] == "float" else struct.unpack("<Q", struct.pack("<d", actual))[0]
                if actual_bits != expected_bits:
                    raise RuntimeError(f"generated float bits mismatch: {member_id}")
            elif int(literal, 10) != int(record["member"]["constantValue"], 10):
                raise RuntimeError(f"generated integer mismatch: {member_id}")
            evidence.append({"id": member_id, "owner": record["owner"]["id"], "type": record["type"], "value": record["member"]["constantValue"], "sourcePath": record["member"]["sourcePath"], "sourceSha256": record["member"]["sourceSha256"], "cloneSource": record["source"], "cloneSourceSha256": record["cloneSourceSha256"], "sourceDeclarationLine": record["sourceDeclarationLine"], "sourceExpression": record["sourceExpression"], "sourceExpressionCheck": record["sourceExpressionCheck"], "rustPath": current_cov.get("emittedPath") or current_cov.get("rustPath"), "constant": name, "rustType": rust_type, "literal": literal, "generatedFile": str(path), "generatedFileSha256": sha_file(path), "expectedBits": expected_bits})
        summary["generatorRuns"] = runs
        summary["constants"] = evidence
        changed = []
        base_files = {p.relative_to(args.output / "baseline" / "rust"): p for p in (args.output / "baseline" / "rust").rglob("*.rs")}
        current_files = {p.relative_to(args.output / "current" / "rust"): p for p in (args.output / "current" / "rust").rglob("*.rs")}
        for relative in sorted(set(base_files) | set(current_files)):
            if relative not in base_files or relative not in current_files or sha_file(base_files[relative]) != sha_file(current_files[relative]):
                changed.append(str(relative))
                text = current_files[relative].read_text(encoding="utf-8") if relative in current_files else ""
        summary["generatedInfrastructure"] = {"changedRustFiles": changed}
        by_type = {}
        for record in eligible:
            if record["type"] not in by_type and record["type"] in {"int", "float", "byte", "ushort", "long"}:
                cov = next(x for x in cov_by_label["current"]["members"] if x.get("id") == record["member"]["id"])
                _, name, _, _ = source_constant(args.output / "current", record, cov)
                by_type[record["type"]] = (record, cov, name)
        runtime_records = [by_type[key] for key in ("int", "float", "byte", "ushort") if key in by_type]
        if len(runtime_records) < 4:
            raise RuntimeError("primitive runtime witness could not cover int/float/byte/ushort")
        harness_path = args.output / "runtime.rs"
        harness_path.write_text(harness(args.output / "current", runtime_records), encoding="utf-8")
        exe = args.output / "runtime.exe"
        compile_result = run([args.rustc, "--edition", "2021", "--test", "--target", args.target, str(harness_path), "-o", str(exe)], Path.cwd(), args.output / "rustc", 180)
        summary["commands"].append(compile_result)
        if compile_result["exit"] != 0:
            raise RuntimeError("constant runtime compile failed")
        wine_result = run([args.wine, str(exe), "--nocapture"], Path.cwd(), args.output / "wine", 120)
        summary["commands"].append(wine_result)
        if wine_result["exit"] != 0 or (wine_result["stdout"] + wine_result["stderr"]).count(f"SOURCE_CONSTANTS_EXECUTED count={len(runtime_records)}") != 1:
            raise RuntimeError("constant runtime execution failed or marker count was not one")
        summary["runtime"] = {"selectedTypes": [x[0]["type"] for x in runtime_records], "compile": "passed", "wine": "passed", "markerCount": 1}
        mutant = args.output / "constant-mutant"
        shutil.copytree(args.output / "current", mutant)
        mutant_record, mutant_cov, mutant_name = runtime_records[0]
        mutant_path, mutant_name, _, _ = source_constant(mutant, mutant_record, mutant_cov)
        mutant_text = mutant_path.read_text(encoding="utf-8")
        old = re.search(r"(pub const\s+" + re.escape(mutant_name) + r"\s*:\s*\w+\s*=\s*)([^;]+)(;)", mutant_text)
        if not old:
            raise RuntimeError("actual emitted constant was not found for mutation")
        replacement = old.group(1) + ("1" if old.group(2).strip() != "1" else "2") + old.group(3)
        mutant_path.write_text(mutant_text[:old.start()] + replacement + mutant_text[old.end():], encoding="utf-8")
        mutant_harness = args.output / "constant-mutant.rs"
        mutant_harness.write_text(harness(mutant, runtime_records), encoding="utf-8")
        mutant_exe = args.output / "constant-mutant.exe"
        mutant_compile = run([args.rustc, "--edition", "2021", "--test", "--target", args.target, str(mutant_harness), "-o", str(mutant_exe)], Path.cwd(), args.output / "constant-mutant-rustc", 180)
        summary["commands"].append(mutant_compile)
        if mutant_compile["exit"] != 0:
            raise RuntimeError("constant mutant did not compile")
        mutant_wine = run([args.wine, str(mutant_exe), "--nocapture"], Path.cwd(), args.output / "constant-mutant-wine", 120)
        summary["commands"].append(mutant_wine)
        mutant_output = mutant_wine["stdout"] + mutant_wine["stderr"]
        assertion_failed = mutant_wine["exit"] == 101 and ("assertion `left == right` failed" in mutant_output or "test result: FAILED" in mutant_output)
        summary["constantMutant"] = {"compileExit": mutant_compile["exit"], "wineExit": mutant_wine["exit"], "assertionsFailed": assertion_failed}
        if not assertion_failed:
            raise RuntimeError("constant mutant did not fail the positive assertions")
        summary["status"] = "passed"
    except Exception as exc:
        summary["error"] = str(exc)
        summary["status"] = "blocked-or-failed"
    finally:
        if writable:
            (args.output / "summary.json").write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2, sort_keys=True))
    return 0 if summary["status"] == "passed" else 2


if __name__ == "__main__":
    sys.exit(main())
