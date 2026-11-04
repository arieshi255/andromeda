#!/usr/bin/env python3
"""Project the pinned SaintCoinach-generated sheets into Andromeda.

This script is intentionally a projection, not a generator. It verifies the
complete pinned content manifest, copies the generated Rust, and applies one
explicit nightly rustfmt projection. The other mechanical projection is the
architecture-required split of
``hair_make_type.rs``; the script proves that the retained prefix and moved
implementation reconstruct the original bytes.
"""

from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess


PINNED_INPUT = Path("/tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets")
REPOSITORY_ROOT = Path(__file__).resolve().parent.parent
RUSTFMT_CONFIG = REPOSITORY_ROOT / "rustfmt.toml"
RUSTFMT_VERSION = "rustfmt 1.9.0-nightly (f8a08b688c 2026-05-30)"
EXPECTED_CANONICAL_INPUT_MANIFEST_SHA256 = "f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f"
EXPECTED_SUPPLIED_INPUT_MANIFEST_SHA256 = "28ea0ad42a80ae363966378679471026085f873a0218933b664381cf44f8e307"
EXPECTED_ORIGINAL_MANIFEST_SHA256 = "59f2c515460430a8c6b945bd3d1abb348180238cf75afec29cab5437635cb5db"
EXPECTED_SOURCE_FILE_COUNT = 816
HAIR_PREFIX_LINES = 1182
HAIR_IMPL_START_LINE = 1183
HAIR_IMPL_END_LINE = 2354
MAX_PHYSICAL_LINES = 2000
FIELD_ORDINAL = re.compile(
  rb"r#([A-Za-z0-9_]+)\s*:\s*row\.field\(\s*(\d+)usize\s*\+\s*offset\s*\)\?\.into_([A-Za-z0-9_]+)\(\)"
)


def sha256(data: bytes) -> str:
  return hashlib.sha256(data).hexdigest()


def input_files(source: Path) -> list[Path]:
  allowed = {"Cargo.toml", "Cargo.lock", "README.md"}
  all_files = sorted(path for path in source.rglob("*") if path.is_file() and "target" not in path.parts)
  for path in all_files:
    relative = path.relative_to(source)
    if relative.parts[0] == "src":
      if path.suffix != ".rs":
        raise RuntimeError(f"unexpected non-Rust source file: {relative}")
    elif relative.as_posix() not in allowed:
      raise RuntimeError(f"unexpected input file: {relative}")
  files = sorted(path for path in all_files if path.relative_to(source).parts[0] == "src")
  files.extend(source / name for name in ("Cargo.lock", "Cargo.toml", "README.md"))
  return files


def input_manifest(source: Path, files: list[Path]) -> bytes:
  return b"".join(f"{sha256(path.read_bytes())}  {path.relative_to(source).as_posix()}\n".encode() for path in sorted(files, key=lambda path: path.relative_to(source).as_posix()))


def supplied_input_manifest(source: Path, files: list[Path]) -> bytes:
  def manifest_name(path: Path) -> str:
    return path.name if path.parent == source else str(path)

  return b"".join(f"{sha256(path.read_bytes())}  {manifest_name(path)}\n".encode() for path in files)


def write_if_changed(path: Path, data: bytes) -> None:
  if path.exists() and path.read_bytes() == data:
    return
  path.parent.mkdir(parents=True, exist_ok=True)
  temporary = path.with_name(f".{path.name}.tmp")
  temporary.write_bytes(data)
  os.replace(temporary, path)


def projection_manifest_hash(output: Path) -> str:
  files = [output / "Cargo.toml", output / "README.md"] + sorted((output / "src").rglob("*.rs"))
  manifest = b"".join(
    f"{sha256(path.read_bytes())}  {path.relative_to(output).as_posix()}\n".encode() for path in files
  )
  return sha256(manifest)


def field_ordinal_signature(data: bytes) -> list[tuple[bytes, bytes, bytes]]:
  return FIELD_ORDINAL.findall(re.sub(rb"\s+", b"", data))


def format_sources(output: Path) -> tuple[str, str, dict[str, str]]:
  version = subprocess.check_output(["rustfmt", "+nightly", "--version"], cwd=REPOSITORY_ROOT, text=True).strip()
  if version != RUSTFMT_VERSION:
    raise RuntimeError(f"unexpected rustfmt toolchain: {version!r}; expected {RUSTFMT_VERSION!r}")
  if not RUSTFMT_CONFIG.is_file():
    raise RuntimeError(f"missing formatter configuration: {RUSTFMT_CONFIG}")
  files = sorted((output / "src").rglob("*.rs"))
  before = {path.relative_to(output).as_posix(): field_ordinal_signature(path.read_bytes()) for path in files}
  for path in files:
    subprocess.run(
      ["rustfmt", "+nightly", "--edition", "2021", "--config-path", str(RUSTFMT_CONFIG), str(path)],
      cwd=REPOSITORY_ROOT,
      check=True,
    )
  after = {path.relative_to(output).as_posix(): field_ordinal_signature(path.read_bytes()) for path in files}
  if before != after:
    raise RuntimeError("rustfmt changed generated field/ordinal signatures")
  oversized = [(path.relative_to(output).as_posix(), len(path.read_text(encoding="utf-8").splitlines())) for path in files]
  oversized = [(path, count) for path, count in oversized if count >= MAX_PHYSICAL_LINES]
  if oversized:
    raise RuntimeError(f"formatter projection exceeded the physical-line cap: {oversized}")
  hashes = {
    relative: sha256((output / relative).read_bytes())
    for relative in (
      "src/error.rs",
      "src/lib.rs",
      "src/sheet/hair_make_type.rs",
      "src/sheet/hair_make_type_populate.rs",
    )
  }
  return version, projection_manifest_hash(output), hashes


def managed_output_paths(files: list[Path], source: Path) -> set[str]:
  managed = {"Cargo.toml", "README.md", "NOTICE.md", "LICENSE-MIT", "LICENSE-WTFPL", "PROVENANCE.md"}
  managed.update(path.relative_to(source).as_posix() for path in files if path.name.endswith(".rs"))
  managed.add("src/sheet/hair_make_type_populate.rs")
  return managed


def reject_unmanaged_output(output: Path, managed: set[str]) -> None:
  if not output.exists():
    return
  if not output.is_dir() or output.is_symlink():
    raise RuntimeError(f"output is not a normal directory: {output}")
  unexpected = sorted(
    path.relative_to(output).as_posix()
    for path in output.rglob("*")
    if path.is_file() and "target" not in path.relative_to(output).parts
    and path.relative_to(output).as_posix() not in managed
  )
  if unexpected:
    raise RuntimeError(f"refusing output with unmanaged files: {unexpected[:5]}")


def project_hair(source: bytes) -> tuple[bytes, bytes]:
  lines = source.splitlines(keepends=True)
  if len(lines) != HAIR_IMPL_END_LINE:
    raise RuntimeError(f"hair_make_type.rs has {len(lines)} lines, expected {HAIR_IMPL_END_LINE}")
  prefix = b"".join(lines[:HAIR_PREFIX_LINES])
  implementation = b"".join(lines[HAIR_PREFIX_LINES:HAIR_IMPL_END_LINE])
  if not implementation.startswith(b"impl HairMakeType {"):
    raise RuntimeError("hair_make_type.rs implementation boundary is not stable")
  if prefix + implementation != source:
    raise RuntimeError("hair_make_type.rs split does not reconstruct original bytes")
  root = prefix + b'#[path = "hair_make_type_populate.rs"]\nmod populate;\n'
  helper = (
    b"use super::HairMakeType;\n"
    b"use crate::error::PopulateError;\n"
    b"use ironworks::excel::Row;\n"
    b"use std::result::Result;\n"
    + implementation
  )
  return root, helper


def package_manifest() -> bytes:
  return b'''[package]
name = "andromeda-ffxiv-sheets"
version = "0.1.0"
edition = "2021"
license = "MIT"
publish = false
description = "Internal FFXIV sheet projections generated from SaintCoinach metadata"

[dependencies]
ironworks = { version = "=0.4.1", features = ["excel"] }
'''


def notices() -> bytes:
  return b'''# Notices

This is an internal, generated FFXIV sheet source package. Its generated sheet
types are public source types only; it is not a typed retrieval service, plugin
ABI, profile, or deployment artifact.

* The `ironworks` runtime dependency is MIT licensed.
* The generated sheet layout and names are derived from SaintCoinach metadata,
  which is distributed under the WTFPL 2.0. See `LICENSE-WTFPL`.
* The generator/projector code in this repository is MIT licensed. See
  `LICENSE-MIT`.

The generated source is retained as an internal game-data projection only;
this notice does not assert semantic compatibility with every game revision.
'''


def mit_license() -> bytes:
  return b'''MIT License

Copyright (c) 2026 Andromeda contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
'''


def wtfpl_license() -> bytes:
  return b'''DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
Version 2, December 2004

Copyright (C) 2004 Sam Hocevar <sam@hocevar.net>

Everyone is permitted to copy and distribute verbatim or modified copies of
this license document, and changing it is allowed as long as the name is
changed.

DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

0. You just DO WHAT THE FUCK YOU WANT TO.
'''


def provenance(
  source: Path,
  input_hash: str,
  source_count: int,
  hair_hash: str,
  projection_hash: str,
  formatter_version: str,
  preformat_hash: str,
  formatted_hashes: dict[str, str],
) -> bytes:
  return f'''# Projection provenance

This package is an internal source projection. It exposes no adapter service,
plugin ABI, wire API, executable profile, or deployment authorization.

## Pinned input

* Input: `{source}/`
* Canonical input manifest: `{input_hash}` (`{EXPECTED_SOURCE_FILE_COUNT}` files,
  including the source `Cargo.lock`; the package does not copy that lockfile)
* Supplied historical manifest (absolute-path form): `{EXPECTED_SUPPLIED_INPUT_MANIFEST_SHA256}`
* Original `Cargo.toml` SHA-256: `{EXPECTED_ORIGINAL_MANIFEST_SHA256}`
* SaintCoinach provider: `0b22b78f97951bb66bfa78fb561aa4c7bf7af7cd`
* Generated Excel marker: `2026.10.16.0000.0000`
* Original source tree excluding `Cargo.lock`/`target`: `815` files (`Cargo.toml`
  plus `814` Rust/README files)
* Source Rust/README inventory projected: `{source_count}` files
* Projected Rust/README inventory after the mechanical helper split: `815` files
* Original `hair_make_type.rs` SHA-256: `{hair_hash}`
* Projected Cargo/source/README manifest: `{projection_hash}` (`816` files)

The input tree was checked for the exact canonical manifest before any output
was written. Any equivalent relocated copy of the pinned tree is accepted;
the content hash, not an absolute path, is the pin. `Cargo.lock` and `target/`
are intentionally excluded from the new package. The generated source is
copied byte-for-byte before deterministic rustfmt projection, except for the
public root module boundary and the mechanical `HairMakeType` split.

## Dependency and notices

The package pins registry `ironworks = "=0.4.1"` with the `excel` feature.
The supplied registry checksum is
`f39c5c802fc29dab4cde744ca2e9b6f718cca9137dc7d25d4a49cb5b75496d1f`.
SaintCoinach/WTFPL and ironworks/MIT provenance are recorded in `NOTICE.md`,
`LICENSE-WTFPL`, and `LICENSE-MIT`.

## Exact projection command

```text
python3 scripts/project-ffxiv-sheets.py --input {source} --output andromeda-ffxiv-sheets
```

CWD: repository root. Environment: `PYTHONHASHSEED=0`, `RUSTUP_TOOLCHAIN=nightly`
(the script does not depend on hash iteration order). The command is deterministic and may be
rerun for the designated package; it does not delete unrelated output files.

## Deterministic projection facts

The values in this section are produced by this projector on every successful
run; they are not historical validation claims.

* Formatter: `{formatter_version}`
* Pre-format projection manifest: `{preformat_hash}`
* Post-format projection manifest: `{projection_hash}`
* Formatted output hashes: `src/error.rs` `{formatted_hashes["src/error.rs"]}`, `src/lib.rs` `{formatted_hashes["src/lib.rs"]}`, `src/sheet/hair_make_type.rs` `{formatted_hashes["src/sheet/hair_make_type.rs"]}`, `src/sheet/hair_make_type_populate.rs` `{formatted_hashes["src/sheet/hair_make_type_populate.rs"]}`

## Historical validation evidence

The initial projection evidence predates the World.Name facade and is tied to
the original package manifest
`d5909bbb145fd0d5e1d4475f999afe6466f846c585b5316246232434ad692876`; it must not be rewritten with the
current projection manifest. The initial projection command's empty-output log
is archived at `/tmp/opencode/ffxiv-sheets-validation/projection-final.log`
(SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`).
The complete historical raw evidence remains under
`/tmp/opencode/ffxiv-sheets-validation/`, including the original Windows GNU,
workspace, architecture, isolation, and formatter logs. Those records are
immutable historical evidence, not checks performed by a later projector run.
That evidence reports 814 original Rust/README files, 812 byte-identical before
formatting, retention of all 1,166 field/ordinal conversions across the hair
split, and root lockfile SHA-256
`6693830d29505c8d7587173f48edfcc2b7642ed48aae4abf5eaa42b7f9f2edb`.

## Gate-1 facade validation addendum

The following is externally recorded evidence, not validation executed by this
projector. It is tied to the current package manifest
`8a3cdd3eb852f60c765b4d0f196e151a379bc5d6dec6f63dba9f3fc238175f4e` and the
exact raw logs under `/tmp/opencode/ffxiv-world-slice/gate1-facade/`.

```text
python3 scripts/project-ffxiv-sheets.py --input {source} --output andromeda-ffxiv-sheets
CWD: repository root; environment: PYTHONHASHSEED=0; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/projection.log; log SHA-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

python3 scripts/project-ffxiv-sheets.py --input {source} --output andromeda-ffxiv-sheets (idempotence rerun)
CWD: repository root; environment: PYTHONHASHSEED=0; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/idempotence.log; log SHA-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

CARGO_NET_OFFLINE=true cargo +nightly check -p andromeda-ffxiv-sheets --target x86_64-pc-windows-gnu --locked --offline
CWD: repository root; environment: CARGO_NET_OFFLINE=true; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/windows-check.log; log SHA-256: 7e67a2a42d27067e2ec6fc1906118fadbab656b281d56b4ee5560a779661a4bb

cargo +nightly fmt --manifest-path andromeda-ffxiv-sheets/Cargo.toml -- --check
CWD: repository root; environment: RUSTUP_TOOLCHAIN=nightly; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/fmt.log; log SHA-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

python3 scripts/check_architecture.py
CWD: repository root; environment: default; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/architecture.log; log SHA-256: 275171e09bb4df0c1764104f31980d2704597e0796a7b7391237ad0c6fd6993e

scripts/check-core-isolation.sh
CWD: repository root; environment: default; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/core-isolation.log; log SHA-256: a87ce9cdd6e7cdc06e269a15b7696fb38cf2a63f006edae47d7d5fb9590c4fb1
```

The package-only formatter and architecture checks establish repository
invariants; the Windows GNU check is compilation evidence only. None of these
records proves live-game execution, profile/schema authorization, or the
facade's executed row behavior; the combined Windows consumer assertion is a
later gate.
'''.encode()


def main() -> int:
  parser = argparse.ArgumentParser()
  parser.add_argument("--input", type=Path, default=PINNED_INPUT)
  parser.add_argument("--output", type=Path, default=REPOSITORY_ROOT / "andromeda-ffxiv-sheets")
  args = parser.parse_args()
  source = args.input.resolve()
  output = args.output.resolve()
  if REPOSITORY_ROOT not in output.parents:
    raise SystemExit(f"output must be inside the repository for deterministic rustfmt: {output}")
  if source == output or source in output.parents or output in source.parents:
    raise SystemExit("input and output trees must be separate")
  if not source.is_dir():
    raise SystemExit(f"missing pinned input: {source}")

  files = input_files(source)
  if len(files) != EXPECTED_SOURCE_FILE_COUNT:
    raise SystemExit(f"input inventory has {len(files)} files, expected {EXPECTED_SOURCE_FILE_COUNT}")
  manifest = input_manifest(source, files)
  manifest_hash = sha256(manifest)
  if manifest_hash != EXPECTED_CANONICAL_INPUT_MANIFEST_SHA256:
    raise SystemExit(f"input manifest changed: {manifest_hash}")
  if source == PINNED_INPUT.resolve() and sha256(supplied_input_manifest(source, files)) != EXPECTED_SUPPLIED_INPUT_MANIFEST_SHA256:
    raise SystemExit("supplied absolute-path input manifest changed")
  original_manifest = (source / "Cargo.toml").read_bytes()
  if sha256(original_manifest) != EXPECTED_ORIGINAL_MANIFEST_SHA256:
    raise SystemExit("original Cargo.toml hash changed")

  hair_original = (source / "src/sheet/hair_make_type.rs").read_bytes()
  hair_root, hair_helper = project_hair(hair_original)
  reject_unmanaged_output(output, managed_output_paths(files, source))
  for path in files:
    relative = path.relative_to(source)
    if relative.as_posix() == "Cargo.lock":
      continue
    if relative.as_posix() == "Cargo.toml":
      write_if_changed(output / "Cargo.toml", package_manifest())
    elif relative.as_posix() == "src/lib.rs":
      data = path.read_bytes()
      needle = b"pub mod sheet;"
      if data.count(needle) != 1:
        raise SystemExit("generated root module boundary is not stable")
      facade = b'''/// Generated source sheet types, exposed without any typed retrieval service.
pub mod sheet;

/// Copy the generated World.Name field into adapter-owned Rust memory.
pub fn world_name(row: &ironworks::excel::Row) -> Result<String, PopulateError> {
  Ok(<sheet::World as metadata::MetadataAdapter>::populate(row)?.name.to_string())
}
'''
      write_if_changed(output / relative, data.replace(needle, facade))
    elif relative.as_posix() == "src/sheet/hair_make_type.rs":
      write_if_changed(output / relative, hair_root)
      write_if_changed(output / "src/sheet/hair_make_type_populate.rs", hair_helper)
    else:
      write_if_changed(output / relative, path.read_bytes())

  preformat_hash = projection_manifest_hash(output)
  formatter_version, projected_hash, formatted_hashes = format_sources(output)
  write_if_changed(output / "NOTICE.md", notices())
  write_if_changed(output / "LICENSE-MIT", mit_license())
  write_if_changed(output / "LICENSE-WTFPL", wtfpl_license())
  write_if_changed(
    output / "PROVENANCE.md",
    provenance(
      source,
      manifest_hash,
      sum(1 for path in files if path.suffix == ".rs" or path.name == "README.md"),
      sha256(hair_original),
      projected_hash,
      formatter_version,
      preformat_hash,
      formatted_hashes,
    ),
  )
  return 0


if __name__ == "__main__":
  raise SystemExit(main())
