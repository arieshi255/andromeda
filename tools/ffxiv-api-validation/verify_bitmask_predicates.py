#!/usr/bin/env python3
"""Execute six genuine, source-bound bitmask getters and reject malformed IR."""

import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
import shutil

from verify_source_aliases import body_text, run_command, generator_command


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def collect(ir, clone):
    members = {m["id"]: m for m in ir["members"]}
    owners = {t["id"]: t for t in ir["types"]}
    expected = {"GraphicsConfig": {"get_ResetTemporalHistory"}, "DrawObject": {"get_IsVisible"},
                "SocialListMemberNumberArray": {"get_JapaneseSelected", "get_EnglishSelected", "get_GermanSelected", "get_FrenchSelected"}}
    selected = []
    for body in ir["nativeHelperBodies"]:
        member = members[body["memberId"]]
        owner = owners[member["containingTypeId"]]
        if member["origin"] != "source" or member["name"] not in expected.get(owner["name"], set()):
            continue
        reads = [n for n in body["nodes"] if n["kind"] == "field-read"]
        assert len(reads) == 1
        field = members[reads[0]["fieldId"]]
        path = clone / member["sourcePath"]
        for record in (member, owner, field):
            assert record["sourcePath"] == member["sourcePath"] and record["sourceSha256"] == digest(path)
        expression = body_text(path, member["sourceLine"])
        assert hashlib.sha256(expression.encode()).hexdigest() == member["bodySha256"] == body["bodySha256"]
        # Independent source reader for exactly these two expression forms.
        shifted = re.fullmatch(r"=>\s*\(\(([A-Za-z]+)\s*>>\s*(\d+)\)\s*&\s*(\d+)\)\s*(==|!=)\s*(\d+)\s*", expression)
        plain = re.fullmatch(r"=>\s*\(([A-Za-z]+)\s*&\s*(0x[0-9a-fA-F]+|\d+)\)\s*(==|!=)\s*(0x[0-9a-fA-F]+|\d+)\s*", expression)
        assert shifted or plain, expression
        if shifted:
            name, shift, mask, operator, value = shifted.groups()
        else:
            name, mask, operator, value = plain.groups()
            shift = "0"
        assert name == field["name"] and field["containingTypeId"] == owner["id"]
        line = path.read_text().splitlines()[field["sourceLine"] - 1]
        declaration = re.search(r"\[FieldOffset\(([^)]+)\)\].*\b(byte|ulong)\s+" + re.escape(name) + r"\s*;", line)
        assert declaration and declaration[2] == field["type"]
        # Only a nonnegative integer or product of two such integers.
        tokens = declaration[1].split("*")
        assert 1 <= len(tokens) <= 2 and all(re.fullmatch(r"\s*(0x[\da-fA-F]+|\d+)\s*", t) for t in tokens)
        offset = 1
        for token in tokens:
            offset *= int(token.strip(), 0)
        assert offset == field["fieldOffset"] and field["fieldOffsetVerified"]
        selected.append(dict(member=member, owner=owner, field=field, body=body, shift=int(shift),
                             mask=int(mask, 0), operator=operator, value=int(value, 0), offset=offset))
    assert len(selected) == 6
    return selected


def sliced(ir, selected):
    types = {t["id"]: t for t in ir["types"]}
    chosen = {r["owner"]["id"] for r in selected}
    queue = list(chosen)
    while queue:
        owner = types[queue.pop()]
        for dep in owner["baseTypes"] + [d["targetId"] for d in owner["dependencyEdges"]]:
            if dep in types and dep not in chosen:
                chosen.add(dep)
                queue.append(dep)
    ids = {r["member"]["id"] for r in selected}
    result = dict(ir)
    result["types"] = [t for t in ir["types"] if t["id"] in chosen]
    result["members"] = [m for m in ir["members"] if m["containingTypeId"] in chosen and (m["kind"] == "Field" or m["id"] in ids)]
    result["nativeHelperBodies"] = [b for b in ir["nativeHelperBodies"] if b["memberId"] in ids]
    result["closedGenericLayouts"] = [t for t in ir["closedGenericLayouts"] if t["typeId"] in chosen]
    return result


def harness(output, selected):
    native = output / "rust/src/native"
    modules = [f'#[path = "{p.resolve()}"] pub mod {p.parent.name};'
               for p in sorted(native.glob("*/mod.rs")) if p.parent.name != "support"]
    coverage = json.loads((output / "coverage.json").read_text())
    mapping = {m["id"]: m for m in coverage["members"]}
    tests = []
    for index, case in enumerate(selected):
        member = case["member"]
        cov = mapping[member["id"]]
        assert cov["status"] == "emitted" and cov["reason"] == "exact-source-bitmask-predicate", cov
        suffix = hashlib.sha256(member["id"].encode()).hexdigest()[:10] + "_from_bytes"
        found = []
        for path in native.rglob("*.rs"):
            for match in re.finditer(r"pub fn (\w+_" + suffix + r")\(", path.read_text()):
                found.append(match[1])
        assert len(found) == 1
        method = cov["rustPath"] + "::" + found[0]
        offset, size = case["offset"], 1 if case["field"]["type"] == "byte" else 8
        values = list(range(256)) + ([1 << 63, (1 << 64) - 1, (1 << 63) | 1] if size == 8 else [])
        tests.append(f"#[test] fn bitmask_{index}() {{ let mut bytes = [0xa5u8; {offset + size + 1}];")
        for value in values:
            equal = ((value >> case["shift"]) & case["mask"]) == case["value"]
            expected = equal if case["operator"] == "==" else not equal
            tests.append(f"bytes[{offset}..{offset + size}].copy_from_slice(&{value}u64.to_le_bytes()[..{size}]);")
            tests.append(f"assert_eq!({method}(&bytes), Some({str(expected).lower()}));")
        tests.append(f"assert_eq!({method}(&bytes[..{offset + size - 1}]), None);")
        tests.append(f'println!("BITMASK_BODY_{index}_EXECUTED"); }}')
    return "#![allow(dead_code, unused_imports)]\nmod native {\n" + "\n".join(modules) + "\n}\n" + "\n".join(tests)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("ir", "clone", "generator", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    report = {"passed": False, "commands": [], "hashes": {str(p): digest(p) for p in (args.ir, args.generator, Path(__file__))}}
    try:
        ir = json.loads(args.ir.read_text())
        selected = collect(ir, args.clone)
        small = sliced(ir, selected)
        path = args.output / "slice.json"
        path.write_text(json.dumps(small))
        report["sliceSha256"] = digest(path)
        report["members"] = [r["member"]["id"] for r in selected]
        def run(command, name, seconds=180):
            result = run_command(command, Path.cwd(), args.output / name, seconds)
            report["commands"].append(result)
            return result
        commit = run_command(
            ["git", "rev-parse", "HEAD"], args.clone, args.output / "clone-commit", 30)
        report["commands"].append(commit)
        assert commit["exit"] == 0 and commit["stdout"].strip() == ir["cloneCommit"]
        output = args.output / "candidate"
        assert run(generator_command(args.generator, path, output, args.clone), "emit")["exit"] == 0
        source = args.output / "runtime.rs"
        source.write_text(harness(output, selected))
        exe = args.output / "runtime.exe"
        assert run(["rustc", "--edition=2021", "--test", "--target=x86_64-pc-windows-gnu", str(source), "-o", str(exe)], "compile")["exit"] == 0
        execution = run(["wine", str(exe), "--nocapture"], "execute")
        assert execution["exit"] == 0 and all(f"BITMASK_BODY_{i}_EXECUTED" in execution["stdout"] for i in range(6))
        mutant = args.output / "body-mutant"
        shutil.copytree(output, mutant)
        suffix = hashlib.sha256(selected[0]["member"]["id"].encode()).hexdigest()[:10] + "_from_bytes"
        files = [p for p in (mutant / "rust/src/native").rglob("*.rs") if suffix in p.read_text()]
        assert len(files) == 1
        text = files[0].read_text()
        start = text.index(suffix)
        position = text.index("!=", start)
        files[0].write_text(text[:position] + "==" + text[position + 2:])
        mutant_source = args.output / "body-mutant.rs"
        mutant_source.write_text(harness(mutant, selected))
        mutant_exe = args.output / "body-mutant.exe"
        assert run(["rustc", "--edition=2021", "--test", "--target=x86_64-pc-windows-gnu", str(mutant_source), "-o", str(mutant_exe)], "mutant-compile")["exit"] == 0
        failed = run(["wine", str(mutant_exe), "--nocapture"], "mutant-execute")
        assert failed["exit"] == 101 and "assertion `left == right` failed" in failed["stderr"]
        report["generatedBodyMutationDetected"] = True
        # Malformed production inputs must produce no predicate, not merely
        # fail an independent validator before reaching the actual emitter.
        report["rejectedMutations"] = []
        target = selected[0]
        for mutation in ("hash", "offset", "foreign-field", "cycle", "extra-node", "conversion"):
            changed = copy.deepcopy(small)
            body = next(b for b in changed["nativeHelperBodies"] if b["memberId"] == target["member"]["id"])
            field = next(m for m in changed["members"] if m["id"] == target["field"]["id"])
            if mutation == "hash": body["bodySha256"] = "0" * 64
            if mutation == "offset": field["fieldOffsetVerified"] = False
            if mutation == "foreign-field": field["containingTypeId"] = "T:Foreign"
            if mutation == "cycle": next(n for n in body["nodes"] if n["nodeId"] == "0")["children"][0] = "0"
            if mutation == "extra-node": body["nodes"].append(dict(body["nodes"][0], nodeId="unreachable"))
            if mutation == "conversion": next(n for n in body["nodes"] if n["kind"] == "conversion")["type"] = "short"
            inp = args.output / (mutation + ".json")
            inp.write_text(json.dumps(changed))
            dest = args.output / mutation
            assert run(generator_command(args.generator, inp, dest, args.clone), "negative-" + mutation)["exit"] == 0
            row = next(m for m in json.loads((dest / "coverage.json").read_text())["members"] if m["id"] == target["member"]["id"])
            assert row["status"] == "rejected", row
            report["rejectedMutations"].append(mutation)
        report["passed"] = True
    finally:
        (args.output / "summary.json").write_text(json.dumps(report, indent=2))
    print(json.dumps({k: v for k, v in report.items() if k != "commands"}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
