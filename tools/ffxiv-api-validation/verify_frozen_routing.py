#!/usr/bin/env python3
"""Independent, bounded proof for the frozen generated Rust surface.

This is deliberately a token proof rather than a Rust AST implementation.  It
lexes the finite generated grammar (including nested comments and Rust literal
forms), preserves every token except the body of a wrapper identified by the
first ten hexadecimal characters of ``SHA256(logical member ID)``, and compares
the resulting token streams for every promoted path.  The compiler is the
authority for parsing and type checking; this tool reports that limitation
instead of pretending that a stdlib lexer proves Rust semantics.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, Sequence


PINNED_COMMIT = "cbc865fb8a24b434db4437daa565e024e4285f7b"
PINNED_IR_SHA256 = "f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f"
PROMOTED_COUNT = 5848
CALLABLE_COUNT = 2831
METADATA_DIR = "andromeda-ffxiv-api/src/native/binding_metadata"


@dataclass(frozen=True)
class Finding:
    code: str
    message: str
    fatal: bool = True


@dataclass(frozen=True)
class Token:
    kind: str
    value: str
    start: int
    end: int


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def compact_json(value: object) -> bytes:
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def _is_ident_start(char: str) -> bool:
    return bool(char) and (char == "_" or char.isalpha())


def _is_ident_continue(char: str) -> bool:
    return bool(char) and (char == "_" or char.isalnum())


def _quoted_end(text: str, start: int, quote: str) -> int:
    index = start + 1
    while index < len(text):
        if text[index] == "\\":
            index += 2
        elif text[index] == quote:
            return index + 1
        else:
            index += 1
    return len(text)


def _raw_string_end(text: str, start: int, prefix_len: int) -> int | None:
    hashes = 0
    cursor = start + prefix_len
    while cursor < len(text) and text[cursor] == "#":
        hashes += 1
        cursor += 1
    if cursor >= len(text) or text[cursor] != '"':
        return None
    closing = '"' + ('#' * hashes)
    end = text.find(closing, cursor + 1)
    return len(text) if end < 0 else end + len(closing)


def lex_rust(text: str) -> list[Token]:
    """Lex enough Rust to preserve token identity without external crates.

    Comments and whitespace are intentionally not tokens.  Literals are one
    token, so braces in raw strings, byte strings, chars, and escaped strings
    cannot affect wrapper matching.  Block comments may nest, as Rust allows.
    """
    tokens: list[Token] = []
    i = 0
    n = len(text)
    operators = sorted(
        ("<<<", ">>>", "..=", "=>", "==", "!=", "<=", ">=", "&&", "||", "::", "->", "<-", "=>",
         "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<", ">>", "..", "##", "#", "?"),
        key=len,
        reverse=True,
    )
    while i < n:
        c = text[i]
        if c.isspace():
            i += 1
            continue
        if text.startswith("//", i):
            end = text.find("\n", i + 2)
            i = n if end < 0 else end + 1
            continue
        if text.startswith("/*", i):
            depth = 1
            i += 2
            while i < n and depth:
                if text.startswith("/*", i):
                    depth += 1
                    i += 2
                elif text.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
            continue

        start = i
        # Raw identifiers are a single identifier token.
        if text.startswith("r#", i) and i + 2 < n and _is_ident_start(text[i + 2]):
            i += 2
            while i < n and _is_ident_continue(text[i]):
                i += 1
            tokens.append(Token("ident", text[start:i], start, i))
            continue
        # Raw strings and byte raw strings.  The b/r prefixes are included.
        raw_prefix = 2 if text.startswith("br", i) and i + 2 < n and text[i + 2] == '#' else 1 if text.startswith("r", i) and i + 1 < n and text[i + 1] == '#' else None
        if raw_prefix is not None:
            end = _raw_string_end(text, i, raw_prefix)
            if end is not None:
                i = end
                tokens.append(Token("literal", text[start:i], start, i))
                continue
        if text.startswith("b'", i):
            i = _quoted_end(text, i + 1, "'")
            tokens.append(Token("literal", text[start:i], start, i))
            continue
        if text.startswith("b\"", i):
            i = _quoted_end(text, i + 1, '"')
            tokens.append(Token("literal", text[start:i], start, i))
            continue
        if c in "'\"":
            # A quote followed by an identifier and no closing quote is a
            # lifetime; quoted forms are chars/strings.
            if c == "'" and i + 1 < n and (_is_ident_start(text[i + 1]) or text[i + 1] == "_"):
                possible = i + 2
                while possible < n and _is_ident_continue(text[possible]):
                    possible += 1
                if possible >= n or text[possible] != "'":
                    i = possible
                    tokens.append(Token("lifetime", text[start:i], start, i))
                    continue
            i = _quoted_end(text, i, c)
            tokens.append(Token("literal", text[start:i], start, i))
            continue
        if _is_ident_start(c):
            i += 1
            while i < n and _is_ident_continue(text[i]):
                i += 1
            tokens.append(Token("ident", text[start:i], start, i))
            continue
        if c.isdigit():
            i += 1
            while i < n and (text[i].isalnum() or text[i] in "_._"):
                i += 1
            tokens.append(Token("number", text[start:i], start, i))
            continue
        matched = next((op for op in operators if text.startswith(op, i)), None)
        if matched is not None:
            i += len(matched)
        else:
            i += 1
            matched = c
        tokens.append(Token("punct", matched, start, i))
    return tokens


def _matching_brace(tokens: Sequence[Token], opening: int) -> int | None:
    depth = 0
    for index in range(opening, len(tokens)):
        if tokens[index].value == "{":
            depth += 1
        elif tokens[index].value == "}":
            depth -= 1
            if depth == 0:
                return index
    return None


def wrapper_suffixes(ids: Iterable[str]) -> dict[str, str]:
    result: dict[str, str] = {}
    for identifier in ids:
        suffix = hashlib.sha256(identifier.encode("utf-8")).hexdigest()[:10]
        if suffix in result and result[suffix] != identifier:
            raise ValueError(f"wrapper hash collision {suffix}: {result[suffix]} / {identifier}")
        result[suffix] = identifier
    return result


def _wrapper_ranges(tokens: Sequence[Token], suffixes: dict[str, str]) -> tuple[list[tuple[int, int, str]], list[Finding]]:
    ranges: list[tuple[int, int, str]] = []
    findings: list[Finding] = []
    seen: dict[str, int] = {}
    for index, token in enumerate(tokens):
        if token.value != "fn" or index + 1 >= len(tokens):
            continue
        name = tokens[index + 1].value
        match = re.search(r"_([0-9a-f]{10})$", name)
        if match is None or match.group(1) not in suffixes:
            continue
        suffix = match.group(1)
        seen[suffix] = seen.get(suffix, 0) + 1
        opening = next((j for j in range(index + 2, len(tokens)) if tokens[j].value in {"{", ";", "=>"}), None)
        if opening is None or tokens[opening].value != "{":
            findings.append(Finding("WRAPPER-BODY", f"{name} has no block body"))
            continue
        closing = _matching_brace(tokens, opening)
        if closing is None:
            findings.append(Finding("RUST-LEX", f"unmatched wrapper body for {name}"))
            continue
        ranges.append((opening, closing, suffix))
    for suffix, count in seen.items():
        if count != 1:
            findings.append(Finding("WRAPPER-COLLISION", f"wrapper suffix {suffix} occurs {count} times"))
    return ranges, findings


def canonical_tokens(text: str, suffixes: dict[str, str]) -> tuple[tuple[tuple[str, str], ...], int, list[Finding]]:
    tokens = lex_rust(text)
    ranges, findings = _wrapper_ranges(tokens, suffixes)
    by_opening = {opening: (closing, suffix) for opening, closing, suffix in ranges}
    canonical: list[tuple[str, str]] = []
    replaced = 0
    index = 0
    while index < len(tokens):
        item = by_opening.get(index)
        if item is None:
            canonical.append((tokens[index].kind, tokens[index].value))
            index += 1
            continue
        closing, suffix = item
        canonical.append(("punct", "{"))
        canonical.append(("body", f"ROUTING_BODY_{suffix}"))
        canonical.append(("punct", "}"))
        replaced += 1
        index = closing + 1
    return tuple(canonical), replaced, findings


def _manifest_paths(manifest: dict) -> dict[str, str]:
    files = manifest.get("promoted", {}).get("files", [])
    return {str(row.get("path")): str(row.get("sha256", "")).lower() for row in files if isinstance(row, dict)}


def _generated_rel(path: str) -> str | None:
    marker = "/src/native/generated/"
    return path.split(marker, 1)[1] if marker in path else None


def _baseline_file(root: Path, relative: str) -> Path:
    # The old candidate emitted layout assertions beside rust/src; every other
    # promoted artifact was under rust/src/native.
    if relative == "layout_assertions.rs" or relative.startswith("layout_assertions_items__"):
        return root / "rust" / "src" / relative
    return root / "rust" / "src" / "native" / relative


def _current_file(root: Path, relative: str) -> Path:
    return root / relative


def _current_generated_paths(root: Path) -> set[str]:
    return {path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file()}


def _coverage_hash_candidates(ids: Sequence[str]) -> dict[str, str]:
    ordered = sorted(ids)
    encodings = {
        "python-compact": compact_json(ordered),
        "compact-with-newline": compact_json(ordered) + b"\n",
        "newline-joined": ("\n".join(ordered)).encode("utf-8"),
    }
    return {name: sha256_bytes(value) for name, value in encodings.items()}


def _rust_carrier(value: str) -> tuple:
    value = value.strip()
    if value == "ValueCarrier::Void":
        return ("void", None)
    if value == "ValueCarrier::Pointer":
        return ("pointer", 8)
    match = re.fullmatch(r"ValueCarrier::(Integer|Float)\((\d+)\)", value)
    if match:
        return ("integer" if match.group(1) == "Integer" else "float", int(match.group(2)))
    match = re.fullmatch(r"ValueCarrier::Aggregate \{ size: (\d+), align: (\d+) \}", value)
    if match:
        return ("aggregate", int(match.group(1)), int(match.group(2)))
    return ("unknown", value)


def _rust_carriers(value: str) -> list[tuple]:
    return [_rust_carrier(item) for item in re.findall(
        r"ValueCarrier::(?:Void|Pointer|Integer\(\d+\)|Float\(\d+\)|Aggregate \{[^}]+\})", value
    )]


def _rust_signature(body: str) -> str | None:
    match = re.search(r"Signature::new\(\s*&\[([^]]*)\],\s*&\[([^]]*)\]", body, re.S)
    if not match:
        return None
    bytes_ = [int(item, 16) for item in re.findall(r"0x([0-9a-fA-F]+)", match.group(1))]
    mask = [int(item, 16) for item in re.findall(r"0x([0-9a-fA-F]+)", match.group(2))]
    if len(bytes_) != len(mask):
        return None
    return " ".join("%02X" % byte if mask[index] == 0xFF else "??" for index, byte in enumerate(bytes_))


def _rust_layouts(metadata_root: Path) -> dict[str, dict]:
    layouts: dict[str, dict] = {}
    for path in sorted(metadata_root.glob("layouts_*.rs")):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(
            r"pub static (Layout_\w+): LayoutContract = LayoutContract::new\((\d+)u64, (\d+)u32, (\d+)u32, (\d+)u32\)(.*?);",
            text,
            re.S,
        ):
            name, schema, size, alignment, stride, tail = match.groups()
            fields: list[dict] = []
            field_list = re.search(r"\.with_fields\(&\[(.*?)\]\)", tail, re.S)
            if field_list:
                for field in re.finditer(
                    r"FieldContract::new\((\d+)u32, (\d+)u32, (\d+)u32, (\d+)u32, FieldKind::(\w+)\)",
                    field_list.group(1),
                ):
                    offset, width, field_alignment, field_stride, kind = field.groups()
                    fields.append({"offset": int(offset), "width": int(width), "alignment": int(field_alignment), "stride": int(field_stride), "kind": kind.lower()})
            layouts[name] = {"schemaId": int(schema), "pointeeSize": int(size), "pointeeAlignment": int(alignment), "stride": int(stride), "fields": fields, "source": str(path)}
    return layouts


def _rust_metadata(root: Path) -> dict[str, dict]:
    metadata_root = root / METADATA_DIR
    layouts = _rust_layouts(metadata_root)
    specs: dict[str, dict] = {}
    for path in sorted(metadata_root.glob("specs_*.rs")):
        text = path.read_text(encoding="utf-8")
        ids = {match.group(1): match.group(2) for match in re.finditer(
            r"pub const ID_(\w+): BindingId = BindingId::new\(\s*\"[^\"]*\",\s*\"[^\"]*\",\s*\"[^\"]*\",\s*\"([^\"]*)\"\s*\);", text, re.S
        )}
        for match in re.finditer(r"pub const ABI_(\w+): AbiContract = AbiContract::new\((.*?)(?=\.with_compiled_contract_hash)", text, re.S):
            marker, body = match.groups()
            signature = re.search(
                r"&\[(.*?)\]\s*,\s*\n\s*(ValueCarrier::(?:Void|Pointer|Integer\(\d+\)|Float\(\d+\)|Aggregate \{[^}]+\}))\s*(?:\n|$)", body, re.S
            )
            argument_list = signature
            result = signature
            callbacks = []
            for callback in re.finditer(
                r"CallbackContract::new\(\s*(\d+)\s*,\s*&\[(.*?)\]\s*,\s*(ValueCarrier::(?:Void|Pointer|Integer\(\d+\)|Float\(\d+\)|Aggregate \{[^}]+\}))",
                body,
                re.S,
            ):
                callbacks.append({"position": int(callback.group(1)), "arguments": _rust_carriers(callback.group(2)), "result": _rust_carrier(callback.group(3))})
            hash_match = re.search(r"with_compiled_contract_hash\(\[(.*?)\]\)", text[match.start():], re.S)
            contract_hash = "".join(re.findall(r"0x([0-9a-fA-F]+)", hash_match.group(1))) if hash_match else ""
            specs[marker] = {
                "logicalId": ids.get(marker, ""),
                "receiver": "first-argument" if "ReceiverPlacement::FirstArgument" in body else "none",
                "hiddenReturn": "sret-second" if "HiddenReturn::SretSecond" in body else "none",
                "arguments": _rust_carriers(argument_list.group(1) if argument_list else ""),
                "result": _rust_carrier(result.group(2)) if result else ("unknown", "missing"),
                "callbacks": callbacks,
                "compiledContractHash": contract_hash.lower(),
            }
        for match in re.finditer(
            r"pub const SPEC_(\w+): BindingSpec = BindingSpec::new\(\s*ID_\w+,\s*BindingKind::(\w+),\s*ABI_\w+,\s*super::layouts_\w+::(Layout_\w+)\s*\);",
            text,
            re.S,
        ):
            marker, kind, layout = match.groups()
            specs.setdefault(marker, {}).update({"bindingKind": {"Direct": "member", "Virtual": "virtual", "Static": "static-address"}.get(kind, kind), "layoutName": layout, "layout": layouts.get(layout)})

    routes: dict[str, dict] = {}
    for path in sorted(metadata_root.glob("entries_*.rs")):
        text = path.read_text(encoding="utf-8")
        matches = list(re.finditer(r"pub static ENTRY_(\w+): BindingEntry = BindingEntry::new\(", text))
        for index, match in enumerate(matches):
            marker = match.group(1)
            body = text[match.start(): matches[index + 1].start() if index + 1 < len(matches) else len(text)]
            route: dict[str, object] = {}
            if "BindingRoute::Virtual" in body:
                slot = re.search(r"slot:\s*(\d+)u32", body)
                route = {"kind": "virtual", "vtableSlot": int(slot.group(1)) if slot else None, "autoRelativeFollow": False}
            elif "BindingRoute::Static" in body:
                indirection = re.search(r"indirection:\s*StaticIndirection::(Address|Pointer)", body)
                follow = re.search(r"RelativeFollow::Explicit \{ offsets: &\[([^]]*)\]", body)
                route = {"kind": "static-address", "bindingAddress": _rust_signature(body), "staticIndirection": indirection.group(1) == "Pointer" if indirection else None, "relativeFollow": ",".join(re.findall(r"(\d+)u16", follow.group(1))) if follow else None, "autoRelativeFollow": "RelativeFollow::Auto" in body}
            else:
                follow = re.search(r"RelativeFollow::Explicit \{ offsets: &\[([^]]*)\]", body)
                route = {"kind": "member", "bindingAddress": _rust_signature(body), "relativeFollow": ",".join(re.findall(r"(\d+)u16", follow.group(1))) if follow else None, "autoRelativeFollow": "RelativeFollow::Auto" in body}
            routes[marker] = route
    for marker, spec in specs.items():
        spec["route"] = routes.get(marker, {})
    return specs


def _semantic_equal(left: object, right: object) -> bool:
    return left == right


def _compare_metadata(root: Path, typed_entries: Sequence[dict], *, mapping_path: Path | None = None, write_mapping: bool = False, load_source_mapping: bool = True) -> tuple[list[Finding], dict[str, object]]:
    findings: list[Finding] = []
    compiled = _rust_metadata(root)
    by_id = {entry.get("logicalId"): entry for entry in typed_entries}
    ir_path = root / "target/ffxiv-api-verification/accepted-candidate/ir.v2.json"
    type_by_id: dict[str, dict] = {}
    owner_by_member: dict[str, str] = {}
    if load_source_mapping and ir_path.is_file():
        # The accepted IR is large; load it once and retain only the two maps
        # needed for source attribution and schema mapping.
        document = json.loads(ir_path.read_text(encoding="utf-8"))
        type_by_id = {item.get("id"): item for item in document.get("types", [])}
        owner_by_member = {item.get("id"): item.get("containingTypeId", "") for item in document.get("members", [])}
    mismatches: list[dict] = []
    type_layouts: dict[str, dict] = {}
    compiled_entries: dict[str, dict] = {}
    for logical_id, typed in by_id.items():
        marker = str(typed.get("marker", "")).removeprefix("Binding_")
        native = compiled.get(marker)
        if native is None:
            findings.append(Finding("COMPILED-MISSING", str(logical_id)))
            continue
        compiled_entries[str(logical_id)] = native
        checks = {
            "abi": ({"receiver": typed.get("receiver"), "hiddenReturn": typed.get("hiddenReturn"), "arguments": [tuple((item.get("kind"), item.get("width"))) for item in typed.get("arguments", [])], "result": (typed.get("result", {}).get("kind"), typed.get("result", {}).get("width")), "callbacks": typed.get("callbacks", []), "compiledContractHash": typed.get("compiledContractHash")}, {"receiver": native.get("receiver"), "hiddenReturn": native.get("hiddenReturn"), "arguments": native.get("arguments", []), "result": native.get("result"), "callbacks": native.get("callbacks", []), "compiledContractHash": native.get("compiledContractHash")}),
            "layout": (typed.get("layout", {}), native.get("layout", {})),
            "route": (typed.get("route", {}), native.get("route", {})),
        }
        # Names are source attribution only: Rust's immutable contract has no
        # names, so compare the ordered value tuples, never a copied hash.
        left_layout = checks["layout"][0]
        right_layout = checks["layout"][1]
        left_fields = [(field.get("offset"), field.get("width"), field.get("alignment"), field.get("stride"), field.get("kind")) for field in left_layout.get("fields", [])]
        right_fields = [(field.get("offset"), field.get("width"), field.get("alignment"), field.get("stride"), field.get("kind")) for field in right_layout.get("fields", [])]
        layout_values = (left_layout.get("schemaId"), left_layout.get("pointeeSize"), left_layout.get("pointeeAlignment"), left_layout.get("stride"), left_fields)
        compiled_values = (right_layout.get("schemaId"), right_layout.get("pointeeSize"), right_layout.get("pointeeAlignment"), right_layout.get("stride"), right_fields)
        route_left = typed.get("route", {})
        route_right = native.get("route", {})
        route_values = (typed.get("bindingKind"), route_left.get("bindingAddress"), route_left.get("vtableSlot"), route_left.get("staticIndirection"), route_left.get("relativeFollow"), route_left.get("autoRelativeFollow"))
        compiled_route_values = (native.get("bindingKind"), route_right.get("bindingAddress"), route_right.get("vtableSlot"), route_right.get("staticIndirection"), route_right.get("relativeFollow"), route_right.get("autoRelativeFollow"))
        abi_left = checks["abi"][0]
        abi_right = checks["abi"][1]
        left_callbacks = [(item.get("position"), [(arg.get("kind"), arg.get("width")) for arg in item.get("arguments", [])], (item.get("result", {}).get("kind"), item.get("result", {}).get("width"))) for item in typed.get("callbacks", [])]
        right_callbacks = [(item.get("position"), [(arg[0], arg[1]) for arg in item.get("arguments", [])], (item.get("result", (None, None))[0], item.get("result", (None, None))[1])) for item in native.get("callbacks", [])]
        abi_ok = abi_left["receiver"] == abi_right["receiver"] and abi_left["hiddenReturn"] == abi_right["hiddenReturn"] and abi_left["arguments"] == abi_right["arguments"] and abi_left["result"] == abi_right["result"] and left_callbacks == right_callbacks and abi_left["compiledContractHash"] == abi_right["compiledContractHash"]
        route_ok = route_values == compiled_route_values
        layout_ok = layout_values == compiled_values
        if not abi_ok or not route_ok or not layout_ok:
            mismatches.append({"logicalId": logical_id, "marker": typed.get("marker"), "abi": abi_ok, "route": route_ok, "layout": layout_ok, "layoutValues": layout_values, "compiledLayout": compiled_values})
            findings.append(Finding("SEMANTIC-MISMATCH", f"{logical_id}: abi={abi_ok} route={route_ok} layout={layout_ok}"))
        owner = owner_by_member.get(logical_id, "")
        if owner and native.get("layout"):
            type_layouts.setdefault(owner, {
                "schemaId": native["layout"].get("schemaId"),
                "pointeeSize": native["layout"].get("pointeeSize"),
                "pointeeAlignment": native["layout"].get("pointeeAlignment"),
                "stride": native["layout"].get("stride"),
                "fields": native["layout"].get("fields", []),
                "layoutName": native.get("layoutName", ""),
                "source": "compiled Rust LayoutContract referenced by frozen BindingSpec",
            })
    if write_mapping and mapping_path is not None:
        mapping_path.parent.mkdir(parents=True, exist_ok=True)
        previous_mapping: dict[str, object] = {}
        if mapping_path.is_file():
            try:
                previous_mapping = json.loads(mapping_path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError):
                previous_mapping = {}
        def semantic_digest(entries: dict[str, dict]) -> str:
            values = []
            for logical_id in sorted(entries):
                entry = entries[logical_id]
                arguments = entry.get("arguments", [])
                if arguments and isinstance(arguments[0], dict):
                    arguments = [(item.get("kind"), item.get("width"), item.get("alignment")) for item in arguments]
                else:
                    arguments = [(item[0], item[1], None) for item in arguments]
                result = entry.get("result")
                if isinstance(result, dict):
                    result = (result.get("kind"), result.get("width"), result.get("alignment"))
                elif isinstance(result, tuple):
                    result = (result[0], result[1], None)
                callbacks = []
                for callback in entry.get("callbacks", []):
                    callback_arguments = callback.get("arguments", []) if isinstance(callback, dict) else []
                    if callback_arguments and isinstance(callback_arguments[0], dict):
                        callback_arguments = [(item.get("kind"), item.get("width"), item.get("alignment")) for item in callback_arguments]
                    else:
                        callback_arguments = [(item[0], item[1], None) for item in callback_arguments]
                    callback_result = callback.get("result") if isinstance(callback, dict) else None
                    if isinstance(callback_result, dict):
                        callback_result = (callback_result.get("kind"), callback_result.get("width"), callback_result.get("alignment"))
                    elif isinstance(callback_result, tuple):
                        callback_result = (callback_result[0], callback_result[1], None)
                    callbacks.append((callback.get("position"), callback_arguments, callback_result))
                route = entry.get("route", {})
                layout = entry.get("layout", {})
                fields = [(item.get("offset"), item.get("width"), item.get("alignment"), item.get("stride"), item.get("kind")) for item in layout.get("fields", [])]
                values.append({
                    "logicalId": logical_id,
                    "bindingKind": entry.get("bindingKind") or route.get("kind"),
                    "receiver": entry.get("receiver"),
                    "hiddenReturn": entry.get("hiddenReturn"),
                    "arguments": arguments,
                    "result": result,
                    "callbacks": callbacks,
                    "route": {name: route.get(name) for name in ("bindingAddress", "vtableSlot", "staticIndirection", "relativeFollow", "autoRelativeFollow")},
                    "layout": {"schemaId": layout.get("schemaId"), "pointeeSize": layout.get("pointeeSize"), "pointeeAlignment": layout.get("pointeeAlignment"), "stride": layout.get("stride"), "fields": fields},
                })
            return sha256_bytes(compact_json(values))
        emitted_entries = {str(entry.get("logicalId")): entry for entry in typed_entries}
        mapping = {
            "schemaVersion": 1,
            "sourceOfTruth": "andromeda-ffxiv-api/src/native/binding_metadata",
            "compiledEntryCount": len(compiled),
            "compiledSemanticSha256": semantic_digest(compiled_entries),
            "emittedEntryCount": len(emitted_entries),
            "emittedSemanticSha256": semantic_digest(emitted_entries),
            "compiledEntries": compiled_entries,
            "typeLayouts": type_layouts,
            "mismatchCountBeforeCorrection": previous_mapping.get("mismatchCountBeforeCorrection", len(mismatches)),
            "examples": previous_mapping.get("examples", mismatches[:12]),
        }
        mapping_path.write_text(json.dumps(mapping, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    summary = {"compiledEntryCount": len(compiled), "typedEntryCount": len(typed_entries), "semanticMismatchCount": len(mismatches), "semanticCheckedValues": "ABI/layout/route values (not hashes)", "mismatchExamples": mismatches[:8]}
    return findings, summary


def verify(
    root: Path,
    *,
    manifest_path: Path | None = None,
    routing_path: Path | None = None,
    typed_routing_path: Path | None = None,
    baseline_root: Path | None = None,
    current_root: Path | None = None,
    semantic_mapping_path: Path | None = None,
    write_semantic_mapping: bool = False,
) -> tuple[list[Finding], dict[str, object]]:
    root = root.resolve()
    manifest_path = manifest_path or root / "scripts/ffxiv-api-coverage/promoted-foundation.json"
    routing_path = routing_path or root / "scripts/ffxiv-api-coverage/runtime-routing.json"
    typed_routing_path = typed_routing_path or root / "scripts/ffxiv-api-coverage/frozen-routing.v1.json"
    baseline_root = baseline_root or root / "target/ffxiv-api-verification/accepted-candidate"
    current_root = current_root or root / "andromeda-ffxiv-api/src/native/generated"
    findings: list[Finding] = []
    summary: dict[str, object] = {"status": "failed", "tokenProof": "stdlib-lexer", "semanticProof": "compiler-required"}

    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        routing = json.loads(routing_path.read_text(encoding="utf-8"))
        typed = json.loads(typed_routing_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        findings.append(Finding("INPUT-READ", str(error)))
        return findings, summary

    promoted = manifest.get("promoted", {})
    files = _manifest_paths(manifest)
    raw_files = promoted.get("files", [])
    raw_paths = [row.get("path") for row in raw_files if isinstance(row, dict)]
    if len(raw_paths) != len(set(raw_paths)):
        findings.append(Finding("BASELINE-DUPLICATE", "promoted manifest contains duplicate paths"))
    if promoted.get("fileCount") != PROMOTED_COUNT or len(files) != PROMOTED_COUNT or len(raw_paths) != PROMOTED_COUNT:
        findings.append(Finding("BASELINE-COUNT", f"promoted count is {promoted.get('fileCount')}/{len(files)}, expected {PROMOTED_COUNT}"))
    if manifest.get("source", {}).get("commit") != PINNED_COMMIT:
        findings.append(Finding("SOURCE-PIN", "promoted baseline source commit is not pinned"))
    manifest_ir = manifest.get("source", {}).get("ir", {})
    if manifest_ir.get("sha256") != PINNED_IR_SHA256:
        findings.append(Finding("IR-PIN", "promoted baseline IR hash is not pinned"))
    runtime_base = routing.get("baseline", {})
    expected_manifest = "scripts/ffxiv-api-coverage/promoted-foundation.json"
    if runtime_base.get("manifest") != expected_manifest or runtime_base.get("sourceCommit") != PINNED_COMMIT or runtime_base.get("irSha256") != PINNED_IR_SHA256 or runtime_base.get("promotedFileCount") != PROMOTED_COUNT:
        findings.append(Finding("MANIFEST-CHAIN", "runtime routing baseline does not exactly chain to promoted foundation"))

    relative_paths = {_generated_rel(path) for path in files}
    if None in relative_paths:
        findings.append(Finding("BASELINE-PATH", "promoted manifest contains a path outside generated native"))
    relative_paths.discard(None)
    baseline_ok = current_ok = 0
    for relative in sorted(relative_paths):
        old = _baseline_file(baseline_root, relative)
        if not old.is_file():
            findings.append(Finding("BASELINE-MISSING", relative))
        elif sha256_file(old) != files.get(next(path for path in files if _generated_rel(path) == relative), ""):
            findings.append(Finding("BASELINE-HASH", relative))
        else:
            baseline_ok += 1
        new = _current_file(current_root, relative)
        if not new.is_file():
            findings.append(Finding("CURRENT-MISSING", relative))
        else:
            current_ok += 1
    actual_current = _current_generated_paths(current_root) if current_root.is_dir() else set()
    if actual_current != relative_paths:
        missing = len(relative_paths - actual_current)
        extra = len(actual_current - relative_paths)
        findings.append(Finding("CURRENT-PATH-SET", f"generated path set differs: missing={missing}, extra={extra}"))
    summary["baselineFilesVerified"] = baseline_ok
    summary["currentFilesPresent"] = current_ok
    summary["generatedFileCount"] = len(actual_current)
    summary["extraNativeMetadataFiles"] = len({p.relative_to(root / "andromeda-ffxiv-api/src/native").as_posix() for p in (root / "andromeda-ffxiv-api/src/native").rglob("*") if p.is_file()} - {"generated/" + x for x in actual_current}) if (root / "andromeda-ffxiv-api/src/native").is_dir() else 0

    ids = routing.get("frozenCoverage", {}).get("ids", [])
    typed_ids = [entry.get("logicalId") for entry in typed.get("entries", []) if isinstance(entry, dict)]
    if not isinstance(ids, list) or len(ids) != CALLABLE_COUNT or len(set(ids)) != CALLABLE_COUNT:
        findings.append(Finding("CALLABLE-SET", "runtime callable IDs are not an exact unique 2,831-element set"))
        ids = [str(item) for item in ids if isinstance(item, str)]
    if set(ids) != set(typed_ids):
        findings.append(Finding("CALLABLE-SET-CHAIN", "runtime and typed routing ID sets differ"))
    try:
        suffixes = wrapper_suffixes(ids)
    except ValueError as error:
        findings.append(Finding("WRAPPER-COLLISION", str(error)))
        suffixes = {}
    candidates = _coverage_hash_candidates(ids)
    expected_coverage_hash = routing.get("frozenCoverage", {}).get("coverageIdSetSha256")
    summary["coverageIdCount"] = len(set(ids))
    summary["coverageIdHashExpected"] = expected_coverage_hash
    summary["coverageIdHashCandidates"] = candidates
    summary["coverageIdHashReproduced"] = expected_coverage_hash in candidates.values()
    if not summary["coverageIdHashReproduced"]:
        findings.append(Finding("CALLABLE-HASH-ALGORITHM", "ID set matches typed routing, but opaque recorded hash algorithm was not reproduced", fatal=False))

    artifacts = routing.get("artifacts", {}).get("files", [])
    artifact_by_path = {item.get("path"): item for item in artifacts if isinstance(item, dict)}
    if set(artifact_by_path) != set(files):
        findings.append(Finding("ARTIFACT-SET", "routing artifact manifest does not match promoted path set"))
    for path, old_hash in files.items():
        artifact = artifact_by_path.get(path)
        if artifact is None:
            continue
        if artifact.get("baselineSha256") != old_hash:
            findings.append(Finding("ARTIFACT-BASELINE-HASH", path))
        relative = _generated_rel(path)
        if relative is not None and (current_root / relative).is_file():
            actual = sha256_file(current_root / relative)
            if artifact.get("routedSha256") != actual:
                findings.append(Finding("ARTIFACT-CURRENT-HASH", path))
            if bool(artifact.get("changed")) != (actual != old_hash):
                findings.append(Finding("ARTIFACT-CHANGED-FLAG", path))
    actual_changed_files = sum(1 for item in artifact_by_path.values() if item.get("changed") is True)
    if routing.get("artifacts", {}).get("changedFileCount") != actual_changed_files:
        findings.append(Finding("ARTIFACT-CHANGED-COUNT", "changedFileCount does not match artifact entries"))
    route_counts = routing.get("routes", {})
    if sum(route_counts.get(name, 0) for name in ("direct", "virtual", "static") if isinstance(route_counts.get(name), int)) != CALLABLE_COUNT:
        findings.append(Finding("ROUTE-COUNT", "direct/virtual/static route counts do not sum to 2,831"))

    semantic_findings, semantic_summary = _compare_metadata(
        root,
        [entry for entry in typed.get("entries", []) if isinstance(entry, dict)],
        mapping_path=semantic_mapping_path,
        write_mapping=write_semantic_mapping,
    )
    findings.extend(semantic_findings)
    summary["semanticCorrespondence"] = semantic_summary

    old_replaced = new_replaced = 0
    token_mismatches = 0
    mismatch_paths: list[str] = []
    for path in sorted(files):
        relative = _generated_rel(path)
        if relative is None:
            continue
        old = _baseline_file(baseline_root, relative)
        new = _current_file(current_root, relative)
        if not old.is_file() or not new.is_file():
            continue
        old_tokens, old_count, old_findings = canonical_tokens(old.read_text(encoding="utf-8"), suffixes)
        new_tokens, new_count, new_findings = canonical_tokens(new.read_text(encoding="utf-8"), suffixes)
        old_replaced += old_count
        new_replaced += new_count
        findings.extend(old_findings + new_findings)
        if old_tokens != new_tokens:
            token_mismatches += 1
            if len(mismatch_paths) < 12:
                mismatch_paths.append(path)
    summary.update({"oldEligibleBodiesReplaced": old_replaced, "newEligibleBodiesReplaced": new_replaced, "tokenMismatchingFiles": token_mismatches, "mismatchPaths": mismatch_paths})
    if old_replaced != CALLABLE_COUNT or new_replaced != CALLABLE_COUNT:
        findings.append(Finding("WRAPPER-COUNT", f"replaced bodies old={old_replaced}, new={new_replaced}, expected={CALLABLE_COUNT}"))
    if token_mismatches:
        findings.append(Finding("DECLARATION-TOKEN-MISMATCH", f"{token_mismatches} files differ outside routing bodies"))
    summary["status"] = "passed" if not any(item.fatal for item in findings) else "failed"
    return findings, summary


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--report", type=Path, help="write the bounded JSON result to this path")
    parser.add_argument("--semantic-mapping", type=Path, help="persist the compiled semantic mapping artifact")
    parser.add_argument("--write-semantic-mapping", action="store_true", help="write the mapping before returning findings")
    args = parser.parse_args(argv)
    findings, summary = verify(args.root, semantic_mapping_path=args.semantic_mapping, write_semantic_mapping=args.write_semantic_mapping)
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps({"summary": summary, "findings": [item.__dict__ for item in findings]}, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"summary": summary, "findingCount": len(findings), "findings": [item.__dict__ for item in findings[:20]]}, separators=(",", ":")))
    return 0 if not any(item.fatal for item in findings) else 1


if __name__ == "__main__":
    raise SystemExit(main())
