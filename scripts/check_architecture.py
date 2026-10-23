#!/usr/bin/env python3
"""Check the Phase 2 source-size and dependency boundaries.

The guard intentionally has no third-party dependencies.  It discovers Rust
workspace members from the root Cargo.toml rather than maintaining a crate
allowlist, and scans these maintained roots (de-duplicated): every discovered
workspace member directory, ``examples/``, and ``scripts/``.  Physical-line
checking covers exactly these extensions: ``.rs``, ``.c``, ``.h``, ``.cc``,
``.cpp``, ``.cxx``, ``.hpp``, ``.py``, ``.sh``, ``.bash``, ``.ps1``, ``.bat``,
and ``.cmd``.  The only excluded directory names inside those maintained
roots are the verified generated/package sets ``.git``, ``target``, and
``node_modules``.  There is no blanket ``vendor``, ``third_party``,
``external``, ``extern``, or ``libmem`` exclusion: those names can contain
first-party code when they occur below a maintained root.  There is no test,
generated-code, or file-size exemption.

The boundary ratchet is deliberately source-controlled in this file.  A
legacy allowance records an ID, exact path/token or crate edge, occurrence
count, owner, milestone, and removal command.  It permits the known current
state but rejects a new occurrence in an already-allowed file.  It is not a
line-number baseline, so a moved or split file must receive a reviewed,
explicit allowance rather than silently inheriting one.

The sole source-level concrete-adapter exception is the exact
``src/composition.rs`` path in the ``andromeda-lib`` runtime package (the
``runtime`` package name is accepted for isolated fixtures); its FFXIV/adapter
registration imports are not permitted in any other generic source file.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
import tempfile
import unittest
from unittest.mock import patch
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, Iterator

try:
  import tomllib
except ModuleNotFoundError:  # pragma: no cover - Python 3.11 is required by CI.
  tomllib = None  # type: ignore[assignment]


MAX_PHYSICAL_LINES = 2_000
SOURCE_EXTENSIONS = frozenset({
  ".rs", ".c", ".h", ".cc", ".cpp", ".cxx", ".hpp", ".py", ".sh", ".bash", ".ps1", ".bat", ".cmd"
})
EXCLUDED_DIR_NAMES = frozenset({
  ".git", "target", "node_modules"
})

# A concrete game package may only be registered by the runtime composition
# package, and only as an optional feature which is not in default features.
# Every discovered non-game workspace package is treated as generic; this is
# intentionally not a crate-name whitelist so new members cannot opt out.
CONCRETE_GAME_PREFIXES = ("andromeda-adapter-", "andromeda-ffxiv-")
RUNTIME_COMPOSITION_PACKAGE_NAMES = frozenset({"andromeda-lib", "runtime"})


@dataclass(frozen=True)
class LegacySourceAllowance:
  identifier: str
  path: str
  token: str
  count: int
  owner: str
  milestone: str
  removal_command: str


@dataclass(frozen=True)
class LegacyEdgeAllowance:
  identifier: str
  source: str
  target: str
  owner: str
  milestone: str
  removal_command: str
  optional: bool = False
  default_enabled: bool = True


def _source_allowance(identifier: str, path: str, token: str, count: int) -> LegacySourceAllowance:
  if path.startswith("andromeda-abi/") or path.startswith("andromeda-sdk/"):
    owner = "ABI/SDK migration lane"
    milestone = "Phase 4.1"
    command = "move the game wire declaration or typed wrapper to the game API/SDK and remove this allowance"
  elif path.startswith("andromeda-common/"):
    owner = "adapter-contract lane"
    milestone = "Phase 3.3/4.2"
    command = "move the game policy/service implementation behind the adapter contract and remove this allowance"
  elif path.startswith("andromeda-entry/"):
    owner = "bootstrap/adapter lane"
    milestone = "Phase 4.5/4.6"
    command = "remove game detection and startup file access from bootstrap, then remove this allowance"
  else:
    owner = "runtime/adapter lane"
    milestone = "Phase 3.3/4.3-4.4"
    command = "route the game interface or hook through the optional adapter composition and remove this allowance"
  return LegacySourceAllowance(
    identifier,
    path,
    token,
    count,
    owner,
    milestone,
    command,
  )


# Frozen counts from the approved 319a5bc/post-split working tree.  Entries
# are exact path + token counts: changing a token count in place requires a
# reviewed migration change and may not be hidden by a whole-file baseline.
LEGACY_SOURCE_ALLOWANCES: tuple[LegacySourceAllowance, ...] = tuple(
  _source_allowance(*entry) for entry in (
    ("BOUNDARY-LEGACY-SOURCE-001", "andromeda-abi/include/andromeda.h", "an_ffxiv_player_flag_best_effort", 1),
    ("BOUNDARY-LEGACY-SOURCE-002", "andromeda-abi/include/andromeda.h", "an_game_ffxiv_player", 1),
    ("BOUNDARY-LEGACY-SOURCE-003", "andromeda-abi/include/andromeda.h", "anffxivplayersnapshotfn", 2),
    ("BOUNDARY-LEGACY-SOURCE-004", "andromeda-abi/include/andromeda.h", "anffxivplayersnapshotv1", 3),
    ("BOUNDARY-LEGACY-SOURCE-005", "andromeda-abi/include/andromeda.h", "anffxivplayerv1", 2),
    ("BOUNDARY-LEGACY-SOURCE-006", "andromeda-abi/include/andromeda.h", "ffxiv", 1),
    ("BOUNDARY-LEGACY-SOURCE-007", "andromeda-abi/src/lib.rs", "anffxivplayersnapshotfn", 2),
    ("BOUNDARY-LEGACY-SOURCE-008", "andromeda-abi/src/lib.rs", "anffxivplayersnapshotv1", 13),
    ("BOUNDARY-LEGACY-SOURCE-009", "andromeda-abi/src/lib.rs", "anffxivplayerv1", 4),
    ("BOUNDARY-LEGACY-SOURCE-010", "andromeda-abi/src/lib.rs", "ffxiv", 1),
    ("BOUNDARY-LEGACY-SOURCE-011", "andromeda-abi/src/lib.rs", "ffxiv_player_flag_best_effort", 1),
    ("BOUNDARY-LEGACY-SOURCE-012", "andromeda-abi/src/lib.rs", "game_ffxiv_player", 1),
    ("BOUNDARY-LEGACY-SOURCE-013", "andromeda-common/src/api.rs", "ffxiv", 5),
    ("BOUNDARY-LEGACY-SOURCE-014", "andromeda-common/src/api.rs", "ffxiv3_30", 2),
    ("BOUNDARY-LEGACY-SOURCE-015", "andromeda-common/src/api.rs", "ffxiv7_30h", 2),
    ("BOUNDARY-LEGACY-SOURCE-016", "andromeda-common/src/api.rs", "ffxiv_3_30_ver", 2),
    ("BOUNDARY-LEGACY-SOURCE-017", "andromeda-common/src/api.rs", "ffxiv_7_30h_ver", 2),
    ("BOUNDARY-LEGACY-SOURCE-018", "andromeda-common/src/api.rs", "ffxiv_dx11", 1),
    ("BOUNDARY-LEGACY-SOURCE-019", "andromeda-common/src/api.rs", "ffxivgameversion", 8),
    ("BOUNDARY-LEGACY-SOURCE-020", "andromeda-common/src/api/ffxiv/mod.rs", "ffxivapi", 1),
    ("BOUNDARY-LEGACY-SOURCE-021", "andromeda-common/src/api/ffxiv/mod.rs", "ffxivapi3_30", 1),
    ("BOUNDARY-LEGACY-SOURCE-022", "andromeda-common/src/api/ffxiv/mod.rs", "ffxivapi7_31", 1),
    ("BOUNDARY-LEGACY-SOURCE-023", "andromeda-common/src/api/game_versions.rs", "ffxiv_3_30_ver", 1),
    ("BOUNDARY-LEGACY-SOURCE-024", "andromeda-common/src/api/game_versions.rs", "ffxiv_7_30h_ver", 1),
    ("BOUNDARY-LEGACY-SOURCE-025", "andromeda-common/src/api/plugin_api.rs", "ffxiv", 3),
    ("BOUNDARY-LEGACY-SOURCE-026", "andromeda-common/src/api/plugin_api.rs", "ffxivapi7_31", 3),
    ("BOUNDARY-LEGACY-SOURCE-027", "andromeda-common/src/api/plugin_api.rs", "init_ffxiv_7_31", 1),
    ("BOUNDARY-LEGACY-SOURCE-028", "andromeda-common/src/config/startup_config.rs", "ffxiv", 2),
    ("BOUNDARY-LEGACY-SOURCE-029", "andromeda-common/src/games/mod.rs", "anffxivplayersnapshotv1", 6),
    ("BOUNDARY-LEGACY-SOURCE-030", "andromeda-common/src/games/mod.rs", "ffxiv", 2),
    ("BOUNDARY-LEGACY-SOURCE-031", "andromeda-common/src/games/mod.rs", "ffxiv_chat_source_url", 1),
    ("BOUNDARY-LEGACY-SOURCE-032", "andromeda-common/src/games/mod.rs", "ffxiv_dx11", 1),
    ("BOUNDARY-LEGACY-SOURCE-033", "andromeda-common/src/games/mod.rs", "ffxiv_exe", 9),
    ("BOUNDARY-LEGACY-SOURCE-034", "andromeda-common/src/games/mod.rs", "ffxiv_source_commit", 3),
    ("BOUNDARY-LEGACY-SOURCE-035", "andromeda-common/src/games/mod.rs", "ffxiv_source_profile", 29),
    ("BOUNDARY-LEGACY-SOURCE-036", "andromeda-common/src/games/mod.rs", "ffxiv_source_url", 1),
    ("BOUNDARY-LEGACY-SOURCE-037", "andromeda-common/src/games/mod.rs", "ffxivclientstructs", 4),
    ("BOUNDARY-LEGACY-SOURCE-038", "andromeda-common/src/games/mod.rs", "ffxivprovider", 13),
    ("BOUNDARY-LEGACY-SOURCE-039", "andromeda-common/src/games/mod.rs", "verified_ffxiv_builds", 2),
    ("BOUNDARY-LEGACY-SOURCE-040", "andromeda-entry/src/lib.rs", "ffxiv", 1),
    ("BOUNDARY-LEGACY-SOURCE-041", "andromeda-entry/src/util.rs", "ffxivgame", 1),
    ("BOUNDARY-LEGACY-SOURCE-042", "andromeda-lib/src/hooks/ffxiv_chat.rs", "ffxiv", 5),
    ("BOUNDARY-LEGACY-SOURCE-043", "andromeda-lib/src/hooks/mod.rs", "ffxiv_chat", 1),
    ("BOUNDARY-LEGACY-SOURCE-044", "andromeda-lib/src/lib.rs", "ffxiv", 3),
    ("BOUNDARY-LEGACY-SOURCE-045", "andromeda-lib/src/lib.rs", "ffxiv_chat", 1),
    ("BOUNDARY-LEGACY-SOURCE-046", "andromeda-lib/src/plugins/game_api.rs", "anffxivplayersnapshotv1", 11),
    ("BOUNDARY-LEGACY-SOURCE-047", "andromeda-lib/src/plugins/game_api.rs", "anffxivplayerv1", 5),
    ("BOUNDARY-LEGACY-SOURCE-048", "andromeda-lib/src/plugins/game_api.rs", "ffxiv", 8),
    ("BOUNDARY-LEGACY-SOURCE-049", "andromeda-lib/src/plugins/game_api.rs", "ffxiv_player_table", 2),
    ("BOUNDARY-LEGACY-SOURCE-050", "andromeda-lib/src/plugins/game_api.rs", "ffxiv_source_commit", 2),
    ("BOUNDARY-LEGACY-SOURCE-051", "andromeda-lib/src/plugins/game_api.rs", "ffxiv_source_profile", 2),
    ("BOUNDARY-LEGACY-SOURCE-052", "andromeda-lib/src/plugins/game_api.rs", "verified_ffxiv_builds", 2),
    ("BOUNDARY-LEGACY-SOURCE-056", "andromeda-lib/src/plugins/loader/tests.rs", "anffxivplayersnapshotv1", 10),
    ("BOUNDARY-LEGACY-SOURCE-057", "andromeda-lib/src/plugins/loader/tests.rs", "anffxivplayerv1", 2),
    ("BOUNDARY-LEGACY-SOURCE-058", "andromeda-lib/src/plugins/loader/tests.rs", "ffxiv", 4),
    ("BOUNDARY-LEGACY-SOURCE-059", "andromeda-lib/src/plugins/loader/tests.rs", "ffxiv_player_flag_best_effort", 1),
    ("BOUNDARY-LEGACY-SOURCE-060", "andromeda-lib/src/plugins/loader/tests.rs", "gated_ffxiv_table_exposes_typed_fixture_without_affecting_common_tables", 1),
    ("BOUNDARY-LEGACY-SOURCE-086", "andromeda-lib/src/plugins/game_api.rs", "ffxiv_dx11", 2),
    ("BOUNDARY-LEGACY-SOURCE-087", "andromeda-lib/src/plugins/game_api.rs", "ffxivadapter", 6),
    ("BOUNDARY-LEGACY-SOURCE-088", "andromeda-lib/src/plugins/game_api.rs", "ffxivfactory", 3),
    ("BOUNDARY-LEGACY-SOURCE-089", "andromeda-lib/src/plugins/game_api.rs", "ffxivinterfaceprovider", 3),
    ("BOUNDARY-LEGACY-SOURCE-061", "andromeda-sdk/src/game_ffxiv.rs", "anffxivplayersnapshotfn", 1),
    ("BOUNDARY-LEGACY-SOURCE-062", "andromeda-sdk/src/game_ffxiv.rs", "anffxivplayersnapshotv1", 21),
    ("BOUNDARY-LEGACY-SOURCE-063", "andromeda-sdk/src/game_ffxiv.rs", "anffxivplayerv1", 4),
    ("BOUNDARY-LEGACY-SOURCE-064", "andromeda-sdk/src/game_ffxiv.rs", "ffxivplayer", 2),
    ("BOUNDARY-LEGACY-SOURCE-065", "andromeda-sdk/src/host.rs", "anffxivplayerv1", 2),
    ("BOUNDARY-LEGACY-SOURCE-066", "andromeda-sdk/src/host.rs", "ffxiv", 1),
    ("BOUNDARY-LEGACY-SOURCE-067", "andromeda-sdk/src/host.rs", "ffxiv_player", 1),
    ("BOUNDARY-LEGACY-SOURCE-068", "andromeda-sdk/src/host.rs", "ffxivplayer", 3),
    ("BOUNDARY-LEGACY-SOURCE-069", "andromeda-sdk/src/host.rs", "game_ffxiv", 1),
    ("BOUNDARY-LEGACY-SOURCE-070", "andromeda-sdk/src/lib.rs", "ffxivplayer", 1),
    ("BOUNDARY-LEGACY-SOURCE-071", "andromeda-sdk/src/lib.rs", "game_ffxiv", 2),
    ("BOUNDARY-LEGACY-SOURCE-072", "andromeda-sdk/src/tests.rs", "anffxivplayersnapshotv1", 6),
    ("BOUNDARY-LEGACY-SOURCE-073", "andromeda-sdk/src/tests.rs", "anffxivplayerv1", 7),
    ("BOUNDARY-LEGACY-SOURCE-074", "andromeda-sdk/src/tests.rs", "extendedffxivtable", 4),
    ("BOUNDARY-LEGACY-SOURCE-075", "andromeda-sdk/src/tests.rs", "ffxiv", 3),
    ("BOUNDARY-LEGACY-SOURCE-076", "andromeda-sdk/src/tests.rs", "ffxiv_player", 4),
    ("BOUNDARY-LEGACY-SOURCE-077", "andromeda-sdk/src/tests.rs", "ffxiv_player_flag_best_effort", 2),
    ("BOUNDARY-LEGACY-SOURCE-078", "andromeda-sdk/src/tests.rs", "ffxiv_player_interface_can_be_unavailable_and_major_mismatch_fails", 1),
    ("BOUNDARY-LEGACY-SOURCE-079", "andromeda-sdk/src/tests.rs", "ffxiv_player_snapshot_is_normalized_and_failures_are_preserved", 1),
    ("BOUNDARY-LEGACY-SOURCE-080", "andromeda-sdk/src/tests.rs", "mock_ffxiv_available", 6),
    ("BOUNDARY-LEGACY-SOURCE-081", "andromeda-sdk/src/tests.rs", "mock_ffxiv_extended", 5),
    ("BOUNDARY-LEGACY-SOURCE-082", "andromeda-sdk/src/tests.rs", "mock_ffxiv_extended_table", 2),
    ("BOUNDARY-LEGACY-SOURCE-083", "andromeda-sdk/src/tests.rs", "mock_ffxiv_snapshot", 3),
    ("BOUNDARY-LEGACY-SOURCE-084", "andromeda-sdk/src/tests.rs", "mock_ffxiv_status", 6),
    ("BOUNDARY-LEGACY-SOURCE-085", "andromeda-sdk/src/tests.rs", "mock_ffxiv_table", 3),
  )
)

LEGACY_EDGE_ALLOWANCES: tuple[LegacyEdgeAllowance, ...] = (
  LegacyEdgeAllowance(
    "BOUNDARY-LEGACY-PAYLOAD-BOOTSTRAP",
    "andromeda-lib",
    "andromeda-entry",
    "runtime/bootstrap lane",
    "Phase 4.6",
    "remove the Rust dependency after the DLL loading boundary is neutral",
    False,
    True,
  ),
  LegacyEdgeAllowance(
    "BOUNDARY-LEGACY-RUNNER-PAYLOAD",
    "andromeda-runner",
    "andromeda-lib",
    "runtime/bootstrap lane",
    "Phase 4.6",
    "make the runner a dynamic DirectInput probe with no payload library edge",
    False,
    True,
  ),
)


@dataclass(frozen=True)
class WorkspacePackage:
  name: str
  directory: Path
  manifest: dict


@dataclass(frozen=True)
class Dependency:
  source: str
  target: str
  optional: bool
  default_enabled: bool
  manifest: Path


@dataclass(frozen=True)
class Finding:
  code: str
  message: str


def load_toml(path: Path) -> dict:
  if tomllib is None:
    raise RuntimeError("Python 3.11 or newer is required (tomllib is missing)")
  with path.open("rb") as stream:
    return tomllib.load(stream)


def _member_patterns(root: Path) -> list[str]:
  workspace = load_toml(root / "Cargo.toml").get("workspace", {})
  members = workspace.get("members", [])
  if isinstance(members, str):
    return [members]
  return [member for member in members if isinstance(member, str)]


def discover_workspace_packages(root: Path) -> tuple[WorkspacePackage, ...]:
  packages: list[WorkspacePackage] = []
  seen: set[Path] = set()
  for pattern in _member_patterns(root):
    matches = sorted(root.glob(pattern)) if any(char in pattern for char in "*?[") else [root / pattern]
    for directory in matches:
      directory = directory.resolve()
      manifest_path = directory / "Cargo.toml"
      try:
        parts = directory.relative_to(root.resolve()).parts
      except ValueError:
        parts = ()
      if directory in seen or any(part in EXCLUDED_DIR_NAMES for part in parts) or not manifest_path.is_file():
        continue
      manifest = load_toml(manifest_path)
      package = manifest.get("package", {})
      name = package.get("name")
      if not isinstance(name, str):
        continue
      packages.append(WorkspacePackage(name, directory, manifest))
      seen.add(directory)
  return tuple(packages)


def _walk_files(directory: Path) -> Iterator[Path]:
  if not directory.is_dir():
    return
  for current, directories, filenames in os.walk(directory):
    directories[:] = sorted(name for name in directories if name not in EXCLUDED_DIR_NAMES)
    for filename in sorted(filenames):
      path = Path(current) / filename
      if path.suffix.lower() in SOURCE_EXTENSIONS:
        yield path


def discover_source_files(root: Path, packages: Iterable[WorkspacePackage]) -> tuple[Path, ...]:
  roots = [package.directory for package in packages]
  roots.extend((root / "examples", root / "scripts"))
  files: set[Path] = set()
  for directory in roots:
    files.update(path.resolve() for path in _walk_files(directory))
  return tuple(sorted(files))


def physical_line_count(path: Path) -> int:
  return len(path.read_text(encoding="utf-8").splitlines())


def relative_path(root: Path, path: Path) -> str:
  return path.resolve().relative_to(root.resolve()).as_posix()


def mask_comments(text: str, suffix: str) -> str:
  """Mask comments while preserving strings, newlines, and source positions."""
  hash_comments = suffix in {".py", ".sh", ".bash", ".ps1", ".bat", ".cmd"}
  chars = list(text)
  state = "normal"
  quote = ""
  index = 0
  while index < len(chars):
    current = chars[index]
    following = chars[index + 1] if index + 1 < len(chars) else ""
    if state == "line":
      if current != "\n":
        chars[index] = " "
      else:
        state = "normal"
      index += 1
      continue
    if state == "block":
      if current == "*" and following == "/":
        chars[index] = chars[index + 1] = " "
        state = "normal"
        index += 2
      else:
        if current != "\n":
          chars[index] = " "
        index += 1
      continue
    if state == "string":
      if current == "\\":
        index += 2
      elif current == quote:
        state = "normal"
        index += 1
      else:
        index += 1
      continue
    if current in {"\"", "'"}:
      state = "string"
      quote = current
      index += 1
    elif current == "/" and following == "/":
      chars[index] = chars[index + 1] = " "
      state = "line"
      index += 2
    elif current == "/" and following == "*":
      chars[index] = chars[index + 1] = " "
      state = "block"
      index += 2
    elif hash_comments and current == "#":
      chars[index] = " "
      state = "line"
      index += 1
    else:
      index += 1
  return "".join(chars)


FFXIV_TOKEN = re.compile(r"(?i)(?<![A-Za-z0-9_])[A-Za-z_]*ffxiv[A-Za-z0-9_]*(?![A-Za-z0-9_])")


def source_tokens(path: Path) -> list[tuple[str, int, int]]:
  text = path.read_text(encoding="utf-8")
  masked = mask_comments(text, path.suffix.lower())
  tokens: list[tuple[str, int, int]] = []
  for match in FFXIV_TOKEN.finditer(masked):
    line = masked.count("\n", 0, match.start()) + 1
    column = match.start() - masked.rfind("\n", 0, match.start())
    tokens.append((match.group(0).lower(), line, column))
  return tokens


def generic_source_tokens(root: Path, packages: Iterable[WorkspacePackage]) -> dict[str, list[tuple[str, int, int]]]:
  package_by_path = {package.directory.resolve(): package.name for package in packages}
  result: dict[str, list[tuple[str, int, int]]] = {}
  for path in discover_source_files(root, packages):
    owner: str | None = None
    for directory, package_name in package_by_path.items():
      try:
        path.relative_to(directory)
      except ValueError:
        continue
      owner = package_name
      break
    package_directory = next((directory for directory, package_name in package_by_path.items() if package_name == owner and path.is_relative_to(directory)), None)
    is_runtime_composition = owner in RUNTIME_COMPOSITION_PACKAGE_NAMES and package_directory is not None and \
      path.relative_to(package_directory).as_posix() == "src/composition.rs"
    if owner is not None and not _is_concrete_game(owner) and not is_runtime_composition:
      result[relative_path(root, path)] = source_tokens(path)
  return result


DEPENDENCY_TABLE_NAMES = frozenset({"dependencies", "dev-dependencies", "build-dependencies"})


def _dependency_tables(value: object, prefix: str = "") -> Iterator[dict]:
  if not isinstance(value, dict):
    return
  for key, child in value.items():
    qualified = f"{prefix}.{key}" if prefix else str(key)
    if key in DEPENDENCY_TABLE_NAMES or any(str(key).endswith(f".{name}") for name in DEPENDENCY_TABLE_NAMES):
      if isinstance(child, dict):
        yield child
    elif isinstance(child, dict):
      yield from _dependency_tables(child, qualified)


def _feature_default_status(manifest: dict, alias: str, optional: bool) -> bool:
  if not optional:
    return True
  features = manifest.get("features", {})
  if not isinstance(features, dict):
    return False
  pending = list(features.get("default", [])) if isinstance(features.get("default", []), list) else []
  visited: set[str] = set()
  enabled = False
  while pending:
    feature = pending.pop()
    if not isinstance(feature, str) or feature in visited:
      continue
    visited.add(feature)
    if feature == alias or feature == f"dep:{alias}" or feature.startswith(f"{alias}/"):
      enabled = True
    if feature.startswith("dep:") or "/" in feature:
      continue
    values = features.get(feature, [])
    if isinstance(values, list):
      pending.extend(item for item in values if isinstance(item, str))
      if any(item == alias or item == f"dep:{alias}" or item.startswith(f"{alias}/") for item in values):
        enabled = True
  return enabled


def discover_dependencies(root: Path, packages: tuple[WorkspacePackage, ...]) -> tuple[Dependency, ...]:
  by_directory = {package.directory.resolve(): package.name for package in packages}
  workspace_manifest = load_toml(root / "Cargo.toml")
  workspace_dependencies = workspace_manifest.get("workspace", {}).get("dependencies", {})
  if not isinstance(workspace_dependencies, dict):
    workspace_dependencies = {}
  dependencies: list[Dependency] = []
  for package in packages:
    for table in _dependency_tables(package.manifest):
      for alias, spec in table.items():
        if isinstance(spec, str):
          local_spec: dict = {}
        elif isinstance(spec, dict):
          local_spec = dict(spec)
        else:
          continue
        inherited = local_spec.get("workspace") is True
        if inherited:
          inherited_spec = workspace_dependencies.get(alias, {})
          if isinstance(inherited_spec, str):
            inherited_spec = {}
          if isinstance(inherited_spec, dict):
            merged_spec = dict(inherited_spec)
            merged_spec.update({key: value for key, value in local_spec.items() if key != "workspace"})
            local_spec = merged_spec
        dependency_path = None
        if isinstance(local_spec.get("path"), str):
          base = root if inherited else package.directory
          dependency_path = (base / local_spec["path"]).resolve()
        target = local_spec.get("package") or (by_directory.get(dependency_path) if dependency_path else None) or alias
        if not isinstance(target, str):
          continue
        optional = bool(local_spec.get("optional", False))
        dependencies.append(Dependency(
          package.name,
          target,
          optional,
          _feature_default_status(package.manifest, alias, optional),
          package.directory / "Cargo.toml",
        ))
  return tuple(dependencies)


def _source_allowances() -> dict[tuple[str, str], LegacySourceAllowance]:
  return {(item.path, item.token.lower()): item for item in LEGACY_SOURCE_ALLOWANCES}


def check_size(root: Path, files: Iterable[Path]) -> list[Finding]:
  findings: list[Finding] = []
  for path in files:
    count = physical_line_count(path)
    if count > MAX_PHYSICAL_LINES:
      findings.append(Finding(
        "SIZE-2000",
        f"{relative_path(root, path)} has {count} physical lines (maximum {MAX_PHYSICAL_LINES}; comments, blanks, and tests count)",
      ))
  return findings


def check_source_boundaries(root: Path, packages: Iterable[WorkspacePackage]) -> tuple[list[Finding], list[LegacySourceAllowance]]:
  packages = tuple(packages)
  findings: list[Finding] = []
  remaining: list[LegacySourceAllowance] = []
  allowances = _source_allowances()
  observed: Counter[tuple[str, str]] = Counter()
  tokens_by_file = generic_source_tokens(root, packages)
  for path, tokens in tokens_by_file.items():
    for token, line, column in tokens:
      key = (path, token)
      observed[key] += 1
      allowance = allowances.get(key)
      if allowance is None:
        findings.append(Finding(
          "SOURCE-FFXIV-NEW",
          f"{path}:{line}:{column}: new FFXIV source token {token!r} in a generic crate",
        ))
  for key, allowance in allowances.items():
    actual = observed.get(key, 0)
    tracked_by_workspace_package = any((root / allowance.path).is_relative_to(package.directory) for package in packages)
    if actual:
      remaining.append(allowance)
    elif tracked_by_workspace_package:
      if (root / allowance.path).exists():
        message = f"{allowance.path}: frozen allowance {allowance.identifier} no longer matches token {allowance.token!r}; remove the allowance"
        code = "SOURCE-FFXIV-STALE"
      else:
        message = f"{allowance.path}: frozen allowance {allowance.identifier} points at a deleted/moved file; prune the allowance"
        code = "SOURCE-FFXIV-DELETED"
      findings.append(Finding(
        code,
        message,
      ))
    if 0 < actual < allowance.count:
      findings.append(Finding(
        "SOURCE-FFXIV-DECREASE",
        f"{allowance.path}: token {allowance.token!r} decreased from frozen count {allowance.count} to {actual}; prune/update allowance explicitly (ID {allowance.identifier})",
      ))
    if actual > allowance.count:
      path, token = key
      findings.append(Finding(
        "SOURCE-FFXIV-RATCHET",
        f"{path}: token {token!r} occurs {actual} times; allowance {allowance.count} (ID {allowance.identifier})",
      ))
  return findings, remaining


def _edge_allowance(source: str, target: str) -> LegacyEdgeAllowance | None:
  for allowance in LEGACY_EDGE_ALLOWANCES:
    if allowance.source == source and allowance.target == target:
      return allowance
  return None


def _is_concrete_game(name: str) -> bool:
  return name.startswith(CONCRETE_GAME_PREFIXES)


GENERIC_ALLOWED_INTERNAL_EDGES = {
  "andromeda-abi": frozenset(),
  "andromeda-sdk": frozenset({"andromeda-abi"}),
  "andromeda-common": frozenset({"andromeda-abi"}),
  "andromeda-entry": frozenset({"andromeda-common", "andromeda-abi"}),
  "andromeda-lib": frozenset({"andromeda-abi", "andromeda-common"}),
  "andromeda-runner": frozenset({"andromeda-common"}),
}


def check_dependencies(root: Path, packages: tuple[WorkspacePackage, ...]) -> tuple[list[Finding], list[LegacyEdgeAllowance]]:
  findings: list[Finding] = []
  remaining: list[LegacyEdgeAllowance] = []
  dependencies = discover_dependencies(root, packages)
  observed_edges = Counter((dependency.source, dependency.target) for dependency in dependencies)
  package_names = {package.name for package in packages}
  known_internal_names = package_names | set(GENERIC_ALLOWED_INTERNAL_EDGES)
  for dependency in dependencies:
    source, target = dependency.source, dependency.target
    allowance = _edge_allowance(source, target)
    if allowance is not None:
      remaining.append(allowance)
      if dependency.optional != allowance.optional or dependency.default_enabled != allowance.default_enabled:
        findings.append(Finding(
          "BOUNDARY-EDGE-RATCHET",
          f"{source} -> {target} in {relative_path(root, dependency.manifest)} changed optional/default state "
          f"to optional={dependency.optional}, default_enabled={dependency.default_enabled}; "
          f"frozen allowance is optional={allowance.optional}, default_enabled={allowance.default_enabled} "
          f"(ID {allowance.identifier})",
        ))
      continue
    forbidden = False
    reason = ""
    if not _is_concrete_game(source) and _is_concrete_game(target):
      if source == "andromeda-lib" and target.startswith("andromeda-adapter-") and dependency.optional and not dependency.default_enabled:
        continue  # The only planned exception: off-by-default runtime composition.
      forbidden = True
      reason = "generic crate may not depend on a concrete game crate except optional off-by-default runtime composition"
    elif source.startswith("andromeda-adapter-") and target in {"andromeda-lib", "andromeda-entry", "andromeda-sdk"}:
      forbidden = True
      reason = "adapter may not depend on runtime internals, bootstrap, or the base SDK"
    elif source == "andromeda-sdk" and target.endswith("-sdk") and target != "andromeda-sdk":
      forbidden = True
      reason = "base SDK may not depend on a game SDK"
    elif source in GENERIC_ALLOWED_INTERNAL_EDGES and target in known_internal_names and target not in GENERIC_ALLOWED_INTERNAL_EDGES[source]:
      forbidden = True
      reason = "generic dependency direction is reversed or outside the approved framework graph"
    if forbidden:
      findings.append(Finding(
        "BOUNDARY-EDGE-NEW",
        f"{source} -> {target} in {relative_path(root, dependency.manifest)}: {reason}; optional={dependency.optional}, default_enabled={dependency.default_enabled}",
      ))
  for allowance in LEGACY_EDGE_ALLOWANCES:
    count = observed_edges.get((allowance.source, allowance.target), 0)
    if count > 1:
      findings.append(Finding(
        "BOUNDARY-EDGE-RATCHET",
        f"{allowance.source} -> {allowance.target} appears {count} times; allowance is one edge (ID {allowance.identifier})",
      ))
    elif count == 0 and allowance.source in package_names and allowance.target in package_names:
      findings.append(Finding(
        "BOUNDARY-EDGE-STALE",
        f"{allowance.source} -> {allowance.target}: frozen allowance {allowance.identifier} no longer matches; remove the allowance",
      ))
  return findings, remaining


def report_legacy(allowances: Iterable[LegacySourceAllowance | LegacyEdgeAllowance]) -> None:
  for allowance in allowances:
    if isinstance(allowance, LegacySourceAllowance):
      location = f"{allowance.path} token={allowance.token} count={allowance.count}"
    else:
      location = f"{allowance.source} -> {allowance.target}"
    print(
      f"remaining ratchet {allowance.identifier}: {location}; owner={allowance.owner}; "
      f"remove by {allowance.milestone}; command={allowance.removal_command}",
      file=sys.stderr,
    )


def run(root: Path) -> int:
  packages = discover_workspace_packages(root)
  if not packages:
    print(f"architecture guard: no Cargo workspace member packages found under {root}", file=sys.stderr)
    return 2
  files = discover_source_files(root, packages)
  findings = check_size(root, files)
  source_findings, source_remaining = check_source_boundaries(root, packages)
  edge_findings, edge_remaining = check_dependencies(root, packages)
  findings.extend(source_findings)
  findings.extend(edge_findings)
  print(f"architecture guard: scanned {len(files)} maintained source files in {len(packages)} workspace crates")
  report_legacy([*source_remaining, *edge_remaining])
  if findings:
    for finding in findings:
      print(f"{finding.code}: {finding.message}", file=sys.stderr)
    print(f"architecture guard: FAILED ({len(findings)} finding(s))", file=sys.stderr)
    return 1
  print("architecture guard: PASS")
  return 0


class GuardSelfTests(unittest.TestCase):
  def _fixture(self, files: dict[str, str]) -> Path:
    directory = Path(tempfile.mkdtemp(prefix="andromeda-guard-"))
    (directory / "Cargo.toml").write_text('[workspace]\nmembers = ["crate"]\n', encoding="utf-8")
    for name, content in files.items():
      path = directory / name
      path.parent.mkdir(parents=True, exist_ok=True)
      path.write_text(content, encoding="utf-8")
    return directory

  def test_oversized_new_file_fails(self) -> None:
    root = self._fixture({
      "crate/Cargo.toml": "[package]\nname = 'fixture'\nversion = '0.1.0'\n",
      "crate/src/new.rs": "// fixture\n" * (MAX_PHYSICAL_LINES + 1),
    })
    self.assertEqual(run(root), 1)

  def test_first_party_vendor_file_is_not_excluded(self) -> None:
    root = self._fixture({
      "crate/Cargo.toml": "[package]\nname = 'fixture'\nversion = '0.1.0'\n",
      "crate/src/vendor/new.rs": "// generated-looking test fixture\n" * (MAX_PHYSICAL_LINES + 1),
    })
    self.assertEqual(run(root), 1)

  def test_dependency_and_source_violations_fail(self) -> None:
    root = self._fixture({
      "common/Cargo.toml": "[package]\nname = 'andromeda-common'\nversion = '0.1.0'\n[dependencies]\ngame = { path = '../game' }\n",
      "game/Cargo.toml": "[package]\nname = 'andromeda-ffxiv-sdk'\nversion = '0.1.0'\n",
      "common/src/lib.rs": "pub const FFXIV_NEW_SOURCE_REFERENCE: &str = \"ffxiv\";\n",
      "game/src/lib.rs": "pub fn game() {}\n",
    })
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["common", "game"]\n', encoding="utf-8")
    self.assertEqual(run(root), 1)

  def test_valid_temporary_fixture_passes(self) -> None:
    root = self._fixture({
      "crate/Cargo.toml": "[package]\nname = 'fixture'\nversion = '0.1.0'\n",
      "crate/src/lib.rs": "// comments and tests are included in the physical-line count\npub fn fixture() {}\n",
    })
    self.assertEqual(run(root), 0)

  def test_new_workspace_glob_member_is_discovered(self) -> None:
    root = self._fixture({
      "crates/new-core/Cargo.toml": "[package]\nname = 'new-core'\nversion = '0.1.0'\n",
      "crates/new-core/src/lib.rs": "pub const FFXIV_NEW_CORE_REFERENCE: &str = \"ffxiv\";\n",
    })
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/*"]\n', encoding="utf-8")
    self.assertEqual(run(root), 1)

  def test_only_optional_off_default_adapter_registration_is_allowed(self) -> None:
    root = self._fixture({
      "runtime/Cargo.toml": "[package]\nname = 'andromeda-lib'\nversion = '0.1.0'\n[features]\nffxiv = ['dep:adapter']\n[dependencies]\nadapter = { package = 'andromeda-adapter-fixture', path = '../adapter', optional = true }\n",
      "adapter/Cargo.toml": "[package]\nname = 'andromeda-adapter-fixture'\nversion = '0.1.0'\n",
      "runtime/src/lib.rs": "pub fn composition_root() {}\n",
      "adapter/src/lib.rs": "pub fn adapter() {}\n",
    })
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["runtime", "adapter"]\n', encoding="utf-8")
    self.assertEqual(run(root), 0)

  def test_runtime_composition_source_exception_is_path_scoped(self) -> None:
    root = self._fixture({
      "runtime/Cargo.toml": "[package]\nname = 'andromeda-lib'\nversion = '0.1.0'\n",
      "runtime/src/composition.rs": "use andromeda_ffxiv_adapter::register_ffxiv;\n",
    })
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["runtime"]\n', encoding="utf-8")
    self.assertEqual(run(root), 0)
    (root / "runtime/src/lib.rs").write_text("use andromeda_ffxiv_adapter::register_ffxiv;\n", encoding="utf-8")
    self.assertEqual(run(root), 1)

  def test_workspace_inherited_dev_and_build_game_edges_are_checked(self) -> None:
    root = self._fixture({
      "runtime/Cargo.toml": "[package]\nname = 'andromeda-common'\nversion = '0.1.0'\n[dev-dependencies]\ngame = { workspace = true }\n[target.'cfg(unix)'.build-dependencies]\naliased = { workspace = true }\n",
      "game/Cargo.toml": "[package]\nname = 'andromeda-adapter-fixture'\nversion = '0.1.0'\n",
      "runtime/src/lib.rs": "pub fn runtime() {}\n",
      "game/src/lib.rs": "pub fn game() {}\n",
    })
    (root / "Cargo.toml").write_text(
      "[workspace]\nmembers = ['runtime', 'game']\n[workspace.dependencies]\n"
      "game = { package = 'andromeda-adapter-fixture', version = '0.1.0' }\n"
      "aliased = { package = 'andromeda-adapter-fixture', version = '0.1.0' }\n",
      encoding="utf-8",
    )
    self.assertEqual(run(root), 1)

  def test_transitive_default_feature_activation_is_checked(self) -> None:
    root = self._fixture({
      "runtime/Cargo.toml": "[package]\nname = 'andromeda-lib'\nversion = '0.1.0'\n[features]\ndefault = ['game-default']\ngame-default = ['adapter/somefeature']\n[dependencies]\nadapter = { package = 'andromeda-adapter-fixture', version = '0.1.0', optional = true }\n",
      "runtime/src/lib.rs": "pub fn runtime() {}\n",
    })
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["runtime"]\n', encoding="utf-8")
    self.assertEqual(run(root), 1)

  def test_reverse_generic_edge_is_rejected(self) -> None:
    root = self._fixture({
      "common/Cargo.toml": "[package]\nname = 'andromeda-common'\nversion = '0.1.0'\n[dependencies]\nfuture = { package = 'andromeda-lib', version = '0.1.0' }\n",
      "common/src/lib.rs": "pub fn common() {}\n",
    })
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["common"]\n', encoding="utf-8")
    self.assertEqual(run(root), 1)

  def test_ratchet_decrease_and_deleted_allowance_fail(self) -> None:
    allowance = LegacySourceAllowance(
      "TEST-RATCHET", "crate/src/lib.rs", "ffxiv", 2, "test owner", "test milestone", "test command"
    )
    root = self._fixture({
      "crate/Cargo.toml": "[package]\nname = 'fixture'\nversion = '0.1.0'\n",
      "crate/src/lib.rs": 'const ONE: &str = "ffxiv";\n',
    })
    with patch.object(sys.modules[__name__], "LEGACY_SOURCE_ALLOWANCES", (allowance,)):
      self.assertEqual(run(root), 1)
      (root / "crate/src/lib.rs").unlink()
      self.assertEqual(run(root), 1)


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser(
    description="Check maintained first-party source files (exact extensions/roots are documented in this script's module help).",
    epilog="Roots: discovered Cargo workspace member directories, examples/, scripts/. "
           "Extensions: .rs .c .h .cc .cpp .cxx .hpp .py .sh .bash .ps1 .bat .cmd. "
           "Excluded directory names: .git target node_modules. Vendor/libmem/external-like names are scanned when under maintained roots.",
  )
  parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent, help="repository root")
  parser.add_argument("--self-test", action="store_true", help="run stdlib-only guard fixture tests")
  args = parser.parse_args(argv)
  if args.self_test:
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(GuardSelfTests)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    return 0 if result.wasSuccessful() else 1
  return run(args.root.resolve())


if __name__ == "__main__":
  raise SystemExit(main())
