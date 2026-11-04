#!/usr/bin/env python3
"""Emit the restricted, metadata-only FFXIV sheet schema catalog.

The input is the pinned SaintCoinach-generated Rust source, not an installed
game.  This deliberately implements a small tokenizer and IR instead of
searching source text with regular expressions.  The accepted Rust grammar is
the generator's populate grammar: literal ``row.field`` conversions, nested
``Type::populate`` calls, and ``read_array`` calls with literal count/stride.
Anything outside that grammar aborts the complete catalog.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SOURCE = Path("/tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets")
DEFAULT_OUTPUT = ROOT / "andromeda-adapter-ffxiv" / "src" / "sheet_schema"
EXPECTED_MANIFEST = "f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f"
EXPECTED_FILE_COUNT = 816
MAX_ORDINAL = (1 << 32) - 1
MAX_LEAVES = 1_000_000
SHARD_RECORDS = 1000
MAX_PHYSICAL_LINES = 2000


class ExtractionError(RuntimeError):
  pass


def sha256(data: bytes) -> str:
  return hashlib.sha256(data).hexdigest()


def source_files(source: Path) -> list[Path]:
  all_files = sorted(p for p in source.rglob("*") if p.is_file() and "target" not in p.parts)
  allowed = {"Cargo.toml", "Cargo.lock", "README.md"}
  for path in all_files:
    relative = path.relative_to(source)
    if relative.parts[0] == "src":
      if path.suffix != ".rs":
        raise ExtractionError(f"unexpected non-Rust source file: {relative}")
    elif relative.as_posix() not in allowed:
      raise ExtractionError(f"unexpected input file: {relative}")
  files = [p for p in all_files if p.relative_to(source).parts[0] == "src"]
  files.extend(source / name for name in ("Cargo.lock", "Cargo.toml", "README.md"))
  return sorted(files, key=lambda p: p.relative_to(source).as_posix())


def verify_source(source: Path) -> tuple[list[Path], str]:
  if not source.is_dir() or source.is_symlink():
    raise ExtractionError(f"source is not a normal directory: {source}")
  files = source_files(source)
  if len(files) != EXPECTED_FILE_COUNT:
    raise ExtractionError(f"pinned source has {len(files)} files, expected {EXPECTED_FILE_COUNT}")
  manifest = b"".join(
    f"{sha256(path.read_bytes())}  {path.relative_to(source).as_posix()}\n".encode()
    for path in files
  )
  digest = sha256(manifest)
  if digest != EXPECTED_MANIFEST:
    raise ExtractionError(f"canonical input manifest mismatch: {digest} != {EXPECTED_MANIFEST}")
  return files, digest


@dataclass(frozen=True)
class Tok:
  kind: str
  text: str
  position: int


def tokenize(text: str, filename: str) -> list[Tok]:
  tokens: list[Tok] = []
  i = 0
  while i < len(text):
    if text[i].isspace():
      i += 1
      continue
    if text.startswith("//", i):
      end = text.find("\n", i + 2)
      i = len(text) if end < 0 else end + 1
      continue
    if text.startswith("/*", i):
      end = text.find("*/", i + 2)
      if end < 0:
        raise ExtractionError(f"{filename}: unterminated comment")
      i = end + 2
      continue
    if text[i] == '"':
      start = i
      i += 1
      escaped = False
      while i < len(text):
        char = text[i]
        i += 1
        if escaped:
          escaped = False
        elif char == "\\":
          escaped = True
        elif char == '"':
          break
      else:
        raise ExtractionError(f"{filename}: unterminated string")
      tokens.append(Tok("string", text[start:i], start))
      continue
    match = re.match(r"(?:r#[A-Za-z_][A-Za-z0-9_]*|[A-Za-z_][A-Za-z0-9_]*)", text[i:])
    if match:
      value = match.group(0)
      tokens.append(Tok("ident", value[2:] if value.startswith("r#") else value, i))
      i += len(value)
      continue
    match = re.match(r"[0-9](?:[0-9_]*[0-9])?(?:usize|u8|u16|u32|u64|isize|i8|i16|i32|i64)?", text[i:])
    if match:
      value = match.group(0)
      tokens.append(Tok("number", value, i))
      i += len(value)
      continue
    if text.startswith("::", i) or text.startswith("->", i) or text.startswith("=>", i):
      tokens.append(Tok("punct", text[i:i + 2], i))
      i += 2
      continue
    if text[i] in "{}()[],:;?+|<>.=*&#":
      tokens.append(Tok("punct", text[i], i))
      i += 1
      continue
    raise ExtractionError(f"{filename}: unsupported character {text[i]!r} at byte {i}")
  return tokens


def matching(tokens: list[Tok], start: int, opening: str = "{", closing: str = "}") -> int:
  if start >= len(tokens) or tokens[start].text != opening:
    raise ExtractionError("internal parser error: expected opening delimiter")
  depth = 0
  pairs = {"{": "}", "(": ")", "[": "]", "<": ">"}
  stack: list[str] = []
  for i in range(start, len(tokens)):
    value = tokens[i].text
    if value in pairs:
      stack.append(pairs[value])
    elif value in "})]>" and stack:
      if value != stack.pop():
        raise ExtractionError(f"unmatched delimiter near token {i}")
      if not stack:
        return i
  raise ExtractionError("unterminated delimiter")


def split_top(tokens: list[Tok], separator: str = ",") -> list[list[Tok]]:
  result: list[list[Tok]] = []
  start = 0
  stack: list[str] = []
  pairs = {"{": "}", "(": ")", "[": "]", "<": ">"}
  for i, token in enumerate(tokens):
    if token.text in pairs:
      stack.append(pairs[token.text])
    elif token.text in "})]>":
      if not stack or stack.pop() != token.text:
        raise ExtractionError("unmatched delimiter in comma-separated list")
    elif token.text == separator and not stack:
      if tokens[start:i]:
        result.append(tokens[start:i])
      start = i + 1
  if stack:
    raise ExtractionError("unterminated comma-separated list")
  if tokens[start:]:
    result.append(tokens[start:])
  return result


def take(tokens: list[Tok], *values: str) -> bool:
  return len(tokens) == len(values) and all(t.text == value for t, value in zip(tokens, values))


def literal_number(token: Tok, filename: str) -> int:
  if token.kind != "number" or not token.text.endswith("usize"):
    raise ExtractionError(f"{filename}: expected usize literal, got {token.text!r}")
  try:
    value = int(token.text[:-5].replace("_", ""), 10)
  except ValueError as error:
    raise ExtractionError(f"{filename}: invalid integer {token.text!r}") from error
  if value > MAX_ORDINAL:
    raise ExtractionError(f"{filename}: integer overflow in {token.text}")
  return value


@dataclass(frozen=True)
class Scalar:
  ordinal: int
  family: str


@dataclass(frozen=True)
class Call:
  name: str


@dataclass(frozen=True)
class Array:
  count: int
  stride: int
  child: object


@dataclass(frozen=True)
class Initializer:
  fields: tuple[tuple[str, object], ...]


@dataclass(frozen=True)
class Empty:
  """The generator's explicit Option<Infallible> non-column placeholder."""


@dataclass(frozen=True)
class Leaf:
  sheet: str
  path: str
  ordinal: int
  family: str


FAMILIES = {
  "bool": "Bool",
  "i8": "I8",
  "i16": "I16",
  "i32": "I32",
  "i64": "I64",
  "u8": "U8",
  "u16": "U16",
  "u32": "U32",
  "u64": "U64",
  "f32": "F32",
  "string": "String",
}


def parse_expr(tokens: list[Tok], filename: str) -> object:
  if tokens and tokens[-1].text == "?":
    tokens = tokens[:-1]
  # The generator wraps array/nested expressions in Result::Ok inside closures.
  if len(tokens) >= 4 and take(tokens[:4], "Result", "::", "Ok", "("):
    end = matching(tokens, 3, "(", ")")
    if end != len(tokens) - 1:
      raise ExtractionError(f"{filename}: trailing tokens after Result::Ok")
    inner = tokens[4:end]
    if inner and inner[-1].text == ",":
      inner = inner[:-1]
    return parse_expr(inner, filename)
  if len(tokens) >= 9 and tokens[0].text == "row" and tokens[1].text == "." and tokens[2].text == "field":
    if tokens[3].text != "(" or tokens[7].text != ")" or tokens[4].kind != "number":
      raise ExtractionError(f"{filename}: unsupported row.field expression")
    if not take(tokens[5:7], "+", "offset") or tokens[6].text != "offset":
      raise ExtractionError(f"{filename}: row.field must use literal + offset")
    if (len(tokens) != 13 or tokens[8].text != "?" or tokens[9].text != "." or
        tokens[10].kind != "ident" or not tokens[10].text.startswith("into_")):
      raise ExtractionError(f"{filename}: unsupported row.field conversion")
    if tokens[11].text != "(" or tokens[12].text != ")":
      raise ExtractionError(f"{filename}: malformed row.field conversion")
    converter = tokens[10].text[5:]
    if converter not in FAMILIES:
      raise ExtractionError(f"{filename}: unsupported conversion into_{converter}")
    return Scalar(literal_number(tokens[4], filename), FAMILIES[converter])
  if len(tokens) >= 5 and tokens[0].kind == "ident" and take(tokens[1:4], "::", "populate", "("):
    end = matching(tokens, 3, "(", ")")
    if end != len(tokens) - 1:
      raise ExtractionError(f"{filename}: trailing tokens after nested populate")
    args = split_top(tokens[4:end])
    if len(args) == 2 and take(args[0], "row") and take(args[1], "offset"):
      return Call(tokens[0].text)
    raise ExtractionError(f"{filename}: nested populate requires row, offset")
  if tokens and tokens[0].text == "read_array":
    if len(tokens) < 8 or tokens[1].text != "(":
      raise ExtractionError(f"{filename}: malformed read_array")
    end = matching(tokens, 1, "(", ")")
    if end != len(tokens) - 1:
      raise ExtractionError(f"{filename}: trailing tokens after read_array")
    args = split_top(tokens[2:end])
    if len(args) != 4 or not take(args[0], "offset"):
      raise ExtractionError(f"{filename}: read_array requires offset, count, stride, closure")
    count = literal_number(args[1][0], filename) if len(args[1]) == 1 else -1
    stride = literal_number(args[2][0], filename) if len(args[2]) == 1 else -1
    if count < 0 or stride < 0 or len(args[3]) < 5:
      raise ExtractionError(f"{filename}: read_array count/stride must be literal usize values")
    closure = args[3]
    if not (closure[0].text == "|" and closure[1].text == "offset" and closure[2].text == "|" and closure[3].text == "{"):
      raise ExtractionError(f"{filename}: read_array closure must bind offset")
    close = matching(closure, 3, "{", "}")
    if close != len(closure) - 1:
      raise ExtractionError(f"{filename}: trailing tokens in read_array closure")
    child = parse_expr(closure[4:close], filename)
    return Array(count, stride, child)
  if len(tokens) == 1 and tokens[0].text == "None":
    return Empty()
  raise ExtractionError(f"{filename}: unknown initializer expression near {tokens[:8]}")


def parse_initializer(tokens: list[Tok], filename: str) -> Initializer:
  if len(tokens) < 7 or not take(tokens[:4], "Result", "::", "Ok", "("):
    raise ExtractionError(f"{filename}: populate must return Result::Ok(initializer)")
  if tokens[4].text != "Self" or tokens[5].text != "{":
    raise ExtractionError(f"{filename}: helper initializer must be Self {{ ... }}")
  end = matching(tokens, 5)
  if end != len(tokens) - 2 or tokens[end + 1].text != ")":
    raise ExtractionError(f"{filename}: malformed initializer wrapper")
  fields: list[tuple[str, object]] = []
  for item in split_top(tokens[6:end]):
    if len(item) < 3 or item[0].kind != "ident" or item[1].text != ":":
      raise ExtractionError(f"{filename}: unmatched initializer field")
    fields.append((item[0].text, parse_expr(item[2:], filename)))
  if len({name for name, _ in fields}) != len(fields):
    raise ExtractionError(f"{filename}: duplicate initializer field")
  return Initializer(tuple(fields))


def parse_structs(tokens: list[Tok], filename: str) -> dict[str, dict[str, str]]:
  structs: dict[str, dict[str, str]] = {}
  i = 0
  while i < len(tokens):
    if tokens[i].text == "struct" and i and tokens[i - 1].text in {"pub", "struct"}:
      if i + 2 >= len(tokens) or tokens[i + 1].kind != "ident" or tokens[i + 2].text != "{":
        raise ExtractionError(f"{filename}: malformed struct declaration")
      name = tokens[i + 1].text
      end = matching(tokens, i + 2)
      fields: dict[str, str] = {}
      for item in split_top(tokens[i + 3:end]):
        if len(item) < 3 or item[0].text != "pub" or item[1].kind != "ident" or item[2].text != ":":
          raise ExtractionError(f"{filename}: unsupported struct field declaration")
        if item[1].text in fields:
          raise ExtractionError(f"{filename}: duplicate struct field {item[1].text}")
        fields[item[1].text] = " ".join(token.text for token in item[3:])
      if name in structs:
        raise ExtractionError(f"{filename}: duplicate struct {name}")
      structs[name] = fields
      i = end + 1
    else:
      i += 1
  return structs


def impl_blocks(tokens: list[Tok], filename: str) -> list[tuple[list[Tok], list[Tok]]]:
  result = []
  i = 0
  while i < len(tokens):
    if tokens[i].text != "impl":
      i += 1
      continue
    brace = next((j for j in range(i + 1, len(tokens)) if tokens[j].text == "{"), None)
    if brace is None:
      raise ExtractionError(f"{filename}: impl without body")
    end = matching(tokens, brace)
    result.append((tokens[i + 1:brace], tokens[brace + 1:end]))
    i = end + 1
  return result


def method_body(body: list[Tok], name: str, filename: str) -> list[Tok]:
  hits = [i for i, token in enumerate(body) if token.text == "fn" and i + 1 < len(body) and body[i + 1].text == name]
  if len(hits) != 1:
    raise ExtractionError(f"{filename}: expected exactly one {name} method")
  start = hits[0]
  brace = next((i for i in range(start, len(body)) if body[i].text == "{"), None)
  if brace is None:
    raise ExtractionError(f"{filename}: method {name} has no body")
  end = matching(body, brace)
  return body[brace + 1:end]


def parse_file(path: Path, source: Path) -> tuple[str, Initializer, list[Leaf]]:
  filename = str(path.relative_to(source))
  tokens = tokenize(path.read_text(encoding="utf-8"), filename)
  structs = parse_structs(tokens, filename)
  methods: dict[str, Initializer] = {}
  root_impls: list[tuple[str, list[Tok]]] = []
  for header, body in impl_blocks(tokens, filename):
    if len(header) >= 3 and header[0].text == "MetadataAdapter" and header[1].text == "for":
      if len(header) != 3 or header[2].kind != "ident":
        raise ExtractionError(f"{filename}: malformed MetadataAdapter impl")
      root_impls.append((header[2].text, body))
    elif len(header) == 1 and header[0].kind == "ident":
      name = header[0].text
      body_tokens = method_body(body, "populate", filename)
      if name in methods:
        raise ExtractionError(f"{filename}: duplicate populate helper {name}")
      methods[name] = parse_initializer(body_tokens, filename)
  if len(root_impls) != 1:
    raise ExtractionError(f"{filename}: expected exactly one MetadataAdapter root")
  root, root_body = root_impls[0]
  if root not in structs or root not in methods:
    raise ExtractionError(f"{filename}: root {root} is missing struct or populate helper")
  name_body = method_body(root_body, "name", filename)
  if len(name_body) != 5 or name_body[0].kind != "string" or not take(name_body[1:], ".", "to_string", "(", ")"):
    raise ExtractionError(f"{filename}: root name method is not a literal")
  try:
    declared_name = json.loads(name_body[0].text)
  except json.JSONDecodeError as error:
    raise ExtractionError(f"{filename}: invalid root name string") from error
  if declared_name != root:
    raise ExtractionError(f"{filename}: root name {declared_name!r} != {root!r}")
  root_populate = method_body(root_body, "populate", filename)
  # The adapter method is intentionally checked, including its offset binding.
  expected = ["let", "offset", "=", "0", ";"]
  if [t.text for t in root_populate[:5]] != expected:
    raise ExtractionError(f"{filename}: root populate has unexpected offset setup")
  call = root_populate[5:]
  if len(call) != 14 or not take(call[:4], "Result", "::", "Ok", "("):
    raise ExtractionError(f"{filename}: root populate call is malformed")
  if not (call[4].text == root and take(call[5:8], "::", "populate", "(") and
          take(call[8:11], "row", ",", "offset")):
    raise ExtractionError(f"{filename}: root populate does not call its helper")
  # The final closing parenthesis and ? are part of the exact call shape.
  if call[11].text != ")" or call[12].text != "?" or call[13].text != ")":
    raise ExtractionError(f"{filename}: root populate has unsupported expression")
  for type_name, init in methods.items():
    if type_name not in structs:
      raise ExtractionError(f"{filename}: helper {type_name} has no struct")
    actual = {name for name, _ in init.fields}
    if actual != set(structs[type_name]):
      raise ExtractionError(f"{filename}: unmatched initializer for {type_name}")
    for field, expression in init.fields:
      if isinstance(expression, Empty) and structs[type_name][field] != "Option < Infallible >":
        raise ExtractionError(f"{filename}: unsupported None mapping for {type_name}.{field}")
  for type_name, fields in structs.items():
    if type_name not in methods:
      raise ExtractionError(f"{filename}: struct {type_name} has no populate helper")

  stack: list[str] = []
  def validate_refs(expr: object, active: list[str]) -> None:
    if isinstance(expr, Call):
      if expr.name not in methods:
        raise ExtractionError(f"{filename}: unknown helper {expr.name}")
      if expr.name in active:
        raise ExtractionError(f"{filename}: cyclic helper reference {' -> '.join(active + [expr.name])}")
      validate_refs(methods[expr.name], active + [expr.name])
    elif isinstance(expr, Array):
      validate_refs(expr.child, active)
    elif isinstance(expr, Initializer):
      for _, child in expr.fields:
        validate_refs(child, active)
    elif not isinstance(expr, (Scalar, Empty)):
      raise ExtractionError(f"{filename}: unknown IR node")

  for helper_name, helper_init in methods.items():
    validate_refs(helper_init, [helper_name])

  def flatten(expr: object, offset: int, path_prefix: str) -> list[tuple[str, int, str]]:
    if isinstance(expr, Scalar):
      ordinal = expr.ordinal + offset
      if ordinal < 0 or ordinal > MAX_ORDINAL:
        raise ExtractionError(f"{filename}: physical ordinal overflow")
      return [(path_prefix, ordinal, expr.family)]
    if isinstance(expr, Call):
      if expr.name not in methods:
        raise ExtractionError(f"{filename}: unknown helper {expr.name}")
      if expr.name in stack:
        raise ExtractionError(f"{filename}: cyclic helper reference {' -> '.join(stack + [expr.name])}")
      stack.append(expr.name)
      output = flatten(methods[expr.name], offset, path_prefix)
      stack.pop()
      return output
    if isinstance(expr, Array):
      if expr.count > MAX_LEAVES:
        raise ExtractionError(f"{filename}: array count exceeds flattened leaf limit")
      if expr.count * expr.stride > MAX_ORDINAL:
        raise ExtractionError(f"{filename}: array offset multiplication overflow")
      output: list[tuple[str, int, str]] = []
      for index in range(expr.count):
        child_path = f"{path_prefix}[{index}]"
        output.extend(flatten(expr.child, offset + expr.stride * index, child_path))
        if len(output) > MAX_LEAVES:
          raise ExtractionError(f"{filename}: flattened leaf limit exceeded")
      return output
    if isinstance(expr, Initializer):
      output = []
      for field, child in expr.fields:
        field_path = f"{path_prefix}.{field}" if path_prefix else field
        output.extend(flatten(child, offset, field_path))
      return output
    if isinstance(expr, Empty):
      return []
    raise ExtractionError(f"{filename}: unknown IR node")

  flattened = flatten(Call(root), 0, "")
  ordinals = sorted(item[1] for item in flattened)
  if ordinals != list(range(len(ordinals))):
    raise ExtractionError(f"{filename}: duplicate or gapped physical ordinals")
  leaves = [Leaf(root, path, ordinal, family) for path, ordinal, family in flattened]
  return root, Initializer(tuple()), leaves


def descriptor_digest(leaves: list[Leaf]) -> str:
  canonical = b"".join(
    f"{leaf.sheet}\0{leaf.path}\0{leaf.ordinal}\0{leaf.family}\n".encode() for leaf in leaves
  )
  return sha256(canonical)


def generated_files(leaves: list[Leaf], source_manifest: str, source_count: int) -> dict[str, bytes]:
  sheets = sorted({leaf.sheet for leaf in leaves})
  digest = descriptor_digest(leaves)
  chunks = [leaves[i:i + SHARD_RECORDS] for i in range(0, len(leaves), SHARD_RECORDS)]
  files: dict[str, bytes] = {}
  module = [
    "// @generated by scripts/emit-ffxiv-sheet-schema.py; do not edit.",
    "#[derive(Clone, Copy, Debug, Eq, PartialEq)]",
    "pub enum PrimitiveFamily {",
    "  Bool,",
    "  I8,",
    "  I16,",
    "  I32,",
    "  I64,",
    "  U8,",
    "  U16,",
    "  U32,",
    "  U64,",
    "  F32,",
    "  String",
    "}",
    "#[derive(Clone, Copy, Debug, Eq, PartialEq)]",
    "pub struct SheetFieldDescriptor {",
    "  pub sheet: &'static str,",
    "  pub path: &'static str,",
    "  pub ordinal: u32,",
    "  pub primitive: PrimitiveFamily",
    "}",
    f'pub const INPUT_MANIFEST_SHA256: &str = "{source_manifest}";',
    f"pub const INPUT_FILE_COUNT: usize = {source_count};",
    f"pub const SHEET_COUNT: usize = {len(sheets)};",
    f"pub const DESCRIPTOR_COUNT: usize = {len(leaves)};",
    f'pub const DESCRIPTOR_DIGEST_SHA256: &str = "{digest}";',
  ]
  for index in range(len(chunks)):
    module.append(f"pub mod shard_{index:03};")
  module.append("pub static DESCRIPTOR_SHARDS: &[&[SheetFieldDescriptor]] = &[")
  module.extend(
    f"  shard_{index:03}::DESCRIPTORS{',' if index + 1 < len(chunks) else ''}"
    for index in range(len(chunks))
  )
  module.append("];" )
  files["mod.rs"] = ("\n".join(module) + "\n").encode()
  for index, chunk in enumerate(chunks):
    lines = ["// @generated by scripts/emit-ffxiv-sheet-schema.py; do not edit.", "use super::{PrimitiveFamily, SheetFieldDescriptor};", "", "#[rustfmt::skip]", "pub static DESCRIPTORS: &[SheetFieldDescriptor] = &["]
    lines.extend(
      f'  SheetFieldDescriptor {{ sheet: "{leaf.sheet}", path: "{leaf.path}", ordinal: {leaf.ordinal}, primitive: PrimitiveFamily::{leaf.family} }},'
      for leaf in chunk
    )
    lines.append("];" )
    files[f"shard_{index:03}.rs"] = ("\n".join(lines) + "\n").encode()
  provenance = (
    "# Generated sheet schema provenance\n\n"
    "This directory is metadata only. It is generated from the read-only pinned "
    f"source `{DEFAULT_SOURCE}`; no installed game files are read.\n\n"
    f"* Canonical input manifest SHA-256: `{source_manifest}` ({source_count} files)\n"
    f"* Sheets: {len(sheets)}; flattened descriptors: {len(leaves)}\n"
    f"* Canonical descriptor digest: `{digest}`\n"
    "* Grammar: literal row.field conversions, nested Type::populate, and literal read_array count/stride.\n"
    "* Primitive families preserve exact generated conversion widths: I8, I16, I32, I64, U8, U16, U32, U64, F32, String, and Bool; packed-bool compatibility is a later reader concern.\n"
    "* Physical ordinals are checked for dense zero-based coverage per sheet; unsupported or ambiguous input aborts generation.\n"
  )
  files["PROVENANCE.md"] = provenance.encode()
  oversized = [
    (name, len(data.splitlines())) for name, data in files.items()
    if name.endswith(".rs") and len(data.splitlines()) >= MAX_PHYSICAL_LINES
  ]
  if oversized:
    raise ExtractionError(f"generated Rust shard exceeds physical-line cap: {oversized}")
  return files


def check_representatives(leaves: list[Leaf]) -> None:
  by_sheet = {(leaf.sheet, leaf.path): leaf for leaf in leaves}
  expected_families = {"Bool", "I8", "I16", "I32", "I64", "U8", "U16", "U32", "U64", "F32", "String"}
  actual_families = {leaf.family for leaf in leaves}
  if not actual_families <= expected_families or {"Signed", "Unsigned"} & actual_families:
    raise ExtractionError(f"exact primitive-family variant assertion failed: {sorted(actual_families)}")
  exact_examples = {
    ("World", "name"): "String",
    ("World", "is_public"): "Bool",
    ("Achievement", "achievement_category"): "U8",
    ("BattleLeve", "rule"): "I32",
  }
  for key, family in exact_examples.items():
    leaf = by_sheet.get(key)
    if leaf is None or leaf.family != family:
      raise ExtractionError(f"exact primitive-family assertion failed for {key}: expected {family}")
  for index in range(8):
    for field, ordinal in (("item_name", 3 + index * 3), ("is_hq", 4 + index * 3), ("quantity", 5 + index * 3)):
      leaf = by_sheet.get(("AnimaWeapon5TradeItem", f"unnamed3[{index}].{field}"))
      if leaf is None or leaf.ordinal != ordinal:
        raise ExtractionError("AnimaWeapon5TradeItem representative ordinal assertion failed")
  category = by_sheet.get(("AnimaWeapon5TradeItem", "category"))
  if category is None or category.ordinal != 27:
    raise ExtractionError("AnimaWeapon5TradeItem category ordinal assertion failed")
  for i in range(7):
    for j in range(8):
      leaf = by_sheet.get(("CharaMakeType", f"facial_feature_option[{i}][{j}]"))
      if leaf is None or leaf.ordinal != 3291 + 8 * i + j:
        raise ExtractionError("CharaMakeType nested-array ordinal assertion failed")


def extract(source: Path) -> tuple[dict[str, bytes], list[Leaf], str]:
  files, manifest = verify_source(source)
  sheet_dir = source / "src" / "sheet"
  paths = sorted(p for p in sheet_dir.glob("*.rs") if p.name != "mod.rs")
  if not paths:
    raise ExtractionError("no generated sheet files")
  roots: dict[str, Path] = {}
  all_leaves: list[Leaf] = []
  for path in paths:
    root, _, leaves = parse_file(path, source)
    if root in roots:
      raise ExtractionError(f"duplicate sheet root {root}: {roots[root]} and {path}")
    roots[root] = path
    all_leaves.extend(leaves)
  if len(roots) != len(paths):
    raise ExtractionError("missing or duplicate sheet roots")
  all_leaves.sort(key=lambda leaf: (leaf.sheet, leaf.ordinal, leaf.path, leaf.family))
  check_representatives(all_leaves)
  return generated_files(all_leaves, manifest, len(files)), all_leaves, manifest


def reject_unmanaged(output: Path, expected: set[str]) -> None:
  if not output.exists():
    return
  actual = {p.relative_to(output).as_posix() for p in output.rglob("*") if p.is_file()}
  stale = sorted(actual - expected)
  if stale:
    raise ExtractionError(f"stale or unmanaged generated files: {stale[:8]}")


def main() -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
  parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
  parser.add_argument("--check", action="store_true", help="verify regeneration without writing")
  args = parser.parse_args()
  try:
    expected, leaves, manifest = extract(args.source)
    reject_unmanaged(args.output, set(expected))
    mismatches = sorted(
      name for name, data in expected.items()
      if not (args.output / name).is_file() or (args.output / name).read_bytes() != data
    )
    missing = sorted(set(expected) - {p.relative_to(args.output).as_posix() for p in args.output.rglob("*") if p.is_file()}) if args.output.exists() else sorted(expected)
    if args.check:
      if mismatches or missing:
        raise ExtractionError(f"generated schema is stale (missing={missing[:5]}, mismatched={mismatches[:5]})")
      print(f"checked {len(leaves)} descriptors across {len({leaf.sheet for leaf in leaves})} sheets; digest={descriptor_digest(leaves)}")
      return 0
    args.output.mkdir(parents=True, exist_ok=True)
    for name, data in expected.items():
      path = args.output / name
      path.parent.mkdir(parents=True, exist_ok=True)
      path.write_bytes(data)
    print(f"emitted {len(leaves)} descriptors across {len({leaf.sheet for leaf in leaves})} sheets; manifest={manifest}")
    return 0
  except ExtractionError as error:
    print(f"error: {error}", file=sys.stderr)
    return 1


if __name__ == "__main__":
  raise SystemExit(main())
