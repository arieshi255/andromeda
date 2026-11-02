#!/usr/bin/env python3
"""Independent parser/semantic validator for an isolated candidate supplement."""
from __future__ import annotations

import hashlib
import argparse
import base64
import json
import re
import sys
import subprocess
from pathlib import Path

from candidate_rust import ContractError, parse_metadata


EXPECTED = {
    "M:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.Instance~FFXIVClientStructs.FFXIV.Client.System.Framework.Framework*": {
        "kind": "static-address", "receiver": "none", "result": ("pointer", 8), "args": [], "slot": None,
    },
    "M:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.Tick~System.Boolean": {
        "kind": "virtual", "receiver": "first-argument", "result": ("integer", 8), "args": [], "slot": 4,
    },
    "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule.GetAgentByInternalId(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentId)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*": {
        "kind": "member", "receiver": "first-argument", "result": ("pointer", 8), "args": [("integer", 32)], "slot": None,
    },
}
LIFECYCLE_EXPECTED = {
    "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.OnGameEvent(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGameEvent)": {
        "kind": "virtual", "receiver": "first-argument", "result": ("void", None), "args": [("integer", 32)], "slot": 10,
    },
    "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener.ReceiveEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData*)": {
        "kind": "virtual", "receiver": "first-argument", "result": ("void", None), "args": [("integer", 8), ("integer", 32), ("pointer", 8), ("pointer", 8)], "slot": 2,
    },
}
ADDON_TABLE_ID = "P:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.StaticVirtualTablePointer"
ADDON_TABLE_EXPECTED = {ADDON_TABLE_ID: {
    "kind": "static-address", "receiver": "none", "result": ("pointer", 8), "args": [], "slot": None,
}}
CHAT_PURPOSE = "chat-selection-v1"
PRINT_MESSAGE_ID = "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.PrintMessage(FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Boolean)~System.UInt32"
LOG_INFO_ID = "T:FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo"
LOG_INFO_SIGNATURE = "FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo"
PINNED_SOURCE_HASH = "92e28e9a826e513b336246235e065182d91f4b0c22fb903b8ddea01eaaa0bd20"
CHAT_EXPECTED = {PRINT_MESSAGE_ID: {
    "kind": "member", "receiver": "first-argument", "result": ("integer", 32),
    "args": [("integer", 16), ("pointer", 8), ("pointer", 8), ("integer", 32), ("integer", 8)], "slot": None,
}}


def sha(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def canonical_hash(identifier: str, receiver: str, args: list[dict], result: dict) -> str:
    text = f"win64|{identifier}|{'receiver' if receiver != 'none' else 'static'}|none"
    for carrier in args:
        text += f"|arg:{carrier['kind']}:{carrier.get('width') or ''}:{carrier.get('alignment') or ''}"
    text += f"|result:{result['kind']}:{result.get('width') or ''}:{result.get('alignment') or ''}"
    return hashlib.sha256(text.encode()).hexdigest()


def fail(message: str) -> None:
    raise SystemExit("candidate validation failed: " + message)


def unique(records: list[dict], key: str) -> dict:
    result = {record[key]: record for record in records}
    if len(result) != len(records):
        fail("duplicate " + key)
    return result


def directory_hash(root: Path) -> str:
    inventory = "".join(f"{p.relative_to(root)}:{sha(p)}\n" for p in sorted(root.rglob("*.rs")))
    if not inventory:
        fail("empty baseline metadata inventory")
    return hashlib.sha256(inventory.encode()).hexdigest()


def normalized(value: str) -> str:
    return value.removeprefix("global::")


def field_geometry(field: dict, types: dict) -> tuple:
    if field["typeShape"].startswith(("pointer(", "function-pointer(")) or field["isPointer"]:
        return 8, 8, 8, "pointer"
    primitive = {"bool": 1, "byte": 1, "sbyte": 1, "char": 2, "short": 2, "ushort": 2,
                 "int": 4, "uint": 4, "float": 4, "long": 8, "ulong": 8, "double": 8,
                 "nint": 8, "nuint": 8}
    display = normalized(field["type"])
    if display in types and types[display]["kind"] == "enum":
        display = types[display]["enumUnderlyingType"]
    if display in primitive:
        element = primitive[display]
        count = field.get("fixedLength") or 1
        return element * count, element, element, "float" if display in ("float", "double") else "integer"
    if display not in types:
        fail("unresolved layout field: " + field["id"])
    nested = types[display]
    size, align, stride = (nested.get(k) for k in ("effectiveSize", "alignment", "effectiveStride"))
    if any(type(v) is not int or v <= 0 for v in (size, align, stride)):
        fail("unmeasured nested field: " + field["id"])
    count = field.get("fixedLength")
    if count is not None:
        # InlineArray is already the complete measured field type, not one
        # element to multiply again by the source convenience attribute.
        lengths = [int(m.group(1)) for attr in nested["attributes"]
                   if (m := re.fullmatch(r"System.Runtime.CompilerServices.InlineArrayAttribute\((\d+)\)", attr))]
        if lengths != [count] or not nested["isGenericInstance"]:
            fail("ambiguous fixed-array field evidence: " + field["id"])
    return size, align, stride, "bytes" if count is not None else "aggregate"


def source_carrier(display: str, shape: str, types: dict, witnessed_log_info: bool = False) -> dict:
    display = normalized(display)
    if display == "void":
        return {"kind": "void", "width": None, "alignment": None}
    if shape.startswith("pointer(") or display.endswith("*"):
        return {"kind": "pointer", "width": 8, "alignment": None}
    if witnessed_log_info and display == LOG_INFO_SIGNATURE:
        return {"kind": "integer", "width": 16, "alignment": None}
    if display in types and types[display]["kind"] == "enum":
        return source_carrier(types[display]["enumUnderlyingType"], "", types, witnessed_log_info)
    widths = {"bool": 8, "byte": 8, "sbyte": 8, "short": 16, "ushort": 16,
              "int": 32, "uint": 32, "long": 64, "ulong": 64, "nint": 64, "nuint": 64}
    if display in widths:
        return {"kind": "integer", "width": widths[display], "alignment": None}
    fail("selected source carrier is unsupported: " + display)


def validate_log_info_witness(types: dict, members: dict, clone: Path) -> None:
    record = types.get(LOG_INFO_ID)
    if record is None or normalized(record["signature"]) != LOG_INFO_SIGNATURE or record.get("origin") != "source" or record.get("kind") != "struct" or record.get("layoutKind") != "explicit":
        fail("PrintMessage LogInfo type identity/layout witness")
    if record.get("sourceSha256") != PINNED_SOURCE_HASH:
        fail("PrintMessage LogInfo pinned source hash")
    if [record.get(key) for key in ("declaredSize", "effectiveSize", "effectiveStride", "alignment")] != [2, 2, 2, 2]:
        fail("PrintMessage LogInfo size/stride/alignment witness")
    if not all(record.get(key) for key in ("layoutSizeEvidence", "layoutStrideEvidence", "layoutAlignmentEvidence")):
        fail("PrintMessage LogInfo attributed layout witness")
    if any(record.get(key) for key in ("layoutSizeFailure", "layoutStrideFailure", "layoutAlignmentFailure")) or record.get("layoutFieldOffsetFailures") or record.get("baseTypes") or record.get("inheritance"):
        fail("PrintMessage LogInfo layout failure/padding/inheritance evidence")
    storage = [member for member in members.values() if member.get("containingTypeId") == LOG_INFO_ID and member.get("kind") == "Field" and not member.get("isStatic") and member.get("constantValue") is None]
    if len(storage) != 1 or not (storage[0].get("name") == "Value" and storage[0].get("type") == "ushort" and storage[0].get("typeShape") == "ushort" and storage[0].get("fieldOffset") == 0 and storage[0].get("fieldOffsetVerified")):
        fail("PrintMessage LogInfo exact ushort Value storage witness")
    source = (clone / record["sourcePath"]).resolve()
    if not source.is_relative_to(clone.resolve()) or sha(source) != PINNED_SOURCE_HASH:
        fail("PrintMessage LogInfo pinned source identity")


def validate_hooks(text: str, records: dict) -> None:
    remaining = re.sub(r'(?m)^\s*//[^\n]*\n?', '', text)
    remaining = re.sub(r'#!\[allow\([^]]*\)\]', '', remaining)
    for record in records.values():
        if record["bindingKind"] == "static-address":
            continue
        marker = record["marker"]
        def rust_type(carrier: dict) -> str:
            if carrier["kind"] == "void":
                return "()"
            if carrier["kind"] == "pointer":
                return "*mutcore::ffi::c_void"
            if carrier["kind"] == "integer":
                return "u" + str(carrier["width"])
            fail("unsupported selected hook carrier")
        arguments = ["*mut" + record["ownerRustPath"]] + [rust_type(a) for a in record["abi"]["arguments"]]
        expected_type = 'unsafeextern"win64"fn(' + ",".join(arguments) + ")->" + rust_type(record["abi"]["result"])
        alias = re.compile(r"pub type " + marker + r"Fn\s*=\s*(.*?);", re.S)
        matches = alias.findall(remaining)
        if len(matches) != 1 or re.sub(r"\s+", "", matches[0]) != expected_type:
            fail(marker + ": typed hook ABI")
        remaining = alias.sub('', remaining)
        implementation = re.compile(r"unsafe impl andromeda_native::support::HookBinding for crate::native::candidate_metadata::" + marker + r"\s*\{\s*type Function\s*=\s*" + marker + r"Fn;\s*\}")
        remaining, count = implementation.subn('', remaining)
        if count != 1:
            fail(marker + ": HookBinding association")
        for suffix, expected in (("SOURCE_ID", record["id"]), ("SPEC_MARKER", marker)):
            declaration = re.compile(r'pub const ' + marker + '_' + suffix + r': &str = ("(?:\\.|[^"\\])*");')
            matches = declaration.findall(remaining)
            if len(matches) != 1 or json.loads(matches[0]) != expected:
                fail(marker + ": hook " + suffix)
            remaining = declaration.sub('', remaining)
    static_count = sum(r["bindingKind"] == "static-address" for r in records.values())
    for name, expected in (("CANDIDATE_HOOK_BINDING_COUNT", len(records) - static_count), ("CANDIDATE_STATIC_DATA_COUNT", static_count)):
        remaining, count = re.subn(r"pub const " + name + r": usize = " + str(expected) + ";", '', remaining)
        if count != 1:
            fail("hook inventory: " + name)
    if remaining.strip():
        fail("unparsed/extra hook declarations")


def validate_inputs(manifest: dict, paths: dict[str, Path], clone: Path) -> tuple[dict, dict]:
    keys = {"ir": "irSha256", "coverage": "coverageSha256", "selection": "selectionSha256",
            "baseline-routing": "baselineRoutingSha256", "baseline-semantic": "baselineSemanticSha256"}
    for name, key in keys.items():
        if sha(paths[name]) != manifest[key]:
            fail("provenance hash: " + name)
    if directory_hash(paths["baseline-metadata"]) != manifest["baselineMetadataSha256"]:
        fail("baseline metadata provenance hash")
    ir = json.loads(paths["ir"].read_text())
    commit = subprocess.run(["git", "-C", str(clone), "rev-parse", "HEAD"], capture_output=True, text=True, check=True, timeout=10).stdout.strip()
    if commit != "cbc865fb8a24b434db4437daa565e024e4285f7b" or commit != ir["cloneCommit"]:
        fail("pinned source commit")
    selection = json.loads(paths["selection"].read_text())
    if selection["selectedIds"] != manifest["selectedIds"] or selection["discriminator"] != manifest["discriminator"] or selection["schemaVersion"] != 1:
        fail("selection provenance")
    types = unique(ir["types"], "id")
    members = unique(ir["members"], "id")
    by_signature = unique(ir["types"], "signature")
    normalized_types = {normalized(k): v for k, v in by_signature.items()}
    coverage = unique(json.loads(paths["coverage"].read_text())["members"], "id")
    baseline = unique(json.loads(paths["baseline-routing"].read_text())["entries"], "logicalId")
    if len(baseline) != 2831 or set(manifest["selectedIds"]) & baseline.keys():
        fail("candidate/baseline membership")
    additions = {key for key, row in coverage.items() if row["status"] == "callable-emitted"} - baseline.keys()
    if len(additions - set(manifest["selectedIds"])) != manifest["excludedIncidentalCallableCount"]:
        fail("excluded callable membership")
    selection_purpose = json.loads(paths["selection"].read_text()).get("purpose", "")
    if selection_purpose == CHAT_PURPOSE:
        validate_log_info_witness(types, members, clone)
    for record in manifest["records"]:
        identifier = record["id"]
        member = members[identifier]
        owner = types[member["containingTypeId"]]
        table_data = identifier == ADDON_TABLE_ID
        source_member = owner if table_data else member
        if table_data:
            owner = types["T:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.AtkUnitBaseVirtualTable"]
            if member["kind"] != "Property" or not member["isStatic"] or member["bindingKind"] != "none" or coverage[identifier]["status"] != "rejected" or coverage[identifier]["reason"] != "helper-body-map-missing":
                fail("static table convenience-property evidence")
            if record["ownerId"] != owner["id"] or record["coverageStatus"] != "static-data-emitted":
                fail("static table layout owner/coverage")
        elif record["ownerId"] != owner["id"] or record["ownerRustPath"] != coverage[identifier]["rustPath"] or coverage[identifier]["status"] != "callable-emitted":
            fail(identifier + ": IR owner/coverage")
        expected_source = {"path": source_member["sourcePath"], "line": source_member["sourceLine"], "sha256": source_member["sourceSha256"]}
        source = (clone / source_member["sourcePath"]).resolve()
        if not source.is_relative_to(clone.resolve()) or record["source"] != expected_source or sha(source) != source_member["sourceSha256"]:
            fail(identifier + ": pinned source identity")
        if record["bindingKind"] != ("static-address" if table_data else member["bindingKind"]) or record["memberName"] != member["name"]:
            fail(identifier + ": IR binding identity")
        expected_args = [source_carrier(p["type"], p["typeShape"], normalized_types, selection_purpose == CHAT_PURPOSE) for p in member["parameters"]]
        expected_result = source_carrier(member["returnType"], member["typeShape"], normalized_types, selection_purpose == CHAT_PURPOSE)
        if record["abi"]["arguments"] != expected_args or record["abi"]["result"] != expected_result or (record["abi"]["receiver"] == "none") != member["isStatic"]:
            fail(identifier + ": authoritative ABI carriers/receiver")
        layout = record["layout"]
        if [layout[k] for k in ("pointeeSize", "pointeeAlignment", "stride")] != [owner[k] for k in ("effectiveSize", "alignment", "effectiveStride")]:
            fail(identifier + ": measured owner layout")
        if not all(owner.get(k) for k in ("layoutSizeEvidence", "layoutStrideEvidence", "layoutAlignmentEvidence")):
            fail(identifier + ": missing layout witness attribution")
        schema = hashlib.sha256(f"{owner['id']}|{owner['effectiveSize']}|{owner['alignment']}|{owner['effectiveStride']}".encode()).digest()
        if layout["schemaId"] != int.from_bytes(schema[:8], "little") or layout["ownerId"] != owner["id"]:
            fail(identifier + ": layout schema")
        fields = sorted((f for f in ir["members"] if f["containingTypeId"] == owner["id"] and f["kind"] == "Field" and not f["isStatic"] and f["constantValue"] is None), key=lambda f: (f["fieldOffset"], f["id"]))
        if len(fields) != len(layout["fields"]):
            fail(identifier + ": field inventory")
        for source_field, contract in zip(fields, layout["fields"]):
            width, align, stride, kind = field_geometry(source_field, normalized_types)
            expected = {"name": source_field["name"], "offset": source_field["fieldOffset"], "width": width, "alignment": align, "stride": stride, "kind": kind}
            if not source_field["fieldOffsetVerified"] or contract != expected:
                fail(source_field["id"] + ": independently derived field contract differs")
        route = record["route"]
        if table_data:
            declaration = re.findall(r'\[VirtualTable\("([^"]+)", (\d+), (\d+)\)\]', source.read_text())
            if len(declaration) != 1:
                fail("ambiguous source VirtualTable declaration")
            signature, offset, count = declaration[0]
            if int(offset) != 3 or int(count) != 74 or layout["pointeeSize"] != int(count)*8 or layout["stride"] != int(count)*8 or layout["pointeeAlignment"] != 8:
                fail("source table extent/follow")
            # Do not pretend the unsupported property body was a callable in IR.
            route_source = {"bindingKind": "static-address", "bindingAddress": signature, "vtableSlot": None, "staticIndirection": False, "relativeFollowOffsets": [int(offset)], "autoRelativeFollow": False}
        else:
            route_source = member
        for key in ("bindingKind", "bindingAddress", "vtableSlot", "staticIndirection", "relativeFollowOffsets", "autoRelativeFollow"):
            if route[key] != route_source.get(key):
                fail(identifier + ": authoritative route " + key)
        tokens = route_source["bindingAddress"].split() if route_source.get("bindingAddress") else []
        data = bytes(0 if t == "??" else int(t, 16) for t in tokens)
        mask = bytes(0 if t == "??" else 255 for t in tokens)
        if base64.b64decode(route["bytes"], validate=True) != data or base64.b64decode(route["mask"], validate=True) != mask or route["receiverAdjustment"] != 0:
            fail(identifier + ": route bytes/mask/declared receiver adjustment")
        if route["staticLength"] != (owner["effectiveSize"] if route_source["bindingKind"] == "static-address" else 0):
            fail(identifier + ": returned static object's readable span")
    return types, members


def validate(root: Path, paths: dict[str, Path], clone: Path) -> dict:
    if "andromeda-ffxiv-api" in str(root) or "/src/native" in str(root):
        fail("production output destination")
    manifest = json.loads((root / "candidate-manifest.json").read_text())
    if manifest["schemaVersion"] != 1 or manifest["discriminator"] != "andromeda.candidate-binding-metadata.v1":
        fail("schema/discriminator")
    ids = manifest["selectedIds"]
    purpose = json.loads(paths["selection"].read_text()).get("purpose", "")
    if purpose not in ("", "lifecycle-events-v1", "addon-initialization-v1", CHAT_PURPOSE):
        fail("unknown selection purpose")
    expected_set = ADDON_TABLE_EXPECTED if purpose == "addon-initialization-v1" else LIFECYCLE_EXPECTED if purpose == "lifecycle-events-v1" else CHAT_EXPECTED if purpose == CHAT_PURPOSE else EXPECTED
    if purpose == CHAT_PURPOSE:
        coverage_rows = json.loads(paths["coverage"].read_text())["members"]
        baseline_rows = json.loads(paths["baseline-routing"].read_text())["entries"]
        excluded = max(0, sum(row["status"] == "callable-emitted" for row in coverage_rows) - len(expected_set) - len(baseline_rows))
    else:
        excluded = 543 if purpose == "addon-initialization-v1" else 543 - len(expected_set)
    if ids != sorted(expected_set):
        fail("selected IDs are not the exact approved set")
    if manifest["excludedIncidentalCallableCount"] != excluded:
        fail("incidental callable exclusion count")
    records = unique(manifest["records"], "id")
    if set(records) != set(expected_set):
        fail("manifest record membership")
    for identifier, expected in expected_set.items():
        record = records[identifier]
        abi = record["abi"]
        route = record["route"]
        if abi["convention"] != "win64" or abi["hiddenReturn"] != "none":
            fail(identifier + ": convention/hidden return")
        if record["bindingKind"] != expected["kind"] or abi["receiver"] != expected["receiver"]:
            fail(identifier + ": route/receiver")
        if (abi["result"]["kind"], abi["result"].get("width")) != expected["result"]:
            fail(identifier + ": result carrier")
        actual_args = [(arg["kind"], arg.get("width")) for arg in abi["arguments"]]
        if actual_args != expected["args"]:
            fail(identifier + ": argument carriers")
        if route.get("vtableSlot") != expected["slot"]:
            fail(identifier + ": virtual slot")
        if route["bindingKind"] != expected["kind"] or route["domain"] != "MainExecutable":
            fail(identifier + ": route kind/domain")
        if record["layout"]["pointeeSize"] <= 0 or record["layout"]["pointeeAlignment"] <= 0 or record["layout"]["stride"] <= 0 or not record["layout"]["fields"]:
            fail(identifier + ": incomplete layout")
        if any(field["width"] <= 0 or field["alignment"] <= 0 or field["stride"] <= 0 for field in record["layout"]["fields"]):
            fail(identifier + ": invalid field contract")
        for field in record["layout"]["fields"]:
            if field["offset"] < 0 or field["offset"] + field["width"] > record["layout"]["pointeeSize"]:
                fail(identifier + ": field exceeds owner extent: " + field["name"])
        if abi["compiledContractHash"] != canonical_hash(identifier, abi["receiver"], abi["arguments"], abi["result"]):
            fail(identifier + ": contract hash")
    if not purpose:
        framework = next(record for identifier, record in records.items() if identifier.endswith("Framework*"))
        if framework["layout"]["pointeeSize"] != 13784 or framework["layout"]["stride"] != 13784 or framework["layout"]["pointeeAlignment"] != 8:
            fail("Framework measured layout")
    rust = (root / "candidate-metadata.rs").read_text()
    hooks = (root / "candidate-hooks.rs").read_text()
    parsed = parse_metadata(rust)
    if set(parsed) != set(records):
        fail("Rust metadata membership")
    for identifier, native in parsed.items():
        record = records[identifier]
        for key in ("marker", "namespace", "typeName", "memberName", "overload", "bindingKind", "abi"):
            if native[key] != record[key]:
                fail(identifier + ": parsed Rust " + key)
        expected_layout = {key: value for key, value in record["layout"].items() if key != "ownerId"}
        expected_layout["fields"] = [{k: v for k, v in f.items() if k != "name"} for f in expected_layout["fields"]]
        if native["layout"] != expected_layout:
            fail(identifier + ": parsed Rust layout")
        expected_route = record["route"]
        for key, value in native["route"].items():
            expected = 0x4646585f4d41494e if key == "moduleId" else record["layout"]["pointeeSize"] if key == "length" else expected_route[key]
            if key in ("bytes", "mask"):
                expected = list(base64.b64decode(expected, validate=True))
            if value != expected:
                fail(identifier + ": parsed Rust route " + key)
        if record["marker"] != "Binding_" + hashlib.sha256(identifier.encode()).hexdigest()[:12]:
            fail(identifier + ": marker hash")
        if record["spec"] != {k: record[k] for k in ("id", "marker", "bindingKind", "abi", "layout", "route")}:
            fail(identifier + ": redundant spec differs")
    validate_inputs(manifest, paths, clone)
    validate_hooks(hooks, records)
    for filename, text in (("candidate_metadata.rs", rust), ("candidate_hooks.rs", hooks)):
        if (root / "rust/src/native" / filename).read_text() != text:
            fail("compiled module differs: " + filename)
    for name in ("candidate-specs.json", "candidate-layouts.json", "candidate-routes.json", "candidate-coverage.json"):
        if not (root / name).exists():
            fail("missing " + name)
    for name, key in (("candidate-specs.json", "spec"), ("candidate-layouts.json", "layout"), ("candidate-routes.json", "route")):
        if json.loads((root / name).read_text()) != [r[key] for r in manifest["records"]]:
            fail(name + ": contract values differ")
    coverage = json.loads((root / "candidate-coverage.json").read_text())
    if coverage["selectedIds"] != ids or coverage["excludedIncidentalCallableCount"] != excluded or coverage["actualCoverageSha256"] != manifest["coverageSha256"]:
        fail("supplemental coverage provenance")
    expected_coverage = [{"id": r["id"], "status": "static-data-emitted" if r["id"] == ADDON_TABLE_ID else "callable-emitted", "marker": r["marker"]} for r in manifest["records"]]
    if coverage["selected"] != expected_coverage:
        fail("supplemental coverage records")
    static_count = sum(r["bindingKind"] == "static-address" for r in records.values())
    return {"status": "PASS", "selected": len(records), "hooks": len(records) - static_count, "staticData": static_count, "incidentalExcluded": excluded,
            "rustContractValues": "compared", "retainedIrAndSelectedSource": "compared", "nativeExecution": "not established"}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    for name in ("ir", "coverage", "selection", "baseline-routing", "baseline-semantic", "baseline-metadata", "clone"):
        parser.add_argument("--" + name, required=True, type=Path)
    args = vars(parser.parse_args())
    root = args.pop("output").resolve()
    clone = args.pop("clone").resolve()
    try:
        report = validate(root, {k.replace("_", "-"): v.resolve() for k, v in args.items()}, clone)
    except (ContractError, KeyError, ValueError, OSError) as error:
        fail(str(error))
    print(json.dumps(report, sort_keys=True))
    return 0


if __name__ == "__main__":
    main()
