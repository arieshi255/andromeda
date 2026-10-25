#!/usr/bin/env python3
"""Independent inventory and delivery checks for the schema-2 FFXIV IR.

This deliberately does not parse C# into a second compiler model.  It checks
the extractor's semantic records, hashes the declared inputs, and uses small
source probes for the loss modes which are easy to accidentally hide in an
IR (properties, enum aliases, and constants).  Inventory mode reports an
incomplete translation honestly; delivery mode requires every record to have
verified coverage.
"""

from __future__ import annotations

import argparse
import codecs
import hashlib
import json
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Iterable


PINNED_COMMIT = "cbc865fb8a24b434db4437daa565e024e4285f7b"
COMPLETE_STATUSES = {"complete", "delivered", "emitted", "implemented", "supported", "verified"}
DELIVERY_COMPLETE_STATUSES = COMPLETE_STATUSES | {
    "callable-emitted",
    "delegate-convenience",
    "emitted-constant",
    "generated-infrastructure",
    "native-constant",
    "native-static",
}
BAD_STATUSES = {"missing", "unsupported", "unresolved", "deferred", "planned", "skipped"}
SHA256 = re.compile(r"^[0-9a-f]{64}$", re.IGNORECASE)
NATIVE_SCOPES = {"native-required", "native-helper", "native-behavior"}
CLR_SCOPES = {"clr-equivalent", "clr-infrastructure"}


@dataclass(frozen=True)
class Finding:
    code: str
    message: str


def _list(value: Any) -> list[dict[str, Any]]:
    return [item for item in value if isinstance(item, dict)] if isinstance(value, list) else []


def _text(item: dict[str, Any], *names: str) -> str:
    for name in names:
        value = item.get(name)
        if isinstance(value, str):
            return value
    return ""


def _bool(item: dict[str, Any], *names: str) -> bool:
    for name in names:
        if name in item:
            return bool(item[name])
    return False


def _sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _canonical_json(value: Any) -> bytes:
    return (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()


def _coverage_records(document: dict[str, Any]) -> list[dict[str, Any]]:
    for key in ("records", "entries", "symbols", "delivery", "deliveryCoverage", "coverage"):
        value = document.get(key)
        if isinstance(value, list):
            return _list(value)
        if isinstance(value, dict):
            for child in ("records", "entries", "symbols"):
                if isinstance(value.get(child), list):
                    return _list(value[child])
    return []


def _coverage_sources(document: dict[str, Any]) -> list[dict[str, Any]]:
    for key in ("sources", "sourceInputs", "inputs"):
        if isinstance(document.get(key), list):
            return _list(document[key])
    provenance = document.get("provenance")
    if isinstance(provenance, dict) and isinstance(provenance.get("sourceHashes"), list):
        return _list(provenance["sourceHashes"])
    return []


def _provenance(document: dict[str, Any]) -> dict[str, Any]:
    value = document.get("provenance")
    return value if isinstance(value, dict) else {}


def _legacy_source_required(record: dict[str, Any]) -> bool:
    """Legacy global source declarations remain native-required.

    Generated helper files are intentionally not folded into this rule: this
    is specifically the source-root obsolete `*-NoNamespace.cs` boundary.
    """
    return "-NoNamespace.cs" in _text(record, "sourcePath")


def _coverage_rows(document: dict[str, Any], kind: str) -> list[dict[str, Any]]:
    """Read the emitter's separate type/member arrays without flattening them."""
    value = document.get("types" if kind == "type" else "members")
    if isinstance(value, list):
        return _list(value)
    # The small records fallback is retained for synthetic fixtures only.  A
    # real emitter document must preserve the two independent namespaces.
    if isinstance(document.get("records"), list):
        return [item for item in _list(document["records"]) if _text(item, "kind").lower() == kind]
    return []


def _record_id(record: dict[str, Any]) -> str:
    return _text(record, "symbolId", "id", "memberId", "typeId", "identity")


def _full_identity(record: dict[str, Any], kind: str) -> str:
    if kind == "type":
        return _text(record, "id", "signature")
    # The foundation's documentation symbol ID contains the complete overload
    # signature.  ``signature`` is retained as a display field and is not
    # sufficient for overload identity (several generated overloads share it).
    return _text(record, "id", "signature") + "|" + _text(record, "containingTypeId", "typeId")


def _source_map(ir: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {_text(item, "path"): item for item in _list(ir.get("sources")) if _text(item, "path")}


def _generic_instance_id(identifier: str, prefix: str) -> bool:
    return bool(re.fullmatch(prefix + r"[0-9a-f]{64}", identifier))


def _normalized_type(text: str) -> str:
    return re.sub(r"\s+", "", text).lower()


def check_generic_witnesses(ir: dict[str, Any]) -> list[Finding]:
    """Validate constructed generic links without changing source counts."""
    findings: list[Finding] = []
    types = _list(ir.get("types"))
    members = _list(ir.get("members"))
    type_by_id = {_text(item, "id"): item for item in types}
    member_by_id = {_text(item, "id"): item for item in members}
    instances = [item for item in types if item.get("isGenericInstance") is True]
    generic_members = [item for item in members if _text(item, "genericDefinitionMemberId")]
    layouts = {_text(item, "typeId"): item for item in _list(ir.get("closedGenericLayouts"))}
    fields_by_owner: dict[str, list[dict[str, Any]]] = {}
    for member in generic_members:
        fields_by_owner.setdefault(_text(member, "containingTypeId"), []).append(member)

    for item in instances:
        identifier = _record_id(item)
        definition_id = _text(item, "genericDefinitionId")
        arguments = item.get("genericArguments")
        if not _generic_instance_id(identifier, r"T:generic-instance:"):
            findings.append(Finding("GENERIC-ID", f"constructed type ID is not deterministic: {identifier}"))
        if not definition_id or definition_id not in type_by_id or type_by_id.get(definition_id, {}).get("isGenericInstance") is True:
            findings.append(Finding("GENERIC-DEFINITION", f"constructed type has no open generic definition link: {identifier}"))
        if not isinstance(arguments, list) or not arguments or not all(isinstance(argument, str) and argument for argument in arguments):
            findings.append(Finding("GENERIC-ARGUMENTS", f"constructed type has erased/empty generic arguments: {identifier}"))
        else:
            signature = _normalized_type(_text(item, "signature"))
            if any(_normalized_type(argument) not in signature for argument in arguments):
                findings.append(Finding("GENERIC-ARGUMENT-ERASURE", f"constructed signature loses an argument: {identifier}"))
        if _text(item, "origin") != "generic-instance":
            findings.append(Finding("GENERIC-ORIGIN", f"constructed type is not marked generic-instance: {identifier}"))

        layout = layouts.get(identifier)
        effective_size = item.get("effectiveSize")
        evidence = _text(item, "layoutEvidence", "sizeEvidence").lower()
        if layout is None:
            findings.append(Finding("GENERIC-LAYOUT-MISSING", f"constructed type has no linked closed layout witness: {identifier}"))
        else:
            if _text(layout, "typeId") != identifier or _text(layout, "genericDefinitionId") != definition_id:
                findings.append(Finding("GENERIC-LAYOUT-LINK", f"closed layout witness links to the wrong generic type: {identifier}"))
            if layout.get("genericArguments") != arguments:
                findings.append(Finding("GENERIC-LAYOUT-ARGS", f"closed layout witness arguments differ: {identifier}"))
            if not isinstance(layout.get("fieldTypes"), dict):
                findings.append(Finding("GENERIC-FIELD-TYPES", f"closed layout witness has no exact field types: {identifier}"))
            if effective_size is None or item.get("effectiveStride") is None or item.get("alignment") is None:
                findings.append(Finding("GENERIC-TYPE-LAYOUT", f"constructed type lacks size/stride/alignment evidence: {identifier}"))
            else:
                for ir_key, witness_key in (("effectiveSize", "size"), ("effectiveStride", "stride"), ("alignment", "alignment")):
                    if item.get(ir_key) != layout.get(witness_key):
                        findings.append(Finding("GENERIC-LAYOUT-MISMATCH", f"constructed {ir_key} differs from witness: {identifier}"))
            if any(token in evidence for token in ("generic-definition", "source-definition", "assumed", "copied")):
                findings.append(Finding("GENERIC-SIZE-GUESS", f"constructed layout claims copied/assumed definition size: {identifier}"))

        field_types = layout.get("fieldTypes", {}) if layout is not None and isinstance(layout.get("fieldTypes"), dict) else {}
        for member in fields_by_owner.get(identifier, []):
            member_id = _text(member, "id")
            if not _generic_instance_id(member_id, r"M:generic-instance:"):
                findings.append(Finding("GENERIC-MEMBER-ID", f"constructed member ID is not deterministic: {member_id}"))
            if _text(member, "origin") != "generic-instance":
                findings.append(Finding("GENERIC-MEMBER-ORIGIN", f"constructed member is not marked generic-instance: {member_id}"))
            definition_member = _text(member, "genericDefinitionMemberId")
            if definition_member not in member_by_id or member_by_id.get(definition_member, {}).get("isGenericInstance") is True:
                findings.append(Finding("GENERIC-MEMBER-DEFINITION", f"constructed member has no open member link: {member_id}"))
            if _text(member, "kind").lower() == "field":
                name = _text(member, "name")
                if name not in field_types:
                    findings.append(Finding("GENERIC-FIELD-LAYOUT", f"constructed field has no witness type: {member_id}"))
                elif _normalized_type(field_types[name]) != _normalized_type(_text(member, "type", "typeShape")):
                    findings.append(Finding("GENERIC-FIELD-TYPE", f"constructed field type differs from witness: {member_id}"))
                if member.get("fieldOffset") is None or not _bool(member, "fieldOffsetVerified"):
                    findings.append(Finding("GENERIC-FIELD-OFFSET", f"constructed field lacks verified offset: {member_id}"))

    # Storage closure is the only place a by-value edge is legal.  A producer
    # accidentally tagging method returns/parameters as storage would make
    # layout depend on call signatures and must remain a hard inventory error.
    for item in types:
        for edge in _list(item.get("dependencyEdges")):
            marker = " ".join(str(edge.get(key, "")) for key in ("edgeKind", "sourceKind", "origin", "usage", "relation")).lower()
            if edge.get("kind") == "by-value" and any(token in marker for token in ("return", "parameter", "method", "signature")):
                findings.append(Finding("STORAGE-EDGE", f"method/signature edge is mislabeled by-value storage on {_text(item, 'id')}"))
    return findings


def _tracked_cs(root: Path) -> tuple[set[str] | None, str | None]:
    try:
        result = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z", "--", "*.cs"],
            check=True, capture_output=True, text=True,
        )
    except (OSError, subprocess.CalledProcessError) as exc:
        return None, f"cannot enumerate tracked C# inputs: {exc}"
    return {path for path in result.stdout.split("\0") if path}, None


def check_sources(ir: dict[str, Any], source_root: Path | None) -> list[Finding]:
    findings: list[Finding] = []
    sources = _list(ir.get("sources"))
    paths: set[str] = set()
    for source in sources:
        path = _text(source, "path")
        digest = _text(source, "sha256").lower()
        if not path or path in paths:
            findings.append(Finding("SOURCE-DUPLICATE", f"duplicate or empty source path: {path!r}"))
        paths.add(path)
        if Path(path).is_absolute() or ".." in Path(path).parts:
            findings.append(Finding("SOURCE-PATH", f"source path is not repository-relative: {path!r}"))
        if not SHA256.fullmatch(digest):
            findings.append(Finding("SOURCE-HASH", f"invalid SHA-256 for {path!r}"))
        if not _text(source, "origin") or not _text(source, "disposition"):
            findings.append(Finding("SOURCE-DISPOSITION", f"source {path!r} lacks origin/disposition"))
        if source_root is not None and path:
            actual = source_root / Path(path)
            if not actual.is_file():
                findings.append(Finding("SOURCE-MISSING", f"tracked input is absent: {path}"))
            elif digest and SHA256.fullmatch(digest) and _sha(actual) != digest:
                findings.append(Finding("SOURCE-HASH-MISMATCH", f"source hash changed: {path}"))
    if source_root is not None:
        tracked, error = _tracked_cs(source_root)
        if error:
            findings.append(Finding("SOURCE-TRACKING", error))
        elif tracked is not None and tracked != paths:
            missing = sorted(tracked - paths)
            extra = sorted(paths - tracked)
            if missing:
                findings.append(Finding("SOURCE-UNINVENTORIED", "tracked C# files absent from IR: " + ", ".join(missing[:8])))
            if extra:
                findings.append(Finding("SOURCE-NOT-TRACKED", "IR inputs are not tracked C# files: " + ", ".join(extra[:8])))
    return findings


def _body_for_property(text: str, start: int, opening: str) -> bool:
    if opening == "=>":
        end = text.find(";", start)
        return end >= 0
    depth = 0
    end = start
    for index in range(start, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                end = index
                break
    body = text[start:end]
    return bool(re.search(r"\b(?:get|set|init)\s*(?:=>|\{)", body))


def _source_members(ir: dict[str, Any]) -> dict[tuple[str, str], list[dict[str, Any]]]:
    result: dict[tuple[str, str], list[dict[str, Any]]] = {}
    for member in _list(ir.get("members")):
        key = (_text(member, "sourcePath"), _text(member, "name"))
        result.setdefault(key, []).append(member)
    return result


def check_source_semantics(ir: dict[str, Any], source_root: Path | None) -> list[Finding]:
    if source_root is None:
        return []
    findings: list[Finding] = []
    sources = _source_map(ir)
    members = _source_members(ir)
    types = _list(ir.get("types"))
    type_by_path = {}
    for item in types:
        type_by_path.setdefault(_text(item, "sourcePath"), []).append(item)
    for relative, source in sources.items():
        path = source_root / relative
        if not path.is_file() or path.suffix.lower() != ".cs":
            continue
        text = path.read_text(encoding="utf-8")
        clean = re.sub(r"//[^\n]*|/\*.*?\*/", "", text, flags=re.S)
        for match in re.finditer(r"\b([A-Za-z_]\w*)\s*(=>|\{)", clean):
            name, opening = match.group(1), match.group(2)
            if opening == "{" and not _body_for_property(clean, match.end() - 1, opening):
                continue
            for member in members.get((relative, name), []):
                if _text(member, "kind").lower() not in {"property", "accessor", "propertysymbol"} and _text(member, "methodKind").lower() not in {"propertyget", "propertyset"}:
                    continue
                translation = _text(member, "translation").lower()
                if translation == "declaration" or not _text(member, "bodySha256"):
                    findings.append(Finding("PROPERTY-BODY", f"property body is mislabeled as declaration: {relative}:{name}"))

        # These small probes intentionally compare names and values, rather
        # than attempting to reproduce Roslyn's type system.
        for enum_match in re.finditer(r"\benum\s+[A-Za-z_]\w*[^\{]*\{", clean):
            start = enum_match.end()
            depth, end = 1, start
            while end < len(clean) and depth:
                depth += clean[end] == "{"
                depth -= clean[end] == "}"
                end += 1
            if depth:
                continue
            entries = [part.strip() for part in clean[start:end - 1].split(",") if part.strip()]
            names = [re.match(r"(?:\[[^]]*\]\s*)*([A-Za-z_]\w*)", entry) for entry in entries]
            names = [match.group(1) for match in names if match]
            enum_types = [item for item in type_by_path.get(relative, []) if _text(item, "kind").lower() == "enum"]
            if not enum_types:
                findings.append(Finding("ENUM-TYPE-DROP", f"enum declaration absent from IR: {relative}"))
                continue
            enum_members = [member for item in enum_types for member in _list(ir.get("members")) if _text(member, "containingTypeId") == _text(item, "id")]
            by_name = { _text(member, "name"): member for member in enum_members }
            for name in names:
                member = by_name.get(name)
                if member is None:
                    findings.append(Finding("ENUM-MEMBER-DROP", f"enum member absent from IR: {relative}:{name}"))
                elif "=" in next((entry for entry in entries if re.match(r"(?:\[[^]]*\]\s*)*" + re.escape(name) + r"\b", entry)), "") and "constantValue" not in member:
                    findings.append(Finding("ENUM-VALUE-DROP", f"enum alias/value absent from IR: {relative}:{name}"))
        for match in re.finditer(r"\bconst\s+[^;=]+\s+([A-Za-z_]\w*)\s*=", clean):
            name = match.group(1)
            candidates = members.get((relative, name), [])
            if not candidates or not any("constantValue" in item for item in candidates):
                findings.append(Finding("CONSTANT-DROP", f"constant absent from IR: {relative}:{name}"))
    return findings


def check_ir(ir: dict[str, Any], source_root: Path | None) -> list[Finding]:
    findings: list[Finding] = []
    if ir.get("schemaVersion") != 2:
        findings.append(Finding("SCHEMA", f"expected semantic IR schema 2, got {ir.get('schemaVersion')!r}"))
    commit = _text(ir, "cloneCommit")
    if commit != PINNED_COMMIT:
        findings.append(Finding("PIN", f"IR clone commit is not pinned: {commit!r}"))
    findings.extend(check_sources(ir, source_root))
    source_inventory = _source_map(ir)
    type_ids: set[str] = set()
    type_identities: set[str] = set()
    for item in _list(ir.get("types")):
        identity, symbol_id = _full_identity(item, "type"), _text(item, "id")
        if not symbol_id or symbol_id in type_ids:
            findings.append(Finding("TYPE-DUPLICATE", f"duplicate type identity: {symbol_id or identity}"))
        type_ids.add(symbol_id)
        if identity in type_identities:
            findings.append(Finding("TYPE-IDENTITY", f"duplicate full type signature: {identity}"))
        type_identities.add(identity)
        if _text(item, "origin").lower() == "generated" and not _text(item, "generatedFrom", "generatedFromId", "originatingSymbolId", "sourceSymbolId", "originatingId", "sourceDeclarationId", "originatingDeclaration"):
            findings.append(Finding("GENERATED-MAP", f"generated type has no originating declaration: {symbol_id}"))
        source_path, source_hash = _text(item, "sourcePath"), _text(item, "sourceSha256").lower()
        if _text(item, "origin").lower() in {"source", "original", "source-declaration"} and source_path not in source_inventory:
            findings.append(Finding("ORIGINAL-MAP", f"type source is not in source inventory: {symbol_id}"))
        if source_path in source_inventory and source_hash and source_hash != _text(source_inventory[source_path], "sha256").lower():
            findings.append(Finding("ORIGINAL-HASH", f"type source hash differs from inventory: {symbol_id}"))
        effective = item.get("effectiveSize")
        evidence = _text(item, "layoutEvidence", "sizeEvidence").lower()
        if effective is not None and (not evidence or any(word in evidence for word in ("declared", "attribute", "guess", "assumed")) or not any(word in evidence for word in ("oracle", "unmanaged", "observed", "measured", "verified", "fixture", "clr", "il-sizeof", "real-field-addresses", "array-stride", "embedding-offset"))):
            findings.append(Finding("LAYOUT-EVIDENCE", f"effective layout size lacks independent evidence: {symbol_id}"))
    member_ids: set[str] = set()
    member_identities: set[str] = set()
    for item in _list(ir.get("members")):
        identity, symbol_id = _full_identity(item, "member"), _text(item, "id")
        if not symbol_id or symbol_id in member_ids:
            findings.append(Finding("MEMBER-DUPLICATE", f"duplicate member identity: {symbol_id or identity}"))
        member_ids.add(symbol_id)
        if identity in member_identities:
            findings.append(Finding("MEMBER-IDENTITY", f"duplicate full member signature: {identity}"))
        member_identities.add(identity)
        if _text(item, "containingTypeId") not in type_ids:
            findings.append(Finding("MEMBER-TYPE", f"member points at unknown type: {symbol_id}"))
        if _text(item, "origin").lower() == "generated" and not _text(item, "generatedFrom", "generatedFromId", "originatingSymbolId", "sourceSymbolId", "originatingId", "sourceDeclarationId", "originatingDeclaration"):
            findings.append(Finding("GENERATED-MAP", f"generated member has no originating declaration: {symbol_id}"))
        source_path, source_hash = _text(item, "sourcePath"), _text(item, "sourceSha256").lower()
        if _text(item, "origin").lower() in {"source", "original", "source-declaration"} and source_path not in source_inventory:
            findings.append(Finding("ORIGINAL-MAP", f"member source is not in source inventory: {symbol_id}"))
        if source_path in source_inventory and source_hash and source_hash != _text(source_inventory[source_path], "sha256").lower():
            findings.append(Finding("ORIGINAL-HASH", f"member source hash differs from inventory: {symbol_id}"))
    findings.extend(check_source_semantics(ir, source_root))
    findings.extend(check_generic_witnesses(ir))
    return findings


def _scope_mappings(scope_map: dict[str, Any] | None) -> dict[str, dict[str, Any]]:
    if not scope_map:
        return {}
    rows = scope_map.get("mappings", scope_map.get("records", []))
    return {_record_id(row): row for row in _list(rows) if _record_id(row)}


def check_scope_map(scope_map: dict[str, Any] | None) -> list[Finding]:
    """Check narrow reviewed scope decisions without inspecting the full IR.

    In particular, an obsolete source attribute is not layout evidence.  A
    reviewed non-layout redirect must carry an explicit equal-extent witness,
    no added canonical fields, and a capability status that is distinct from
    the required legacy-descriptor path.
    """
    if not scope_map:
        return []
    findings: list[Finding] = []
    rows = _list(scope_map.get("mappings", scope_map.get("records", [])))
    seen: set[str] = set()
    for row in rows:
        identifier = _record_id(row)
        scope = _text(row, "scope", "deliveryScope")
        if not identifier:
            findings.append(Finding("SCOPE-MAP-IDENTITY", "scope-map row lacks a symbol identity"))
            continue
        if identifier in seen:
            findings.append(Finding("SCOPE-MAP-DUPLICATE", f"scope-map repeats {identifier}"))
        seen.add(identifier)
        if scope not in NATIVE_SCOPES | CLR_SCOPES:
            findings.append(Finding("SCOPE-MAP-SCOPE", f"scope-map row has invalid scope: {identifier}"))
        capability = _text(row, "capabilityStatus")
        witness = row.get("layoutEvidence")
        if scope == "clr-equivalent" and (capability == "reviewed-nonlayout-redirect" or isinstance(witness, dict)):
            if capability != "reviewed-nonlayout-redirect":
                findings.append(Finding("SCOPE-ALIAS-CAPABILITY", f"layout redirect lacks reviewed capability status: {identifier}"))
            if not isinstance(witness, dict):
                findings.append(Finding("SCOPE-ALIAS-LAYOUT", f"layout redirect lacks an extent witness: {identifier}"))
                continue
            legacy = _text(witness, "legacyExtent")
            canonical = _text(witness, "canonicalExtent")
            added = witness.get("addedCanonicalFields", [])
            if not legacy or not canonical or legacy.lower() != canonical.lower() or witness.get("layoutEquivalent") is not True:
                findings.append(Finding("SCOPE-LAYOUT-ALIAS", f"non-layout redirect claims incompatible extents: {identifier}"))
            if not isinstance(added, list) or added:
                findings.append(Finding("SCOPE-ADDED-FIELD-ALIAS", f"canonical added fields prevent alias equivalence: {identifier}"))
        if capability == "required-legacy-descriptor":
            if scope != "native-required":
                findings.append(Finding("SCOPE-LEGACY-CAPABILITY", f"legacy descriptor is not native-required: {identifier}"))
            if _text(row, "status") not in {"pending", "required"}:
                findings.append(Finding("SCOPE-LEGACY-STATUS", f"legacy descriptor is not pending delivery: {identifier}"))
        if capability == "build-only-reviewed":
            if scope != "clr-infrastructure" or row.get("buildOnly") is not True or not _text(row, "metadataKind"):
                findings.append(Finding("SCOPE-BUILD-METADATA", f"build-only row lacks explicit metadata evidence: {identifier}"))
            if _text(row, "canonicalId", "canonicalSymbolId"):
                findings.append(Finding("SCOPE-BUILD-CANONICAL", f"build-only row must not alias a native symbol: {identifier}"))
    return findings


def _evidence(record: dict[str, Any]) -> bool:
    return any(record.get(name) for name in ("evidence", "evidenceRefs", "tests", "testEvidence"))


def _evidence_items(record: dict[str, Any]) -> list[Any]:
    items: list[Any] = []
    for name in ("evidence", "evidenceRefs", "tests", "testEvidence"):
        value = record.get(name)
        if isinstance(value, (list, tuple)):
            items.extend(value)
        elif isinstance(value, (str, dict)):
            items.append(value)
    return items


def _evidence_valid(record: dict[str, Any], root: Path | None = None) -> bool:
    """Require non-empty evidence and resolve explicit evidence references."""
    items = _evidence_items(record)
    if not items:
        return False
    for item in items:
        if isinstance(item, str) and not item.strip():
            return False
        if isinstance(item, dict) and not any(str(value).strip() for value in item.values() if value is not None):
            return False
    if root is not None:
        for item in items:
            if isinstance(item, dict):
                reference = _text(item, "path", "file", "ref")
                if reference and (Path(reference).is_absolute() or _artifact_path(root, reference) is None):
                    return False
        for name in ("evidenceRefs", "testEvidence"):
            value = record.get(name)
            refs = value if isinstance(value, list) else [value] if isinstance(value, str) else []
            for reference in refs:
                if not isinstance(reference, str) or not reference.strip():
                    return False
                if Path(reference).is_absolute() or _artifact_path(root, reference) is None:
                    return False
    return True


def _artifact_manifest(document: dict[str, Any]) -> dict[str, dict[str, Any]]:
    value = next((document.get(key) for key in ("artifactManifest", "artifact_manifest", "manifest") if document.get(key) is not None), None)
    if isinstance(value, dict):
        bound = _text(value, "irSha256", "boundIrSha256", "semanticIrSha256")
        rows = value.get("entries", value.get("artifacts", value))
        if isinstance(rows, dict):
            return {
                key: ({**row, "irSha256": bound} if bound and not _text(row, "irSha256", "boundIrSha256", "semanticIrSha256") else row)
                for key, row in rows.items()
                if isinstance(key, str) and isinstance(row, dict)
            }
        values = _list(rows)
    else:
        bound = ""
        values = _list(value)
    result: dict[str, dict[str, Any]] = {}
    for row in values:
        if bound and not _text(row, "irSha256", "boundIrSha256", "semanticIrSha256"):
            row = {**row, "irSha256": bound}
        identifier = _record_id(row)
        if identifier:
            result[identifier] = row
    return result


def _framework_registry_names(value: str) -> set[str]:
    if not value.startswith("finite:"):
        return set()
    names: set[str] = set()
    for group in value.removeprefix("finite:").split(";"):
        pieces = [piece.strip() for piece in group.split(",") if piece.strip()]
        if not pieces:
            continue
        prefix = pieces[0].rsplit(".", 1)[0] + "." if len(pieces) > 1 else ""
        for index, piece in enumerate(pieces):
            name = (prefix + piece if prefix and index else piece).strip()
            names.add(name if name.startswith("global::") else "global::" + name)
    return names


def _record_with_manifest(
    record: dict[str, Any],
    manifest: dict[str, dict[str, Any]],
    ir_sha256: str | None,
) -> tuple[dict[str, Any], bool]:
    """Fill proof fields from a verified manifest, never from status labels."""
    identifier = _record_id(record)
    entry = manifest.get(identifier)
    if entry is None:
        return record, False
    bound = _text(entry, "irSha256", "boundIrSha256", "semanticIrSha256").lower()
    if not _bool(entry, "verified", "hashVerified") or not bound or not ir_sha256 or bound != ir_sha256.lower():
        return record, False
    merged = dict(entry)
    merged.update(record)
    return merged, True


def _artifact_proof(
    record: dict[str, Any],
    *,
    artifact_root: Path | None,
    digest_cache: dict[str, str | None],
    manifest: dict[str, dict[str, Any]],
    ir_sha256: str | None,
    kind: str,
    identifier: str,
) -> tuple[bool, list[Finding], dict[str, Any]]:
    proof_record, from_manifest = _record_with_manifest(record, manifest, ir_sha256)
    findings: list[Finding] = []
    artifact = _text(proof_record, "artifactPath", "rustArtifactPath", "emittedPath")
    artifact_hash = _text(proof_record, "artifactSha256", "rustArtifactSha256", "artifactHash").lower()
    if not artifact or not SHA256.fullmatch(artifact_hash):
        findings.append(Finding("DELIVERY-ARTIFACT", f"native {kind} {identifier} lacks a hashed Rust artifact"))
        return False, findings, proof_record
    if from_manifest and not _bool(proof_record, "verified", "hashVerified"):
        findings.append(Finding("DELIVERY-ARTIFACT", f"native {kind} {identifier} has an unverified manifest artifact"))
        return False, findings, proof_record
    if artifact_root is not None:
        actual = _artifact_path(artifact_root, artifact)
        if actual is None:
            findings.append(Finding("DELIVERY-ARTIFACT", f"Rust artifact is missing for {kind} {identifier}: {artifact}"))
            return False, findings, proof_record
        key = str(actual)
        if key not in digest_cache:
            digest_cache[key] = _sha(actual)
        if digest_cache[key] != artifact_hash:
            findings.append(Finding("DELIVERY-ARTIFACT-HASH", f"Rust artifact hash differs for {kind} {identifier}: {artifact}"))
            return False, findings, proof_record
    return True, findings, proof_record


def _ir_native(item: dict[str, Any]) -> bool:
    return _text(item, "classification").lower() in {"native-source", "native-generated"}


def _derived_scope(
    ir_item: dict[str, Any],
    reviewed: dict[str, Any],
    record: dict[str, Any],
) -> str:
    reviewed_scope = _text(reviewed, "scope", "deliveryScope")
    if reviewed_scope in NATIVE_SCOPES | CLR_SCOPES:
        return reviewed_scope
    if _ir_native(ir_item):
        return "native-required"
    classification = _text(ir_item, "classification").lower()
    if classification in {"runtime-support", "compiler-infrastructure"}:
        return "clr-infrastructure"
    # Small historical fixtures predate IR classification.  Their explicit
    # scope remains usable, but a classified native IR row never reaches this
    # fallback and therefore cannot be relabeled by coverage metadata.
    record_scope = _text(record, "scope", "deliveryScope")
    return record_scope if record_scope in NATIVE_SCOPES | CLR_SCOPES else ""


def _native_delivery(
    kind: str,
    identifier: str,
    record: dict[str, Any],
    *,
    artifact_root: Path | None,
    digest_cache: dict[str, str | None],
    manifest: dict[str, dict[str, Any]],
    ir_sha256: str | None,
) -> tuple[list[Finding], bool]:
    findings: list[Finding] = []
    artifact_ok, artifact_findings, proof_record = _artifact_proof(
        record,
        artifact_root=artifact_root,
        digest_cache=digest_cache,
        manifest=manifest,
        ir_sha256=ir_sha256,
        kind=kind,
        identifier=identifier,
    )
    findings.extend(artifact_findings)
    status = _text(proof_record, "status", "translation", "disposition").lower()
    verified = _bool(proof_record, "verified", "evidenceVerified")
    if status in BAD_STATUSES or status not in DELIVERY_COMPLETE_STATUSES or not verified:
        findings.append(Finding("DELIVERY-UNRESOLVED", f"native {kind} {identifier} is not verified delivery (status={status or 'missing'})"))
    rust_path = _text(proof_record, "rustPath", "rustType", "rustSymbol")
    if not rust_path:
        findings.append(Finding("DELIVERY-RUST-MAPPING", f"native {kind} {identifier} lacks a Rust mapping"))
    if not _evidence_valid(proof_record, artifact_root):
        findings.append(Finding("DELIVERY-EVIDENCE", f"native {kind} {identifier} has empty or unresolved evidence"))
    return findings, status in DELIVERY_COMPLETE_STATUSES and verified and artifact_ok and bool(rust_path) and _evidence_valid(proof_record, artifact_root)


def _artifact_path(root: Path | None, relative: str) -> Path | None:
    if root is None or not relative or Path(relative).is_absolute():
        return None
    candidates = [root / relative, root / "rust" / relative]
    logical = Path(relative)
    if logical.suffix == ".rs":
        module = logical.with_suffix("") / "mod.rs"
        candidates.extend((root / module, root / "rust" / module))
    return next((path for path in candidates if path.is_file()), None)


def _generated_native_required(record: dict[str, Any]) -> bool:
    """Keep generated native behavior out of the CLR-exclusion escape hatch."""
    text = " ".join(_text(record, name) for name in ("id", "symbolId", "name", "sourcePath", "classification")).lower()
    return any(token in text for token in ("inheritance", "virtualtable", "vtable", "fixedarray", "agentgetter", "infoproxy", "getter"))


def check_coverage(
    ir: dict[str, Any],
    coverage: dict[str, Any],
    *,
    ir_sha256: str | None = None,
    artifact_root: Path | None = None,
    scope_map: dict[str, Any] | None = None,
) -> list[Finding]:
    """Reconcile the emitter's independent ``types`` and ``members`` rows.

    A status is never delivery by itself. Native rows need a verified Rust
    artifact and evidence. CLR equivalences need a reviewed map entry and a
    canonical native row; generated provenance alone cannot classify a row as
    infrastructure.
    """
    findings: list[Finding] = []
    findings.extend(check_scope_map(scope_map))
    if coverage.get("schemaVersion") != 2:
        findings.append(Finding("COVERAGE-SCHEMA", "emitter coverage must use schema 2"))
    provenance = _provenance(coverage)
    commit = _text(coverage, "cloneCommit") or _text(provenance, "cloneCommit")
    if commit != _text(ir, "cloneCommit") or commit != PINNED_COMMIT:
        findings.append(Finding("COVERAGE-PIN", "coverage must carry the pinned commit matching the IR"))
    expected_ir = (_text(coverage, "irSha256", "irHash", "semanticIrSha256") or _text(provenance, "irSha256")).lower()
    if not SHA256.fullmatch(expected_ir):
        findings.append(Finding("COVERAGE-IR-HASH", "coverage must carry an exact SHA-256 of the semantic IR"))
    elif ir_sha256 is not None and expected_ir != ir_sha256.lower():
        findings.append(Finding("COVERAGE-IR-HASH", "coverage IR hash differs from the supplied semantic IR"))
    manifest = _artifact_manifest(coverage)
    artifact_digests: dict[str, str | None] = {}
    ir_sources = {_text(item, "path"): _text(item, "sha256").lower() for item in _list(ir.get("sources"))}
    declared_sources = _coverage_sources(coverage)
    coverage_sources: dict[str, str] = {}
    for item in declared_sources:
        path, digest = _text(item, "path"), _text(item, "sha256").lower()
        coverage_sources[path] = digest
        if path not in ir_sources:
            findings.append(Finding("COVERAGE-SOURCE", f"coverage names unknown source: {path}"))
        elif digest != ir_sources[path]:
            findings.append(Finding("COVERAGE-HASH", f"coverage source hash differs: {path}"))
    if coverage_sources != ir_sources:
        findings.append(Finding("COVERAGE-SOURCE-HASH", "coverage source hashes are not an exact set match for the IR"))

    mappings = _scope_mappings(scope_map)
    rows_by_kind: dict[str, dict[str, dict[str, Any]]] = {}
    for kind in ("type", "member"):
        rows_by_kind[kind] = {}
        for record in _coverage_rows(coverage, kind):
            identifier = _record_id(record)
            if not identifier or identifier in rows_by_kind[kind]:
                findings.append(Finding("COVERAGE-DUPLICATE", f"duplicate/empty {kind} coverage identity: {identifier!r}"))
            rows_by_kind[kind][identifier] = record

    required = [("type", item) for item in _list(ir.get("types"))] + [("member", item) for item in _list(ir.get("members"))]
    ir_by_kind = {
        "type": {_text(item, "id"): item for item in _list(ir.get("types"))},
        "member": {_text(item, "id"): item for item in _list(ir.get("members"))},
    }
    required_ids = {(kind, _text(item, "id")) for kind, item in required}
    for kind, item in required:
        identifier = _record_id(item)
        record = rows_by_kind[kind].get(identifier)
        if record is None:
            findings.append(Finding("DELIVERY-GAP", f"no delivery coverage for {kind} {identifier}"))
            continue
        reviewed = mappings.get(identifier, {})
        scope = _derived_scope(item, reviewed, record)
        if _ir_native(item) and _text(record, "classification").lower() in {"compiler-infrastructure", "runtime-support"}:
            findings.append(Finding("SCOPE-NATIVE-REQUIRED", f"coverage reclassifies IR-native {kind} as {_text(record, 'classification')}: {identifier}"))
        if _ir_native(item) and _text(record, "scope", "deliveryScope") in CLR_SCOPES and _text(reviewed, "capabilityStatus") != "reviewed-nonlayout-redirect":
            findings.append(Finding("SCOPE-NATIVE-REQUIRED", f"coverage claims CLR scope for IR-native {kind}: {identifier}"))
        if not _ir_native(item) and _text(item, "classification").lower() in {"compiler-infrastructure", "runtime-support"} and _text(record, "classification").lower() in {"native-source", "native-generated"}:
            findings.append(Finding("SCOPE-CLASSIFICATION", f"coverage promotes non-native IR {kind} to native: {identifier}"))
        if _legacy_source_required(record):
            if scope in CLR_SCOPES:
                findings.append(Finding("SCOPE-LEGACY-NATIVE", f"legacy source-root row cannot be CLR-only: {identifier}"))
            scope = "native-required"
        reviewed_capability = _text(reviewed, "capabilityStatus")
        if reviewed_capability == "required-legacy-descriptor" and scope != "native-required":
            findings.append(Finding("SCOPE-MAP-CONFLICT", f"legacy descriptor coverage cannot be CLR-equivalent: {identifier}"))
            scope = "native-required"
        if _ir_native(item) and scope in CLR_SCOPES and reviewed_capability != "reviewed-nonlayout-redirect":
            findings.append(Finding("SCOPE-NATIVE-REQUIRED", f"IR-native {kind} {identifier} cannot be classified as CLR-only"))
            scope = "native-required"
        if scope not in NATIVE_SCOPES | CLR_SCOPES:
            findings.append(Finding("SCOPE-CLASSIFICATION", f"{kind} {identifier} lacks explicit native-vs-CLR scope"))
            status = _text(record, "status", "translation", "disposition").lower()
            if status in BAD_STATUSES or status not in DELIVERY_COMPLETE_STATUSES or not _bool(record, "verified", "evidenceVerified"):
                findings.append(Finding("DELIVERY-UNRESOLVED", f"unscoped {kind} {identifier} is not verified delivery (status={status or 'missing'})"))
            if not _text(record, "artifactPath", "rustArtifactPath", "emittedPath") or not SHA256.fullmatch(_text(record, "artifactSha256", "rustArtifactSha256", "artifactHash").lower()):
                findings.append(Finding("DELIVERY-ARTIFACT", f"unscoped {kind} {identifier} lacks a hashed Rust artifact"))
            if not _evidence(record):
                findings.append(Finding("DELIVERY-EVIDENCE", f"unscoped {kind} {identifier} has empty evidence"))
            continue
        status = _text(record, "status", "translation", "disposition").lower()
        evidence_record = record if _evidence_valid(record, artifact_root) else reviewed
        if not _evidence_valid(evidence_record, artifact_root):
            findings.append(Finding("DELIVERY-EVIDENCE", f"{kind} {identifier} has empty or unresolved evidence"))
        if scope in CLR_SCOPES:
            if _generated_native_required(record):
                findings.append(Finding("SCOPE-NATIVE-REQUIRED", f"generated native behavior cannot be classified as CLR-only: {identifier}"))
            if identifier not in mappings:
                findings.append(Finding("SCOPE-REVIEW", f"CLR row {identifier} is not present in the reviewed scope map"))
            canonical = _text(record, "canonicalId", "canonicalSymbolId") or _text(reviewed, "canonicalId", "canonicalSymbolId")
            reason = _text(record, "reason", "equivalenceReason") or _text(reviewed, "reason", "equivalenceReason")
            if scope == "clr-equivalent" and (not canonical or (kind, canonical) not in required_ids):
                findings.append(Finding("SCOPE-CANONICAL", f"{kind} {identifier} lacks a canonical native mapping"))
            if reviewed_capability == "reviewed-nonlayout-redirect" and canonical:
                canonical_record = rows_by_kind[kind].get(canonical)
                canonical_item = ir_by_kind[kind].get(canonical, {})
                canonical_reviewed = mappings.get(canonical, {})
                canonical_scope = _derived_scope(canonical_item, canonical_reviewed, canonical_record or {})
                canonical_findings, canonical_delivered = _native_delivery(
                    kind,
                    canonical,
                    canonical_record or {},
                    artifact_root=artifact_root,
                    digest_cache=artifact_digests,
                    manifest=manifest,
                    ir_sha256=expected_ir,
                ) if canonical_record is not None else ([], False)
                if canonical_record is None or canonical_scope not in NATIVE_SCOPES or not canonical_delivered:
                    findings.append(Finding("SCOPE-CANONICAL-DELIVERY", f"redirect target is not implemented native delivery: {identifier}"))
            if not reason:
                findings.append(Finding("SCOPE-REASON", f"{kind} {identifier} lacks a reviewed CLR equivalence reason"))
            if status not in {"mapped", "equivalent", "excluded", "verified"}:
                findings.append(Finding("DELIVERY-UNRESOLVED", f"CLR row {identifier} is not explicitly mapped (status={status or 'missing'})"))
            continue
        verified = _bool(record, "verified", "evidenceVerified")
        native_findings, native_delivered = _native_delivery(
            kind,
            identifier,
            record,
            artifact_root=artifact_root,
            digest_cache=artifact_digests,
            manifest=manifest,
            ir_sha256=expected_ir,
        )
        findings.extend(native_findings)
        if reviewed_capability == "required-legacy-descriptor" and not native_delivered:
            findings.append(Finding("SCOPE-PENDING", f"legacy descriptor remains pending native delivery: {identifier}"))
    for kind, rows in rows_by_kind.items():
        for identifier in rows:
            if (kind, identifier) not in required_ids:
                framework_source = _text(rows[identifier], "sourcePath").removeprefix("framework://")
                framework_names = _framework_registry_names(_text(provenance, "frameworkRegistry"))
                if kind == "type" and identifier.startswith("T:framework:") and framework_source in framework_names:
                    continue
                findings.append(Finding("COVERAGE-EXTRA", f"coverage has unknown {kind} identity: {identifier}"))
    return findings


class _FindingAccumulator:
    """Bounded findings for the large current capture."""

    def __init__(self, limit: int = 20) -> None:
        self.limit = limit
        self.first: list[Finding] = []
        self.histogram: dict[str, int] = {}
        self.total = 0

    def add(self, code: str, message: str) -> None:
        self.total += 1
        self.histogram[code] = self.histogram.get(code, 0) + 1
        if len(self.first) < self.limit:
            self.first.append(Finding(code, message))


class _StreamingJson:
    """One-pass top-level JSON array reader with bounded object retention."""

    def __init__(self, path: Path) -> None:
        self.file = path.open("rb")
        self.decoder = codecs.getincrementaldecoder("utf-8")()
        self.decoder_json = json.JSONDecoder()
        self.buffer = ""
        self.position = 0
        self.eof = False
        self.finalized = False
        self.digest = hashlib.sha256()

    def close(self) -> None:
        self.file.close()

    def more(self) -> bool:
        if self.eof:
            return False
        chunk = self.file.read(1024 * 1024)
        if not chunk:
            self.buffer += self.decoder.decode(b"", final=True)
            self.eof = True
            self.finalized = True
            return False
        self.digest.update(chunk)
        self.buffer += self.decoder.decode(chunk, final=False)
        return True

    def compact(self) -> None:
        if self.position >= 1024 * 1024:
            self.buffer = self.buffer[self.position:]
            self.position = 0

    def whitespace(self) -> None:
        while True:
            while self.position < len(self.buffer) and self.buffer[self.position].isspace():
                self.position += 1
            if self.position < len(self.buffer):
                return
            if not self.more():
                raise ValueError("unexpected end of JSON")

    def value(self) -> Any:
        while True:
            self.whitespace()
            try:
                value, end = self.decoder_json.raw_decode(self.buffer, self.position)
                self.position = end
                self.compact()
                return value
            except json.JSONDecodeError as error:
                if self.eof:
                    raise
                if not self.more():
                    raise

    def array(self, callback: Any) -> int:
        self.whitespace()
        if self.buffer[self.position] != "[":
            raise ValueError("expected top-level array")
        self.position += 1
        count = 0
        while True:
            self.whitespace()
            if self.buffer[self.position] == "]":
                self.position += 1
                return count
            callback(self.value())
            count += 1
            self.whitespace()
            separator = self.buffer[self.position]
            self.position += 1
            if separator == "]":
                return count
            if separator != ",":
                raise ValueError("expected array separator")

    def top_level(self, array_callbacks: dict[str, Any], value_callbacks: dict[str, Any] | None = None) -> dict[str, Any]:
        value_callbacks = value_callbacks or {}
        self.whitespace()
        if self.buffer[self.position] != "{":
            raise ValueError("expected top-level object")
        self.position += 1
        metadata: dict[str, Any] = {}
        while True:
            self.whitespace()
            if self.buffer[self.position] == "}":
                self.position += 1
                return metadata
            key = self.value()
            self.whitespace()
            if self.buffer[self.position] != ":":
                raise ValueError("expected object colon")
            self.position += 1
            if key in array_callbacks:
                self.array(array_callbacks[key])
            elif key in value_callbacks:
                value_callbacks[key](self.value())
            else:
                metadata[key] = self.value()
            self.whitespace()
            separator = self.buffer[self.position]
            self.position += 1
            if separator == "}":
                return metadata
            if separator != ",":
                raise ValueError("expected object separator")


def _stream_capture(
    path: Path,
    callbacks: dict[str, Any],
    value_callbacks: dict[str, Any] | None = None,
) -> tuple[dict[str, Any], str]:
    stream = _StreamingJson(path)
    try:
        metadata = stream.top_level(callbacks, value_callbacks)
        return metadata, stream.digest.hexdigest()
    finally:
        stream.close()


def _stream_ir_inventory(
    ir_path: Path,
    source_root: Path | None,
) -> tuple[_FindingAccumulator, dict[str, Any]]:
    """Inventory a large IR without falling back to an unbounded JSON load."""
    findings = _FindingAccumulator()
    counts = {"sources": 0, "types": 0, "members": 0, "unsupported": 0, "layoutWitnesses": 0}
    source_hashes: dict[str, str] = {}
    type_ids: set[str] = set()
    member_ids: set[str] = set()
    generic_ids: set[str] = set()
    layout_ids: set[str] = set()
    layout_gaps = 0

    def source(item: dict[str, Any]) -> None:
        counts["sources"] += 1
        path = _text(item, "path")
        digest = _text(item, "sha256").lower()
        if not path or not SHA256.fullmatch(digest):
            findings.add("SOURCE-HASH", f"invalid source hash: {path!r}")
        if path in source_hashes:
            findings.add("SOURCE-DUPLICATE", f"duplicate source path: {path}")
        source_hashes[path] = digest

    def type_row(item: dict[str, Any]) -> None:
        nonlocal layout_gaps
        counts["types"] += 1
        identifier = _text(item, "id")
        if not identifier or identifier in type_ids:
            findings.add("TYPE-DUPLICATE", f"duplicate type identity: {identifier!r}")
        type_ids.add(identifier)
        if item.get("isGenericInstance") is True:
            generic_ids.add(identifier)
        if _text(item, "origin").lower() == "source" and _text(item, "classification") == "native-source" and item.get("effectiveSize") is None:
            layout_gaps += 1

    def member_row(item: dict[str, Any]) -> None:
        counts["members"] += 1
        identifier = _text(item, "id")
        if not identifier or identifier in member_ids:
            findings.add("MEMBER-DUPLICATE", f"duplicate member identity: {identifier!r}")
        member_ids.add(identifier)

    def unsupported(_: dict[str, Any]) -> None:
        counts["unsupported"] += 1

    def layout(item: dict[str, Any]) -> None:
        counts["layoutWitnesses"] += 1
        identifier = _text(item, "typeId")
        if identifier:
            layout_ids.add(identifier)

    try:
        metadata, digest = _stream_capture(
            ir_path,
            {"sources": source, "types": type_row, "members": member_row, "unsupported": unsupported, "closedGenericLayouts": layout},
        )
    except (OSError, ValueError, json.JSONDecodeError) as error:
        findings.add("IR-READ", str(error))
        return findings, {"irCounts": counts}

    if metadata.get("schemaVersion") != 2:
        findings.add("SCHEMA", f"expected semantic IR schema 2, got {metadata.get('schemaVersion')!r}")
    if _text(metadata, "cloneCommit") != PINNED_COMMIT:
        findings.add("PIN", "IR clone commit is not pinned")
    if layout_gaps:
        findings.add("LAYOUT-WITNESS-GAPS", f"{layout_gaps} native source types lack effective layout evidence")
    missing_layouts = len(generic_ids - layout_ids)
    if missing_layouts:
        findings.add("GENERIC-LAYOUT-MISSING", f"{missing_layouts} constructed generic types lack closed layout witnesses")
    if source_root is not None:
        for relative, expected in source_hashes.items():
            path = source_root / relative
            if not path.is_file():
                findings.add("SOURCE-MISSING", f"tracked input is absent: {relative}")
            elif _sha(path) != expected:
                findings.add("SOURCE-HASH-MISMATCH", f"source hash changed: {relative}")
    return findings, {"irCounts": counts, "irSha256": digest, "genericLayoutGaps": missing_layouts}


def _current_capture_validation(
    ir_path: Path,
    coverage_path: Path,
    source_root: Path | None,
    scope_map: dict[str, Any] | None,
    artifact_root: Path | None,
) -> tuple[_FindingAccumulator, dict[str, Any]]:
    """Validate the current capture without materializing either large array."""
    findings = _FindingAccumulator()
    type_ids: set[str] = set()
    member_ids: set[str] = set()
    ir_type_rows: dict[str, dict[str, Any]] = {}
    ir_member_rows: dict[str, dict[str, Any]] = {}
    source_type_ids: set[str] = set()
    source_member_ids: set[str] = set()
    ir_sources: dict[str, dict[str, Any]] = {}
    generic_instances: dict[str, dict[str, Any]] = {}
    generic_members: list[dict[str, Any]] = []
    closed_layouts: dict[str, dict[str, Any]] = {}
    ir_counts = {"sources": 0, "types": 0, "members": 0, "unsupported": 0, "layoutWitnesses": 0}
    source_layout_gaps = 0
    type_identities: set[str] = set()
    member_identities: set[str] = set()

    def source(item: dict[str, Any]) -> None:
        path = _text(item, "path")
        if path:
            ir_sources[path] = item
            ir_counts["sources"] += 1

    def type_row(item: dict[str, Any]) -> None:
        nonlocal source_layout_gaps
        ir_counts["types"] += 1
        identifier = _text(item, "id")
        identity = _full_identity(item, "type")
        if not identifier or identifier in type_ids:
            findings.add("TYPE-DUPLICATE", f"duplicate type identity: {identifier or identity}")
        type_ids.add(identifier)
        ir_type_rows[identifier] = {"classification": _text(item, "classification"), "origin": _text(item, "origin")}
        if identity in type_identities:
            findings.add("TYPE-IDENTITY", f"duplicate full type signature: {identity}")
        type_identities.add(identity)
        if _text(item, "origin").lower() == "source":
            source_type_ids.add(identifier)
        if item.get("isGenericInstance") is True:
            generic_instances[identifier] = {
                "definition": _text(item, "genericDefinitionId"),
                "arguments": item.get("genericArguments"),
                "signature": _text(item, "signature"),
                "size": item.get("effectiveSize"),
                "stride": item.get("effectiveStride"),
                "alignment": item.get("alignment"),
            }
        source_hash = _text(item, "sourceSha256").lower()
        source_path = _text(item, "sourcePath")
        if source_path in ir_sources and source_hash and source_hash != _text(ir_sources[source_path], "sha256").lower():
            findings.add("ORIGINAL-HASH", f"type source hash differs from inventory: {identifier}")
        if _text(item, "origin").lower() == "source" and item.get("effectiveSize") is None and _text(item, "classification") == "native-source":
            source_layout_gaps += 1

    def member_row(item: dict[str, Any]) -> None:
        ir_counts["members"] += 1
        identifier = _text(item, "id")
        identity = _full_identity(item, "member")
        if not identifier or identifier in member_ids:
            findings.add("MEMBER-DUPLICATE", f"duplicate member identity: {identifier or identity}")
        member_ids.add(identifier)
        owner = ir_type_rows.get(_text(item, "containingTypeId"), {})
        ir_member_rows[identifier] = {
            "classification": _text(item, "classification") or _text(owner, "classification"),
            "origin": _text(item, "origin"),
        }
        if identity in member_identities:
            findings.add("MEMBER-IDENTITY", f"duplicate full member signature: {identity}")
        member_identities.add(identity)
        if _text(item, "containingTypeId") not in type_ids:
            findings.add("MEMBER-TYPE", f"member points at unknown type: {identifier}")
        if _text(item, "origin").lower() == "source":
            source_member_ids.add(identifier)
        if _text(item, "genericDefinitionMemberId"):
            generic_members.append({
                "id": identifier,
                "definition": _text(item, "genericDefinitionMemberId"),
                "owner": _text(item, "containingTypeId"),
                "kind": _text(item, "kind").lower(),
                "name": _text(item, "name"),
                "type": _text(item, "type", "typeShape"),
                "offset": item.get("fieldOffset"),
                "offsetVerified": _bool(item, "fieldOffsetVerified"),
            })
        source_hash = _text(item, "sourceSha256").lower()
        source_path = _text(item, "sourcePath")
        if source_path in ir_sources and source_hash and source_hash != _text(ir_sources[source_path], "sha256").lower():
            findings.add("ORIGINAL-HASH", f"member source hash differs from inventory: {identifier}")

    def unsupported(_: dict[str, Any]) -> None:
        ir_counts["unsupported"] += 1

    def closed_layout(item: dict[str, Any]) -> None:
        identifier = _text(item, "typeId")
        if identifier:
            closed_layouts[identifier] = item
        ir_counts["layoutWitnesses"] += 1

    try:
        ir_metadata, ir_sha = _stream_capture(
            ir_path,
            {"sources": source, "types": type_row, "members": member_row, "unsupported": unsupported, "closedGenericLayouts": closed_layout},
        )
    except (OSError, ValueError, json.JSONDecodeError) as error:
        findings.add("IR-READ", str(error))
        return findings, {"irCounts": ir_counts}

    if ir_metadata.get("schemaVersion") != 2:
        findings.add("SCHEMA", f"expected semantic IR schema 2, got {ir_metadata.get('schemaVersion')!r}")
    if _text(ir_metadata, "cloneCommit") != PINNED_COMMIT:
        findings.add("PIN", "IR clone commit is not pinned")
    if source_layout_gaps:
        findings.add("LAYOUT-WITNESS-GAPS", f"{source_layout_gaps} native source types lack effective layout evidence")
    for item in generic_members:
        if item["definition"] not in member_ids:
            findings.add("GENERIC-MEMBER-DEFINITION", f"constructed member has no open member link: {item['id']}")
    missing_generic_layouts = sum(identifier not in closed_layouts for identifier in generic_instances)
    if missing_generic_layouts:
        findings.add("GENERIC-LAYOUT-MISSING", f"{missing_generic_layouts} constructed generic types lack closed layout witnesses")

    # Canonical source hashes are compared to the IR inventory and, when a
    # clone is supplied, to the actual pinned source files.
    if source_root is not None:
        for relative, source_item in ir_sources.items():
            path = source_root / relative
            if not path.is_file():
                findings.add("SOURCE-MISSING", f"tracked input is absent: {relative}")
            elif _text(source_item, "sha256") and _sha(path) != _text(source_item, "sha256").lower():
                findings.add("SOURCE-HASH-MISMATCH", f"source hash changed: {relative}")

    coverage_type_ids: set[str] = set()
    coverage_member_ids: set[str] = set()
    source_type_status: dict[str, tuple[str, str]] = {}
    source_member_status: dict[str, tuple[str, str]] = {}
    coverage_counts: dict[str, int] = {"types": 0, "members": 0, "framework": 0}
    coverage_classes: dict[str, int] = {}
    coverage_statuses: dict[str, int] = {}
    artifact_cache: dict[str, str | None] = {}
    artifact_presence: dict[str, bool] = {}
    manifest: dict[str, dict[str, Any]] = {}
    mappings = _scope_mappings(scope_map)
    for finding in check_scope_map(scope_map):
        findings.add(finding.code, finding.message)
    reviewed_ids = set(mappings)
    reviewed_ids.update(
        _text(row, "canonicalId", "canonicalSymbolId")
        for row in mappings.values()
        if _text(row, "canonicalId", "canonicalSymbolId")
    )
    reviewed_coverage: dict[str, dict[str, Any]] = {}
    native_type_gaps = 0
    native_member_gaps = 0
    native_type_proof_gaps = 0
    native_member_proof_gaps = 0
    native_artifact_gaps = 0
    native_evidence_gaps = 0
    native_rust_mapping_gaps = 0
    native_verification_gaps = 0
    reviewed_delivery: dict[str, bool] = {}
    allowed_framework = {
        "global::System.Numerics.Vector3", "global::System.Numerics.Vector4", "global::System.Numerics.Quaternion",
        "global::System.Numerics.Matrix4x4", "global::System.Half", "global::System.Guid",
        "global::System.Drawing.Point", "global::System.Drawing.PointF",
    }
    framework_rows: set[str] = set()

    def artifact_exists(relative: str) -> bool:
        if relative not in artifact_presence:
            artifact_presence[relative] = bool(relative) and _artifact_path(artifact_root, relative) is not None
        return artifact_presence[relative]

    def coverage_type(item: dict[str, Any]) -> None:
        nonlocal native_type_gaps, native_type_proof_gaps, native_artifact_gaps
        nonlocal native_evidence_gaps, native_rust_mapping_gaps, native_verification_gaps
        coverage_counts["types"] += 1
        identifier = _record_id(item)
        if identifier in coverage_type_ids:
            findings.add("COVERAGE-DUPLICATE", f"duplicate type coverage identity: {identifier}")
        coverage_type_ids.add(identifier)
        classification = _text(item, "classification")
        status = _text(item, "status").lower()
        coverage_classes[classification] = coverage_classes.get(classification, 0) + 1
        coverage_statuses[status] = coverage_statuses.get(status, 0) + 1
        if identifier in source_type_ids:
            source_type_status[identifier] = (status, classification)
        if identifier in reviewed_ids:
            reviewed_coverage[identifier] = item
        ir_item = ir_type_rows.get(identifier, {})
        reviewed = mappings.get(identifier, {})
        scope = _derived_scope(ir_item, reviewed, item)
        if _ir_native(ir_item) and classification in {"compiler-infrastructure", "runtime-support"}:
            findings.add("SCOPE-NATIVE-REQUIRED", f"coverage reclassifies IR-native type as {classification}: {identifier}")
        if _ir_native(ir_item) and _text(item, "scope", "deliveryScope") in CLR_SCOPES and _text(reviewed, "capabilityStatus") != "reviewed-nonlayout-redirect":
            findings.add("SCOPE-NATIVE-REQUIRED", f"coverage claims CLR scope for IR-native type: {identifier}")
        if not _ir_native(ir_item) and _text(ir_item, "classification").lower() in {"compiler-infrastructure", "runtime-support"} and classification in {"native-source", "native-generated"}:
            findings.add("SCOPE-CLASSIFICATION", f"coverage promotes non-native IR type to native: {identifier}")
        if _legacy_source_required(item) or _text(reviewed, "capabilityStatus") == "required-legacy-descriptor":
            scope = "native-required"
        if _ir_native(ir_item) and scope in CLR_SCOPES and _text(reviewed, "capabilityStatus") != "reviewed-nonlayout-redirect":
            findings.add("SCOPE-NATIVE-REQUIRED", f"IR-native type cannot be classified as CLR-only: {identifier}")
            scope = "native-required"
        if scope in NATIVE_SCOPES:
            native_findings, delivered = _native_delivery(
                "type", identifier, item, artifact_root=artifact_root, digest_cache=artifact_cache,
                manifest=manifest, ir_sha256=ir_sha,
            )
            for finding in native_findings:
                findings.add(finding.code, finding.message)
            reviewed_delivery[identifier] = delivered
            if status not in DELIVERY_COMPLETE_STATUSES:
                native_type_gaps += 1
            if not delivered:
                native_type_proof_gaps += 1
            codes = {finding.code for finding in native_findings}
            native_artifact_gaps += "DELIVERY-ARTIFACT" in codes or "DELIVERY-ARTIFACT-HASH" in codes
            native_evidence_gaps += "DELIVERY-EVIDENCE" in codes
            native_rust_mapping_gaps += "DELIVERY-RUST-MAPPING" in codes
            native_verification_gaps += "DELIVERY-UNRESOLVED" in codes
        elif scope in CLR_SCOPES:
            evidence_record = item if _evidence_valid(item, artifact_root) else reviewed
            if not _evidence_valid(evidence_record, artifact_root):
                findings.add("DELIVERY-EVIDENCE", f"CLR type {identifier} has empty or unresolved evidence")
        source_path = _text(item, "sourcePath")
        if source_path.startswith("framework://"):
            coverage_counts["framework"] += 1
            framework_rows.add(source_path.removeprefix("framework://"))
        if _legacy_source_required(item) and classification not in {"native-source", "native-generated"}:
            findings.add("SCOPE-LEGACY-NATIVE", f"legacy source-root type is not native-required: {identifier}")
        emitted = _text(item, "emittedPath", "artifactPath", "rustArtifactPath")
        if emitted and not artifact_exists(emitted):
            findings.add("DELIVERY-ARTIFACT", f"Rust artifact is missing for type {identifier}: {emitted}")
        if classification == "native-source" and source_path and not source_path.startswith("framework://") and source_path not in ir_sources:
            findings.add("SOURCE-EVIDENCE", f"native source type names unknown source: {identifier}")

    def coverage_member(item: dict[str, Any]) -> None:
        nonlocal native_member_gaps, native_member_proof_gaps, native_artifact_gaps
        nonlocal native_evidence_gaps, native_rust_mapping_gaps, native_verification_gaps
        coverage_counts["members"] += 1
        identifier = _record_id(item)
        if identifier in coverage_member_ids:
            findings.add("COVERAGE-DUPLICATE", f"duplicate member coverage identity: {identifier}")
        coverage_member_ids.add(identifier)
        status = _text(item, "status").lower()
        coverage_statuses[status] = coverage_statuses.get(status, 0) + 1
        if identifier in source_member_ids:
            source_member_status[identifier] = (status, _text(item, "classification"))
        if identifier in reviewed_ids:
            reviewed_coverage[identifier] = item
        ir_item = ir_member_rows.get(identifier, {})
        reviewed = mappings.get(identifier, {})
        scope = _derived_scope(ir_item, reviewed, item)
        if _ir_native(ir_item) and _text(item, "classification").lower() in {"compiler-infrastructure", "runtime-support"}:
            findings.add("SCOPE-NATIVE-REQUIRED", f"coverage reclassifies IR-native member as {_text(item, 'classification')}: {identifier}")
        if _ir_native(ir_item) and _text(item, "scope", "deliveryScope") in CLR_SCOPES and _text(reviewed, "capabilityStatus") != "reviewed-nonlayout-redirect":
            findings.add("SCOPE-NATIVE-REQUIRED", f"coverage claims CLR scope for IR-native member: {identifier}")
        if not _ir_native(ir_item) and _text(ir_item, "classification").lower() in {"compiler-infrastructure", "runtime-support"} and _text(item, "classification").lower() in {"native-source", "native-generated"}:
            findings.add("SCOPE-CLASSIFICATION", f"coverage promotes non-native IR member to native: {identifier}")
        if _legacy_source_required(item) or _text(reviewed, "capabilityStatus") == "required-legacy-descriptor":
            scope = "native-required"
        if _ir_native(ir_item) and scope in CLR_SCOPES and _text(reviewed, "capabilityStatus") != "reviewed-nonlayout-redirect":
            findings.add("SCOPE-NATIVE-REQUIRED", f"IR-native member cannot be classified as CLR-only: {identifier}")
            scope = "native-required"
        if scope in NATIVE_SCOPES:
            native_findings, delivered = _native_delivery(
                "member", identifier, item, artifact_root=artifact_root, digest_cache=artifact_cache,
                manifest=manifest, ir_sha256=ir_sha,
            )
            for finding in native_findings:
                findings.add(finding.code, finding.message)
            reviewed_delivery[identifier] = delivered
            if status not in DELIVERY_COMPLETE_STATUSES:
                native_member_gaps += 1
            if not delivered:
                native_member_proof_gaps += 1
            codes = {finding.code for finding in native_findings}
            native_artifact_gaps += "DELIVERY-ARTIFACT" in codes or "DELIVERY-ARTIFACT-HASH" in codes
            native_evidence_gaps += "DELIVERY-EVIDENCE" in codes
            native_rust_mapping_gaps += "DELIVERY-RUST-MAPPING" in codes
            native_verification_gaps += "DELIVERY-UNRESOLVED" in codes
        elif scope in CLR_SCOPES:
            evidence_record = item if _evidence_valid(item, artifact_root) else reviewed
            if not _evidence_valid(evidence_record, artifact_root):
                findings.add("DELIVERY-EVIDENCE", f"CLR member {identifier} has empty or unresolved evidence")
        source_path = _text(item, "sourcePath")
        if _legacy_source_required(item) and _text(item, "classification") not in {"native-source", "native-generated"}:
            findings.add("SCOPE-LEGACY-NATIVE", f"legacy source-root member is not native-required: {identifier}")
        emitted = _text(item, "emittedPath", "artifactPath", "rustArtifactPath")
        if emitted and not artifact_exists(emitted):
            findings.add("DELIVERY-ARTIFACT", f"Rust artifact is missing for member {identifier}: {emitted}")

    try:
        def receive_manifest(value: Any) -> None:
            manifest.update(_artifact_manifest({"artifactManifest": value}))

        coverage_metadata, _ = _stream_capture(
            coverage_path,
            {"types": coverage_type, "members": coverage_member, "closedGenericLayouts": lambda _: None},
            {"artifactManifest": receive_manifest, "artifact_manifest": receive_manifest, "manifest": receive_manifest},
        )
    except (OSError, ValueError, json.JSONDecodeError) as error:
        findings.add("COVERAGE-READ", str(error))
        return findings, {"irCounts": ir_counts}

    provenance = _provenance(coverage_metadata)
    if coverage_metadata.get("schemaVersion") != 2:
        findings.add("COVERAGE-SCHEMA", "coverage must use schema 2")
    if _text(provenance, "cloneCommit") != _text(ir_metadata, "cloneCommit") or _text(provenance, "cloneCommit") != PINNED_COMMIT:
        findings.add("COVERAGE-PIN", "coverage provenance clone commit is not pinned to the IR")
    if _text(provenance, "irSha256").lower() != ir_sha:
        findings.add("COVERAGE-IR-HASH", "coverage provenance IR hash differs from the exact current IR hash")
    coverage_sources = {_text(item, "path"): _text(item, "sha256").lower() for item in _list(provenance.get("sourceHashes"))}
    ir_source_hashes = {path: _text(item, "sha256").lower() for path, item in ir_sources.items()}
    if any(not path or not SHA256.fullmatch(digest) for path, digest in coverage_sources.items()):
        findings.add("COVERAGE-SOURCE-HASH", "coverage provenance contains an invalid source hash")
    if coverage_sources != ir_source_hashes:
        findings.add("COVERAGE-SOURCE-HASH", f"coverage provenance source hash set differs from IR ({len(coverage_sources)} vs {len(ir_source_hashes)})")

    registry = _text(provenance, "frameworkRegistry")
    if not registry.startswith("finite:"):
        findings.add("FRAMEWORK-REGISTRY", "coverage provenance lacks a finite framework registry")
    registry_names: set[str] = set()
    for group in registry.removeprefix("finite:").split(";"):
        group = group.strip()
        if not group:
            continue
        pieces = group.split(",")
        prefix = pieces[0].rsplit(".", 1)[0] + "." if len(pieces) > 1 else ""
        for index, piece in enumerate(pieces):
            name = (prefix + piece if prefix and index else piece).strip()
            registry_names.add(name if name.startswith("global::") else "global::" + name)
    if not framework_rows.issubset(registry_names) or not registry_names.issubset(allowed_framework):
        findings.add("FRAMEWORK-REGISTRY", "framework coverage is outside the approved finite registry")

    if native_type_gaps:
        findings.add("NATIVE-GAP", f"{native_type_gaps} native type rows are not delivered")
    if native_member_gaps:
        findings.add("NATIVE-GAP", f"{native_member_gaps} native member rows are not delivered")

    for identifier, mapping in mappings.items():
        capability = _text(mapping, "capabilityStatus")
        canonical = _text(mapping, "canonicalId", "canonicalSymbolId")
        if capability == "required-legacy-descriptor" and reviewed_delivery.get(identifier) is not True:
            findings.add("SCOPE-PENDING", f"legacy descriptor remains pending native delivery: {identifier}")
        if capability == "reviewed-nonlayout-redirect" and canonical:
            target = reviewed_coverage.get(canonical)
            if (
                target is None
                or reviewed_delivery.get(canonical) is not True
            ):
                findings.add("SCOPE-CANONICAL-DELIVERY", f"redirect target is not delivered native coverage: {identifier}")

    for identifier in sorted(type_ids - coverage_type_ids):
        findings.add("DELIVERY-GAP", f"no delivery coverage for type {identifier}")
    for identifier in sorted(member_ids - coverage_member_ids):
        findings.add("DELIVERY-GAP", f"no delivery coverage for member {identifier}")
    for identifier in sorted(coverage_type_ids - type_ids):
        if not identifier.startswith("T:framework:"):
            findings.add("COVERAGE-EXTRA", f"coverage has unknown type identity: {identifier}")
    for identifier in sorted(coverage_member_ids - member_ids):
        findings.add("COVERAGE-EXTRA", f"coverage has unknown member identity: {identifier}")

    rejected_source_types = sum(
        status not in DELIVERY_COMPLETE_STATUSES and classification != "compiler-infrastructure"
        for status, classification in source_type_status.values()
    )
    rejected_source_members = sum(
        status not in DELIVERY_COMPLETE_STATUSES and classification != "compiler-infrastructure"
        for status, classification in source_member_status.values()
    )
    expected = coverage_metadata.get("sourceRequired") if isinstance(coverage_metadata.get("sourceRequired"), dict) else {}
    if expected.get("rejectedTypes") != rejected_source_types:
        findings.add("SOURCE-GAP-COUNT", f"source rejected type count is {rejected_source_types}, metadata says {expected.get('rejectedTypes')}")
    if expected.get("rejectedMembers") != rejected_source_members:
        findings.add("SOURCE-GAP-COUNT", f"source rejected member count is {rejected_source_members}, metadata says {expected.get('rejectedMembers')}")
    if expected.get("types") != len(source_type_ids):
        findings.add("SOURCE-GAP-COUNT", f"source type inventory is {len(source_type_ids)}, metadata says {expected.get('types')}")
    if expected.get("members") != len(source_member_ids):
        findings.add("SOURCE-GAP-COUNT", f"source member inventory is {len(source_member_ids)}, metadata says {expected.get('members')}")

    summary = {
        "irCounts": ir_counts,
        "coverageCounts": coverage_counts,
        "sourceRequired": expected,
        "sourceTypeGaps": rejected_source_types,
        "sourceMemberGaps": rejected_source_members,
        "nativeTypeGaps": native_type_gaps,
        "nativeMemberGaps": native_member_gaps,
        "nativeTypeProofGaps": native_type_proof_gaps,
        "nativeMemberProofGaps": native_member_proof_gaps,
        "nativeArtifactGaps": native_artifact_gaps,
        "nativeEvidenceGaps": native_evidence_gaps,
        "nativeRustMappingGaps": native_rust_mapping_gaps,
        "nativeVerificationGaps": native_verification_gaps,
        "frameworkRows": len(framework_rows),
        "coverageClasses": coverage_classes,
        "coverageStatuses": coverage_statuses,
        "irSha256": ir_sha,
        "artifactPathsChecked": len(artifact_presence) + len(artifact_cache),
    }
    return findings, summary


def check_wire(baseline: Path, root: Path) -> list[Finding]:
    findings: list[Finding] = []
    try:
        data = json.loads(baseline.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return [Finding("WIRE-BASELINE", f"cannot read wire ABI baseline: {exc}")]
    artifacts = _list(data.get("artifacts", data.get("files", [])))
    actual: list[dict[str, str]] = []
    for artifact in artifacts:
        relative, expected = _text(artifact, "path"), _text(artifact, "sha256").lower()
        path = root / relative
        if not path.is_file():
            findings.append(Finding("WIRE-MISSING", f"wire ABI artifact is missing: {relative}"))
            continue
        digest = _sha(path)
        actual.append({"path": relative, "sha256": digest})
        if digest != expected:
            findings.append(Finding("WIRE-CHANGED", f"wire ABI artifact changed: {relative}"))
    expected_wire = _text(data, "wireAbiSha256")
    calculated = hashlib.sha256(_canonical_json(actual)).hexdigest()
    if expected_wire and expected_wire != calculated:
        findings.append(Finding("WIRE-HASH", "wire ABI aggregate hash does not match its baseline artifacts"))
    return findings


def run(
    mode: str,
    ir_path: Path,
    coverage_path: Path | None,
    source_root: Path | None,
    wire_baseline: Path | None,
    root: Path,
    scope_map_path: Path | None = None,
    artifact_root: Path | None = None,
    force_streaming: bool = False,
) -> int:
    # The corrected capture is hundreds of megabytes.  Do not hand it to
    # json.loads: stream each top-level array once and retain only indexes.
    if force_streaming or (ir_path.is_file() and ir_path.stat().st_size > 64 * 1024 * 1024):
        scope_map: dict[str, Any] | None = None
        if scope_map_path is not None:
            try:
                scope_map = json.loads(scope_map_path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as exc:
                print(f"SCOPE-MAP: {exc}", file=sys.stderr)
        if coverage_path is not None:
            bounded, summary = _current_capture_validation(
                ir_path,
                coverage_path,
                source_root,
                scope_map,
                artifact_root or coverage_path.parent,
            )
        else:
            bounded, summary = _stream_ir_inventory(ir_path, source_root)
            if mode == "delivery":
                bounded.add("DELIVERY-INPUT", "delivery mode requires --coverage or embedded deliveryCoverage")
        if wire_baseline is not None:
            for finding in check_wire(wire_baseline, root):
                bounded.add(finding.code, finding.message)
        print(
            "inventory: "
            f"sources={summary.get('irCounts', {}).get('sources', 'streamed')} "
            f"types={summary.get('irCounts', {}).get('types', 0)} "
            f"members={summary.get('irCounts', {}).get('members', 0)} "
            f"unsupported={summary.get('irCounts', {}).get('unsupported', 0)}"
        )
        print("current-summary: " + json.dumps(summary, sort_keys=True, separators=(",", ":")))
        histogram = ", ".join(f"{key}={value}" for key, value in sorted(bounded.histogram.items())) or "none"
        print(f"finding-histogram: {histogram}")
        for finding in bounded.first:
            print(f"{finding.code}: {finding.message}", file=sys.stderr)
        print(f"{mode}: {'FAIL' if bounded.total else 'PASS'}")
        return 1 if bounded.total else 0
    try:
        ir = json.loads(ir_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"IR-READ: {exc}", file=sys.stderr)
        return 2
    findings = check_ir(ir, source_root)
    if wire_baseline is not None:
        findings.extend(check_wire(wire_baseline, root))
    unresolved = len(_list(ir.get("unsupported")))
    print(f"inventory: sources={len(_list(ir.get('sources')))} types={len(_list(ir.get('types')))} members={len(_list(ir.get('members')))} unresolved={unresolved}")
    if mode == "delivery":
        scope_map: dict[str, Any] | None = None
        if scope_map_path is not None:
            try:
                scope_map = json.loads(scope_map_path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as exc:
                findings.append(Finding("SCOPE-MAP", f"cannot read scope map: {exc}"))
        if coverage_path is None:
            embedded = next((ir.get(key) for key in ("deliveryCoverage", "coverage", "delivery") if isinstance(ir.get(key), dict)), None)
            if isinstance(embedded, dict):
                findings.extend(check_coverage(ir, embedded, ir_sha256=_sha(ir_path), artifact_root=artifact_root, scope_map=scope_map))
            else:
                findings.append(Finding("DELIVERY-INPUT", "delivery mode requires --coverage or embedded deliveryCoverage"))
        else:
            try:
                coverage = json.loads(coverage_path.read_text(encoding="utf-8"))
                findings.extend(check_coverage(
                    ir,
                    coverage,
                    ir_sha256=_sha(ir_path),
                    artifact_root=artifact_root or coverage_path.parent,
                    scope_map=scope_map,
                ))
            except (OSError, json.JSONDecodeError) as exc:
                findings.append(Finding("COVERAGE-READ", str(exc)))
    for finding in findings:
        print(f"{finding.code}: {finding.message}", file=sys.stderr)
    print(f"{mode}: {'FAIL' if findings else 'PASS'}")
    return 1 if findings else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate schema-2 FFXIV inventory or delivery coverage")
    parser.add_argument("mode", nargs="?", choices=("inventory", "delivery"), default="inventory")
    parser.add_argument("--ir", required=True, type=Path)
    parser.add_argument("--coverage", type=Path)
    parser.add_argument("--source-root", "--clone", dest="source_root", type=Path)
    parser.add_argument("--wire-baseline", type=Path)
    parser.add_argument("--scope-map", type=Path)
    parser.add_argument("--artifact-root", type=Path)
    parser.add_argument("--force-streaming", action="store_true", help="use the bounded streaming validator for fixture-sized inputs")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args(argv)
    baseline = args.wire_baseline
    if baseline is None:
        candidate = args.root / "scripts/ffxiv-api-coverage/wire-abi-baseline.json"
        baseline = candidate if candidate.is_file() else None
    scope_map = args.scope_map
    if scope_map is None:
        candidate = args.root / "tools/ffxiv-api-validation/scope-map.json"
        scope_map = candidate if candidate.is_file() else None
    return run(args.mode, args.ir, args.coverage, args.source_root, baseline, args.root, scope_map, args.artifact_root, args.force_streaming)


if __name__ == "__main__":
    raise SystemExit(main())
