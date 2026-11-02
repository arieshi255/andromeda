#!/usr/bin/env python3
"""Verify the pinned, minimally patched Sokol supplier snapshot.

The supplier is intentionally outside the Cargo workspace.  This guard checks
the reviewed inventory and hashes, the single build-script patch scope, and the
fact that only the Windows runner depends on the vendored package.  An optional
upstream checkout argument additionally verifies the pinned Git commit and
that its tracked files are clean.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Iterable

try:
  import tomllib
except ModuleNotFoundError:  # pragma: no cover - CI uses Python 3.11+.
  tomllib = None  # type: ignore[assignment]


EXPECTED_REPOSITORY = "https://github.com/floooh/sokol-rust.git"
EXPECTED_REVISION = "b7c2bb487ee250d90d3adcdf21665595b918fd1e"
LOCAL_METADATA = {"PROVENANCE.json", "patches/build-script.patch"}

EXPECTED_PATCH_ADDED = {
  "",
  "    let is_windows_target = split.contains(&\"windows\");",
  "    let is_macos_target = split.contains(&\"darwin\");",
  "    let is_linux_target = split.contains(&\"linux\");",
  "    } else if is_windows_target {",
  "    } else if is_macos_target {",
  "    } else if is_linux_target {",
  "                println!(\"cargo:rustc-link-lib=dylib=gdi32\");",
  "                println!(\"cargo:rustc-link-lib=dylib=ole32\");",
  "                println!(\"cargo:rustc-link-lib=dylib=kernel32\");",
  "                println!(\"cargo:rustc-link-lib=dylib=user32\");",
  "                println!(\"cargo:rustc-link-lib=dylib=shell32\");",
  "                    println!(\"cargo:rustc-link-lib=dylib=d3d11\");",
  "                    println!(\"cargo:rustc-link-lib=dylib=dxgi\");",
}
EXPECTED_PATCH_REMOVED = {
  "    } else if cfg!(target_os = \"windows\") && is_msvc {",
  "    } else if cfg!(target_os = \"macos\") {",
  "    } else if cfg!(target_os = \"linux\") {",
  "                println!(\"cargo:rustc-link-lib=static=gdi32\");",
  "                println!(\"cargo:rustc-link-lib=static=ole32\");",
  "                println!(\"cargo:rustc-link-lib=static=kernel32\");",
  "                println!(\"cargo:rustc-link-lib=static=user32\");",
  "                    println!(\"cargo:rustc-link-lib=static=d3d11\");",
  "                    println!(\"cargo:rustc-link-lib=static=dxgi\");",
}


def sha256(path: Path) -> str:
  digest = hashlib.sha256()
  with path.open("rb") as stream:
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
      digest.update(chunk)
  return digest.hexdigest()


def load_toml(path: Path) -> dict:
  if tomllib is None:
    raise RuntimeError("Python 3.11 or newer is required (tomllib is missing)")
  with path.open("rb") as stream:
    return tomllib.load(stream)


def files_below(root: Path) -> list[str]:
  return sorted(path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file())


def supplier_files(root: Path) -> list[str]:
  return [path for path in files_below(root) if path not in LOCAL_METADATA]


def dependency_entries(manifest: dict) -> Iterable[tuple[str, object]]:
  for table_name in ("dependencies", "dev-dependencies", "build-dependencies"):
    table = manifest.get(table_name, {})
    if isinstance(table, dict):
      yield from table.items()
  targets = manifest.get("target", {})
  if isinstance(targets, dict):
    for target in targets.values():
      if not isinstance(target, dict):
        continue
      for table_name in ("dependencies", "dev-dependencies", "build-dependencies"):
        table = target.get(table_name, {})
        if isinstance(table, dict):
          yield from table.items()


def dependency_target(alias: str, spec: object) -> str:
  if isinstance(spec, dict) and isinstance(spec.get("package"), str):
    return spec["package"]
  return alias


def workspace_manifests(root: Path) -> list[tuple[str, Path, dict]]:
  workspace = load_toml(root / "Cargo.toml").get("workspace", {})
  packages: list[tuple[str, Path, dict]] = []
  for pattern in workspace.get("members", []):
    matches = sorted(root.glob(pattern)) if any(char in pattern for char in "*?[") else [root / pattern]
    for directory in matches:
      manifest_path = directory / "Cargo.toml"
      if not manifest_path.is_file():
        continue
      manifest = load_toml(manifest_path)
      package = manifest.get("package", {})
      name = package.get("name") if isinstance(package, dict) else None
      if isinstance(name, str):
        packages.append((name, manifest_path, manifest))
  return packages


def verify_runner_dependency(root: Path) -> list[str]:
  findings: list[str] = []
  root_manifest = load_toml(root / "Cargo.toml")
  excludes = root_manifest.get("workspace", {}).get("exclude", [])
  if excludes != ["third_party/sokol-rust", "plugins/discordbridge"]:
    findings.append(
      "workspace exclude must be exactly ['third_party/sokol-rust', 'plugins/discordbridge'], "
      f"got {excludes!r}"
    )

  packages = workspace_manifests(root)
  sokol_users: list[str] = []
  for name, manifest_path, manifest in packages:
    for alias, spec in dependency_entries(manifest):
      if dependency_target(alias, spec) == "sokol":
        sokol_users.append(name)
  if sokol_users != ["andromeda-runner"]:
    findings.append(f"sokol dependency must be runner-only, got {sokol_users!r}")

  runner = next((manifest for name, _, manifest in packages if name == "andromeda-runner"), None)
  if runner is None:
    findings.append("andromeda-runner manifest was not discovered")
  else:
    windows = runner.get("target", {}).get("cfg(windows)", {})
    dependencies = windows.get("dependencies", {}) if isinstance(windows, dict) else {}
    sokol = dependencies.get("sokol") if isinstance(dependencies, dict) else None
    if not isinstance(sokol, dict) or sokol.get("path") != "../third_party/sokol-rust":
      findings.append("runner's cfg(windows) sokol dependency must use ../third_party/sokol-rust")
    top_level = runner.get("dependencies", {})
    if isinstance(top_level, dict) and "sokol" in top_level:
      findings.append("runner's sokol dependency must not be unconditional")

  lock = root / "Cargo.lock"
  if not lock.is_file():
    findings.append("tracked Cargo.lock is missing")
  else:
    lock_packages = load_toml(lock).get("package", [])
    runner_lock = next((item for item in lock_packages if item.get("name") == "andromeda-runner"), None)
    if not isinstance(runner_lock, dict) or "sokol" not in runner_lock.get("dependencies", []):
      findings.append("Cargo.lock does not record sokol under andromeda-runner")
    other_lock_users = [
      item.get("name") for item in lock_packages
      if isinstance(item, dict) and item.get("name") != "andromeda-runner" and "sokol" in item.get("dependencies", [])
    ]
    if other_lock_users:
      findings.append(f"Cargo.lock records non-runner sokol users: {other_lock_users!r}")
  return findings


def verify_patch_scope(vendor: Path, metadata: dict) -> list[str]:
  findings: list[str] = []
  patch_path = vendor / "patches/build-script.patch"
  if not patch_path.is_file():
    return ["patches/build-script.patch is missing"]
  if sha256(patch_path) != metadata.get("patch_sha256"):
    findings.append("build-script.patch hash does not match provenance metadata")
  lines = patch_path.read_text(encoding="utf-8").splitlines()
  headers = [line for line in lines if line.startswith(("--- ", "+++ "))]
  if len(headers) != 2 or not headers[0].startswith("--- a/build.rs") or not headers[1].startswith("+++ b/build.rs"):
    findings.append("build-script.patch must modify only a/build.rs to b/build.rs")
  added = {line[1:] for line in lines if line.startswith("+") and not line.startswith("+++")}
  removed = {line[1:] for line in lines if line.startswith("-") and not line.startswith("---")}
  if added != EXPECTED_PATCH_ADDED:
    findings.append(f"build-script.patch added-line scope changed: {sorted(added)!r}")
  if removed != EXPECTED_PATCH_REMOVED:
    findings.append(f"build-script.patch removed-line scope changed: {sorted(removed)!r}")
  return findings


def verify_upstream(upstream: Path, metadata: dict) -> list[str]:
  findings: list[str] = []
  try:
    revision = subprocess.check_output(["git", "-C", str(upstream), "rev-parse", "HEAD"], text=True).strip()
  except (OSError, subprocess.CalledProcessError) as error:
    return [f"unable to read upstream Git HEAD: {error}"]
  if revision != EXPECTED_REVISION:
    findings.append(f"upstream HEAD is {revision}, expected {EXPECTED_REVISION}")
  status = subprocess.run(
    ["git", "-C", str(upstream), "status", "--porcelain", "--untracked-files=no"],
    check=False,
    capture_output=True,
    text=True,
  )
  if status.stdout.strip():
    findings.append("upstream checkout has tracked source changes")
  for relative, expected in metadata["supplier_files"].items():
    path = upstream / relative
    if not path.is_file() or sha256(path) != expected:
      findings.append(f"upstream supplier file differs from recorded original: {relative}")
  return findings


def verify_vendor(vendor: Path, root: Path, upstream: Path | None = None) -> list[str]:
  findings: list[str] = []
  provenance_path = vendor / "PROVENANCE.json"
  if not provenance_path.is_file():
    return ["PROVENANCE.json is missing"]
  metadata = json.loads(provenance_path.read_text(encoding="utf-8"))
  if metadata.get("upstream_repository") != EXPECTED_REPOSITORY:
    findings.append("upstream repository provenance is incorrect")
  if metadata.get("upstream_revision") != EXPECTED_REVISION:
    findings.append("upstream revision provenance is incorrect")
  expected = metadata.get("supplier_files", {})
  actual = supplier_files(vendor)
  if sorted(expected) != actual:
    findings.append("supplier inventory differs from provenance metadata")
  for relative, original_hash in expected.items():
    path = vendor / relative
    if not path.is_file():
      findings.append(f"supplier file is missing: {relative}")
      continue
    expected_hash = metadata.get("patched_files", {}).get(relative, original_hash)
    if sha256(path) != expected_hash:
      findings.append(f"supplier file hash differs from provenance metadata: {relative}")
  if metadata.get("patched_files", {}).keys() != {"build.rs"}:
    findings.append("only build.rs may be patched in supplier metadata")
  findings.extend(verify_patch_scope(vendor, metadata))
  findings.extend(verify_runner_dependency(root))
  if upstream is not None:
    findings.extend(verify_upstream(upstream, metadata))
  return findings


def self_test(root: Path, vendor: Path) -> int:
  positive = verify_vendor(vendor, root)
  if positive:
    for finding in positive:
      print(finding, file=sys.stderr)
    return 1
  with tempfile.TemporaryDirectory(prefix="sokol-source-guard-") as directory:
    copied = Path(directory) / "sokol-rust"
    shutil.copytree(vendor, copied)
    changed = copied / "src/lib.rs"
    changed.write_text(changed.read_text(encoding="utf-8") + "\n/* guard negative fixture */\n", encoding="utf-8")
    negative = verify_vendor(copied, root)
    if not any("src/lib.rs" in finding for finding in negative):
      print("negative changed-source fixture unexpectedly passed", file=sys.stderr)
      return 1
  print("sokol source: PASS (positive provenance and temporary changed-source rejection)")
  return 0


def main(argv: list[str] | None = None) -> int:
  parser = argparse.ArgumentParser()
  parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
  parser.add_argument("--vendor", type=Path)
  parser.add_argument("--upstream-root", type=Path)
  parser.add_argument("--self-test", action="store_true")
  args = parser.parse_args(argv)
  root = args.root.resolve()
  vendor = (args.vendor or root / "third_party/sokol-rust").resolve()
  if args.self_test:
    return self_test(root, vendor)
  findings = verify_vendor(vendor, root, args.upstream_root.resolve() if args.upstream_root else None)
  if findings:
    for finding in findings:
      print(f"sokol source: FAIL: {finding}", file=sys.stderr)
    return 1
  print("sokol source: PASS (pinned supplier inventory, patch scope, provenance, and runner-only dependency)")
  return 0


if __name__ == "__main__":
  raise SystemExit(main())
