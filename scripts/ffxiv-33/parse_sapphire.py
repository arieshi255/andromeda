#!/usr/bin/env python3
"""Parse the deliberately small Sapphire Addon declaration subset.

This is not a C++ parser.  It tokenizes enough C++ to find brace-balanced
``struct`` declarations, then accepts exactly the two declarations reviewed
for the FFXIV 3.3 Addon pilot.  The source is an explicit input: no checkout,
network access, or fallback header is used.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys


EXPECTED_COMMIT = "151c4dc15f0e43436ed96c79ed36aa7ebc404a5d"
EXPECTED_LINE_FIRST = 139
EXPECTED_LINE_LAST = 149
TARGETS = ("AddonTextStruct", "Addon")
EXPECTED_SOURCE = "deps/datReader/Exd/Structs.h"


class ParseError(RuntimeError):
  """The supplied header is outside the bounded grammar."""


@dataclass(frozen=True)
class Token:
  value: str
  kind: str
  line: int
  column: int


@dataclass(frozen=True)
class StructDeclaration:
  name: str | None
  keyword_index: int
  open_index: int | None
  close_index: int | None
  end_index: int


IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


def tokenize(source: str) -> list[Token]:
  tokens: list[Token] = []
  index = 0
  line = 1
  column = 1

  def advance(value: str) -> None:
    nonlocal line, column
    newlines = value.count("\n")
    if newlines:
      line += newlines
      column = len(value) - value.rfind("\n")
    else:
      column += len(value)

  while index < len(source):
    char = source[index]
    if char.isspace():
      advance(char)
      index += 1
      continue
    if source.startswith("//", index):
      end = source.find("\n", index + 2)
      end = len(source) if end < 0 else end
      advance(source[index:end])
      index = end
      continue
    if source.startswith("/*", index):
      end = source.find("*/", index + 2)
      if end < 0:
        raise ParseError("unterminated block comment")
      end += 2
      advance(source[index:end])
      index = end
      continue
    if char in ('"', "'"):
      start_line, start_column = line, column
      quote = char
      cursor = index + 1
      escaped = False
      while cursor < len(source):
        current = source[cursor]
        if escaped:
          escaped = False
        elif current == "\\":
          escaped = True
        elif current == quote:
          cursor += 1
          break
        cursor += 1
      else:
        raise ParseError(f"unterminated {quote} literal at line {start_line}")
      value = source[index:cursor]
      tokens.append(Token(value, "literal", start_line, start_column))
      advance(value)
      index = cursor
      continue
    match = IDENT.match(source, index)
    if match:
      value = match.group(0)
      tokens.append(Token(value, "identifier", line, column))
      advance(value)
      index = match.end()
      continue
    if char.isdigit():
      cursor = index + 1
      while cursor < len(source) and (source[cursor].isalnum() or source[cursor] in "._"):
        cursor += 1
      value = source[index:cursor]
      tokens.append(Token(value, "number", line, column))
      advance(value)
      index = cursor
      continue
    # Punctuation is intentionally single-character.  The selected grammar
    # compares complete token sequences, so accepting operators here cannot
    # accidentally make an unsupported member valid.
    if char in "{}[]();,:<>*&=+-!?|.#~/\\%":
      tokens.append(Token(char, "punctuation", line, column))
      advance(char)
      index += 1
      continue
    raise ParseError(f"unsupported character {char!r} at line {line}, column {column}")
  return tokens


def validate_delimiters(tokens: list[Token]) -> None:
  pairs = {"{": "}", "[": "]", "(": ")"}
  closing = set(pairs.values())
  stack: list[tuple[str, Token]] = []
  for token in tokens:
    if token.value in pairs:
      stack.append((pairs[token.value], token))
    elif token.value in closing:
      if not stack or stack[-1][0] != token.value:
        raise ParseError(f"unmatched {token.value!r} at line {token.line}")
      stack.pop()
  if stack:
    expected, token = stack[-1]
    raise ParseError(f"unterminated {token.value!r} at line {token.line}; expected {expected!r}")


def matching_brace(tokens: list[Token], opening: int) -> int:
  if opening >= len(tokens) or tokens[opening].value != "{":
    raise ParseError("internal parser error: expected an opening brace")
  depth = 0
  for index in range(opening, len(tokens)):
    if tokens[index].value == "{":
      depth += 1
    elif tokens[index].value == "}":
      depth -= 1
      if depth == 0:
        return index
  raise ParseError("unterminated struct body")


def find_struct_declarations(tokens: list[Token]) -> list[StructDeclaration]:
  declarations: list[StructDeclaration] = []
  for index, token in enumerate(tokens):
    if token.value != "struct":
      continue
    name_index = index + 1
    name = None
    if name_index < len(tokens) and tokens[name_index].kind == "identifier":
      name = tokens[name_index].value
      cursor = name_index + 1
    elif name_index < len(tokens) and tokens[name_index].value == "{":
      cursor = name_index
    else:
      raise ParseError(f"struct at line {token.line} has no name or body")

    open_index: int | None = None
    close_index: int | None = None
    end_index = cursor
    # A declaration may have an unselected base/attribute clause.  We do not
    # interpret it, but still find its balanced body so the count is honest.
    while cursor < len(tokens):
      if tokens[cursor].value == "{":
        open_index = cursor
        close_index = matching_brace(tokens, cursor)
        end_index = close_index
        if close_index + 1 < len(tokens) and tokens[close_index + 1].value == ";":
          end_index += 1
        break
      if tokens[cursor].value == ";":
        end_index = cursor
        break
      cursor += 1
    else:
      raise ParseError(f"struct {name or '<anonymous>'} at line {token.line} has no terminator")
    declarations.append(StructDeclaration(name, index, open_index, close_index, end_index))
  return declarations


def member_values(tokens: list[Token], declaration: StructDeclaration) -> list[str]:
  if declaration.open_index is None or declaration.close_index is None:
    raise ParseError("selected struct is not a definition")
  return [token.value for token in tokens[declaration.open_index + 1:declaration.close_index]]


def exact_definition(tokens: list[Token], declaration: StructDeclaration, expected: list[str]) -> bool:
  if declaration.open_index is None or declaration.close_index is None:
    return False
  # Selected declarations have no inheritance, attributes, or other clause
  # between the name and body. Unselected declarations are only counted.
  if declaration.open_index != declaration.keyword_index + 2:
    return False
  if declaration.end_index != declaration.close_index + 1:
    return False
  if declaration.end_index >= len(tokens) or tokens[declaration.end_index].value != ";":
    return False
  return member_values(tokens, declaration) == expected


def parse_text(source: str) -> dict[str, object]:
  tokens = tokenize(source)
  validate_delimiters(tokens)
  declarations = find_struct_declarations(tokens)
  selected: dict[str, StructDeclaration] = {}
  for declaration in declarations:
    if declaration.name not in TARGETS:
      continue
    if declaration.name in selected:
      raise ParseError(f"duplicate selected declaration: {declaration.name}")
    selected[declaration.name] = declaration

  if set(selected) != set(TARGETS):
    missing = sorted(set(TARGETS) - set(selected))
    raise ParseError(f"missing selected declaration(s): {', '.join(missing)}")
  for name in TARGETS:
    declaration = selected[name]
    start_line = tokens[declaration.keyword_index].line
    end_line = tokens[declaration.end_index].line
    if not (EXPECTED_LINE_FIRST <= start_line <= EXPECTED_LINE_LAST and end_line <= EXPECTED_LINE_LAST):
      raise ParseError(f"selected {name} is outside Structs.h:{EXPECTED_LINE_FIRST}-{EXPECTED_LINE_LAST}")

  if not exact_definition(tokens, selected["AddonTextStruct"], ["Excel", ":", ":", "StringOffset", "Text", ";"]):
    raise ParseError("AddonTextStruct does not have the exact StringOffset Text member")
  if not exact_definition(tokens, selected["Addon"], ["AddonTextStruct", "Text", ";"]):
    raise ParseError("Addon does not have the exact nested AddonTextStruct Text member")

  unselected = sum(1 for declaration in declarations if declaration.name not in TARGETS)
  return {
    "format": "ffxiv-33-sapphire-addon-v1",
    "provenance": {
      "license": "AGPL-3.0",
      "sapphire_commit": EXPECTED_COMMIT,
      "status": "unverified",
      "note": "This metadata does not imply the full schema or game authorization.",
    },
    "scope": "Addon-only offline candidate",
    "selected": {
      "Addon": {"field_path": "Text.Text", "kind": "string-offset"},
      "AddonTextStruct": {"field_path": "Text", "kind": "string-offset"},
    },
    "source_sha256": "",
    "unselected_cpp_struct_declarations": {
      "count": unselected,
      "status": "NOT validated",
    },
  }


def expected_git_source(source: Path) -> bytes:
  """Read the reviewed header from Sapphire without modifying the checkout."""
  try:
    result = subprocess.run(
      ["git", "-C", str(source.parent), "show", f"{EXPECTED_COMMIT}:{EXPECTED_SOURCE}"],
      stdout=subprocess.PIPE,
      stderr=subprocess.PIPE,
      check=False,
    )
  except OSError as error:
    raise ParseError(f"cannot verify Sapphire provenance with git: {error}") from error
  if result.returncode != 0:
    detail = result.stderr.decode("utf-8", errors="replace").strip()
    raise ParseError(f"cannot read {EXPECTED_SOURCE} from Sapphire commit {EXPECTED_COMMIT}: {detail}")
  return result.stdout


def verify_git_source(source: Path, data: bytes) -> None:
  expected = expected_git_source(source)
  if data != expected:
    raise ParseError(
      f"source bytes do not match {EXPECTED_SOURCE} at Sapphire commit {EXPECTED_COMMIT}; "
      "refusing to assert reviewed provenance"
    )


def parse_file(source: Path, *, verify_provenance: bool = True) -> dict[str, object]:
  try:
    data = source.read_bytes()
  except OSError as error:
    raise ParseError(f"cannot read source {source}: {error}") from error
  try:
    text = data.decode("utf-8")
  except UnicodeDecodeError as error:
    raise ParseError(f"source is not UTF-8: {source}") from error
  result = parse_text(text)
  if verify_provenance:
    verify_git_source(source, data)
    result["provenance"]["status"] = "verified"  # type: ignore[index]
  result["source_sha256"] = hashlib.sha256(data).hexdigest()
  return result


def emit(source: Path, output: Path) -> None:
  if output.exists() or output.is_symlink():
    raise ParseError(f"refusing to overwrite existing output: {output}")
  result = parse_file(source)
  output.parent.mkdir(parents=True, exist_ok=True)
  encoded = (json.dumps(result, indent=2, sort_keys=True) + "\n").encode("utf-8")
  try:
    with output.open("xb") as handle:
      handle.write(encoded)
  except FileExistsError as error:
    raise ParseError(f"refusing to overwrite existing output: {output}") from error


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser(description=__doc__)
  parser.add_argument("--source", required=True, type=Path, help="Sapphire deps/datReader/Exd/Structs.h")
  parser.add_argument("--output", required=True, type=Path, help="fresh JSON output path")
  args = parser.parse_args(argv)
  try:
    emit(args.source, args.output)
  except ParseError as error:
    print(f"error: {error}", file=sys.stderr)
    return 2
  return 0


if __name__ == "__main__":
  raise SystemExit(main())
