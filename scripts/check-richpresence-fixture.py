#!/usr/bin/env python3
"""Build and execute the real Rich Presence Windows GNU DLL under Wine."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "scripts/ffxiv-api-fixtures/richpresence"
TARGET = "x86_64-pc-windows-gnu"
SCENARIOS = ("positive", "wrong-version", "absent", "revoked", "stale")
POSITIVE_KNOWN_MASK = 0x43FF


def sha(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def artifacts(text: str) -> list[dict]:
    return [json.loads(line) for line in text.splitlines() if line.strip().startswith("{")]


def source_files() -> list[Path]:
    roots = [
        ROOT / "andromeda-abi",
        ROOT / "andromeda-ffxiv-api",
        ROOT / "andromeda-sdk",
        ROOT / "plugins/richpresence/core",
        ROOT / "plugins/richpresence/game-data",
        ROOT / "plugins/richpresence/transport",
        ROOT / "plugins/richpresence/plugin",
    ]
    files = [
        ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "rust-toolchain.toml", ROOT / ".cargo/config.toml",
        ROOT / "plugins/richpresence/Cargo.toml", ROOT / "plugins/richpresence/Cargo.lock",
    ]
    suffixes = {".rs", ".h", ".toml", ".json", ".lock"}
    for root in roots:
        files.extend(path for path in root.rglob("*") if path.is_file() and path.suffix in suffixes and "target" not in path.parts)
    files.extend(FIXTURE.glob("*"))
    files.append(Path(__file__).resolve())
    return sorted(set(files))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--cargo-target", required=True, type=Path)
    parser.add_argument("--wine-prefix", required=True, type=Path)
    args = parser.parse_args()

    out = args.out.resolve()
    cargo_target = args.cargo_target.resolve()
    wine_prefix = args.wine_prefix.resolve()
    evidence_root = (ROOT / "target" / "richpresence-fixture").resolve()
    require(out.is_relative_to(evidence_root) or out.is_relative_to(Path("/tmp/opencode")),
            "Evidence output must be under ROOT/target/richpresence-fixture or /tmp/opencode")
    require(not out.exists(), "Evidence output already exists; choose a fresh run")
    require(wine_prefix.is_dir(), "Reuse a prepared Wine prefix")
    require(not os.environ.get("RUSTFLAGS") and not os.environ.get("CARGO_ENCODED_RUSTFLAGS"),
            "Unexpected ambient Rust flags")
    out.mkdir(parents=True)
    (out / "tmp").mkdir()
    (out / "appdata").mkdir()

    spec = importlib.util.spec_from_file_location("native_runner", ROOT / "scripts/ffxiv-api-fixtures/run-event-native.py")
    helper = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(helper)
    ledger: list[dict] = []
    overrides = {
        "CARGO_INCREMENTAL": "0",
        "CARGO_NET_OFFLINE": "true",
        "CARGO_BUILD_JOBS": "1",
        "CARGO_PROFILE_RELEASE_DEBUG": "0",
        "CARGO_TARGET_DIR": str(cargo_target),
        "WINEPREFIX": str(wine_prefix),
        "WINEDEBUG": "-all",
        "TMPDIR": str(out / "tmp"),
    }
    env = dict(os.environ, **overrides)

    def run(command: list[str], name: str, deadline: int = 90) -> str:
        return helper.run(command, name, deadline, env, out, ledger)

    files = source_files()
    before = {str(path.relative_to(ROOT)): sha(path) for path in files}
    (out / "inputs-before.json").write_text(json.dumps(before, indent=2) + "\n")

    build = run([
        "cargo", "build", "--manifest-path", "plugins/richpresence/Cargo.toml", "-p",
        "andromeda-richpresence-plugin", "--release", "--offline", "--locked", "--target", TARGET,
        "--message-format=json"
    ], "plugin-build", 600)
    dlls = [
        Path(filename) for artifact in artifacts(build)
        if artifact.get("reason") == "compiler-artifact"
        and artifact.get("target", {}).get("name") == "andromeda_richpresence"
        for filename in artifact.get("filenames", [])
        if filename.lower().endswith(".dll")
    ]
    require(len(dlls) == 1, "Expected exactly one production Rich Presence DLL artifact")
    built_dll = dlls[0].resolve()
    require(built_dll.name.lower() == "andromeda_richpresence.dll", "Unexpected Rich Presence DLL name")

    stage = out / "stage"
    stage.mkdir()
    staged_dll = stage / "andromeda_richpresence.dll"
    shutil.copy2(built_dll, staged_dll)
    appdata_win = run(["winepath", "-w", str(out / "appdata")], "appdata-path", 30).strip()
    dll_win = run(["winepath", "-w", str(staged_dll)], "dll-path", 30).strip()
    require(appdata_win and dll_win, "Wine path conversion returned an empty path")
    env["APPDATA"] = appdata_win
    env["LOCALAPPDATA"] = appdata_win
    (out / "environment.json").write_text(json.dumps({
        "cwd": str(ROOT),
        "target": TARGET,
        "offline": True,
        "preparedWinePrefix": str(wine_prefix),
        "overrides": overrides,
        "derived": {"APPDATA": appdata_win, "LOCALAPPDATA": appdata_win, "dll": dll_win},
        "consent": "left at plugin default false; no Discord transport is constructed",
    }, indent=2) + "\n")

    host = out / "richpresence-host.exe"
    run([
        "x86_64-w64-mingw32-gcc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-static-libgcc",
        "-I" + str(ROOT / "andromeda-abi/include"), "-I" + str(ROOT / "andromeda-ffxiv-api/include"),
        str(FIXTURE / "host.c"), "-o", str(host)
    ], "host-build", 45)

    outputs: dict[str, str] = {}
    for scenario in SCENARIOS:
        output = run(["wine", str(host), dll_win, scenario], "wine-" + scenario, 90)
        require("RICHPRESENCE_HOST_BODY_DONE" in output and "resident=1" in output,
                f"{scenario} did not execute the resident lifecycle body")
        require("RICHPRESENCE_CALLBACK_BODY_DONE" in output or scenario in ("wrong-version", "absent"),
                f"{scenario} did not execute its expected callback body")
        if scenario == "positive":
            require("start=0" in output and "frame=ok" in output and "snapshots=1" in output and
                    f"known=0x{POSITIVE_KNOWN_MASK:x}" in output and
                    "ui_queries=1" in output and "ui_valid=1" in output,
                    "positive fixture did not observe ABI 1.1 state and UI negotiation")
        if scenario == "wrong-version":
            require("start=-3" in output and "snapshots=0" in output, "wrong-version control failed")
        if scenario == "absent":
            require("start=-8" in output and "snapshots=0" in output, "absent-interface control failed")
        if scenario == "revoked":
            require("status=revoked" in output and "snapshots=1" in output, "revoked callback control failed")
        if scenario == "stale":
            require("age=6001" in output and "snapshots=1" in output, "stale snapshot body was not delivered")
        outputs[scenario] = output

    after = {str(path.relative_to(ROOT)): sha(path) for path in files}
    (out / "inputs-after.json").write_text(json.dumps(after, indent=2) + "\n")
    require(before == after, "Inputs changed during verification")
    result = {
        "status": "PASS",
        "target": TARGET,
        "productionExport": "andromeda_plugin_entry",
        "realDllLoad": True,
        "independentlyCompiledMingwHost": True,
        "positiveCallbackBody": True,
        "versionAbsentRevokedStaleControls": True,
        "residentAfterStop": True,
        "inputsUnchanged": True,
        "sourceSha256": before,
        "outputSha256": {
            "pluginDll": sha(staged_dll),
            "hostExe": sha(host),
            **{scenario + "Stdout": sha(out / ("wine-" + scenario + ".stdout")) for scenario in SCENARIOS},
        },
        "limitation": "Wine and a C host prove plugin lifecycle, ABI snapshot copying, policy input, and UI negotiation only; consent stayed off, so this fixture does not claim Discord RPC delivery or live FFXIV execution.",
    }
    (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    (out / "execution.json").write_text(json.dumps(ledger, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
