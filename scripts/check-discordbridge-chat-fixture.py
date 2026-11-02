#!/usr/bin/env python3
"""Offline Windows-GNU/Wine evidence for the real DiscordBridge chat DLL fixture."""
from __future__ import annotations

import argparse
import hashlib
import json
import importlib.util
import os
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEST = (
    "plugins::loader::tests::chat_plugin_tests::"
    "real_discordbridge_chat_dll_consumes_owned_utf8_and_honors_session_boundaries"
)
MARKER = "DISCORDBRIDGE_CHAT_HOST_BODY_DONE"


def sha(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def artifacts(text: str) -> list[dict]:
    return [json.loads(line) for line in text.splitlines() if line.strip().startswith("{")]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--cargo-target", required=True, type=Path)
    parser.add_argument("--wine-prefix", required=True, type=Path)
    args = parser.parse_args()

    out = args.out.resolve()
    target_evidence = (ROOT / "target" / "discordbridge-chat-host").resolve()
    opencode_evidence = Path("/tmp/opencode").resolve()
    require(
        out.is_relative_to(target_evidence) or out.is_relative_to(opencode_evidence),
        "Evidence output must be a fresh run under ROOT/target/discordbridge-chat-host or /tmp/opencode"
    )
    require(not out.exists(), "Evidence output already exists; choose a fresh run and do not overwrite prior evidence")
    out.mkdir(parents=True, exist_ok=True)
    require(args.wine_prefix.is_dir(), "Reuse a prepared Wine prefix")
    require(not os.environ.get("RUSTFLAGS") and not os.environ.get("CARGO_ENCODED_RUSTFLAGS"), "Unexpected ambient Rust flags")

    overrides = {
        "CARGO_INCREMENTAL": "0",
        "CARGO_NET_OFFLINE": "true",
        "CARGO_BUILD_JOBS": "1",
        "CARGO_PROFILE_DEV_DEBUG": "0",
        "CARGO_PROFILE_TEST_DEBUG": "0",
        "CARGO_TARGET_DIR": str(args.cargo_target.resolve()),
        "WINEPREFIX": str(args.wine_prefix.resolve()),
        "WINEDEBUG": "-all",
        "TMPDIR": str((out / "tmp").resolve()),
    }
    Path(overrides["TMPDIR"]).mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, **overrides)

    spec = importlib.util.spec_from_file_location("native_runner", ROOT / "scripts/ffxiv-api-fixtures/run-event-native.py")
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    ledger: list[dict] = []

    def run(command: list[str], name: str, deadline: int = 90) -> str:
        try:
            return helper.run(command, name, deadline, env, out, ledger)
        except Exception as error:
            # helper.run has already persisted execution.json plus the
            # command's stdout/stderr before raising on a non-zero exit.
            (out / "failure.json").write_text(
                json.dumps({"status": "FAIL", "step": name, "error": str(error), "ledger": ledger}, indent=2) + "\n"
            )
            raise

    source_files = [
        ROOT / "Cargo.toml",
        ROOT / "Cargo.lock",
        ROOT / "rust-toolchain.toml",
        ROOT / ".cargo/config.toml",
        ROOT / "andromeda-lib/Cargo.toml",
        ROOT / "andromeda-lib/src/plugins/loader/chat_plugin_tests.rs",
        ROOT / "andromeda-lib/src/plugins/loader/tests.rs",
        ROOT / "andromeda-abi/src/chat.rs",
        ROOT / "andromeda-common/src/chat/mod.rs",
        ROOT / "andromeda-common/src/chat/ffi.rs",
        ROOT / "plugins/discordbridge/Cargo.toml",
        ROOT / "plugins/discordbridge/Cargo.lock",
        ROOT / "plugins/discordbridge/plugin/Cargo.toml",
        ROOT / "plugins/discordbridge/plugin/src/lib.rs",
        ROOT / "plugins/discordbridge/plugin/plugin.json",
        ROOT / "plugins/discordbridge/relay/Cargo.toml",
        ROOT / "plugins/discordbridge/relay/src/lib.rs",
        ROOT / "plugins/discordbridge/plugin/README.md",
        ROOT / "plugins/discordbridge/plugin/NOTICE.md",
        ROOT / "plugins/discordbridge/plugin/LICENSE-AGPL-3.0.txt",
        ROOT / "plugins/discordbridge/relay/NOTICE.md",
        ROOT / "plugins/discordbridge/relay/LICENSE-AGPL-3.0.txt",
        Path(__file__).resolve(),
    ]
    inputs_before = {str(path.relative_to(ROOT)): sha(path) for path in sorted(source_files)}
    (out / "inputs-before.json").write_text(json.dumps(inputs_before, indent=2) + "\n")

    plugin_build = run(
        [
            "cargo",
            "build",
            "--manifest-path",
            "plugins/discordbridge/plugin/Cargo.toml",
            "--features",
            "fixture",
            "--offline",
            "--locked",
            "--target",
            "x86_64-pc-windows-gnu",
            "--message-format=json",
        ],
        "discordbridge-plugin-build",
        450,
    )
    plugin_dlls = [
        Path(filename)
        for artifact in artifacts(plugin_build)
        if artifact.get("reason") == "compiler-artifact"
        and artifact.get("target", {}).get("name") == "andromeda_discordbridge"
        for filename in artifact.get("filenames", [])
        if filename.lower().endswith(".dll")
    ]
    require(len(plugin_dlls) == 1, "Expected exactly one independently built DiscordBridge fixture DLL")

    stage = out / "plugin"
    stage.mkdir(parents=True, exist_ok=True)
    staged_dll = stage / "andromeda_discordbridge.dll"
    staged_manifest = stage / "plugin.json"
    shutil.copy2(plugin_dlls[0], staged_dll)
    shutil.copy2(ROOT / "plugins/discordbridge/plugin/plugin.json", staged_manifest)
    stage_path = run(["winepath", "-w", str(stage)], "plugin-stage-path", 30).strip()
    require(stage_path, "Wine path conversion returned an empty staged plugin path")
    env["ANDROMEDA_DISCORDBRIDGE_CHAT_PLUGIN_DIR"] = stage_path
    (out / "environment.json").write_text(
        json.dumps(
            {
                "cwd": str(ROOT),
                "overrides": overrides,
                "derived": {"ANDROMEDA_DISCORDBRIDGE_CHAT_PLUGIN_DIR": stage_path},
                "offline": True,
                "preparedWinePrefix": str(args.wine_prefix.resolve()),
            },
            indent=2,
        )
        + "\n"
    )

    host_build = run(
        [
            "cargo",
            "test",
            "-p",
            "andromeda-lib",
            "--manifest-path",
            "Cargo.toml",
            "--lib",
            "--no-run",
            "--offline",
            "--locked",
            "--target",
            "x86_64-pc-windows-gnu",
            "--message-format=json",
        ],
        "chat-host-test-build",
        450,
    )
    test_binaries = [
        Path(artifact["executable"])
        for artifact in artifacts(host_build)
        if artifact.get("reason") == "compiler-artifact"
        and artifact.get("executable")
        and artifact.get("profile", {}).get("test")
    ]
    require(len(test_binaries) == 1, "Expected exactly one andromeda-lib test binary")
    test_binary = test_binaries[0]

    positive = run(["wine", str(test_binary), TEST, "--exact", "--nocapture", "--test-threads=1"], "chat-host-positive", 150)
    require("test result: ok. 1 passed; 0 failed;" in positive and MARKER in positive and "running 0 tests" not in positive,
            "DiscordBridge chat host body not established")

    negative = run(["wine", str(test_binary), TEST + "_absent", "--exact", "--nocapture", "--test-threads=1"],
                   "wrong-filter-zero-test", 30)
    require("running 0 tests" in negative and MARKER not in negative, "Wrong-filter zero-test control failed")

    inputs_after = {str(path.relative_to(ROOT)): sha(path) for path in sorted(source_files)}
    (out / "inputs-after.json").write_text(json.dumps(inputs_after, indent=2) + "\n")
    require(inputs_before == inputs_after, "Inputs changed during verification")

    result = {
        "status": "PASS",
        "realLoaderAndManifest": True,
        "independentlyCompiledPlugin": True,
        "jsonSinkPayloadAndExactUtf8": True,
        "independentCursorsShortRetryOverflowAndRevocation": True,
        "residentStopAndQuietPostStop": True,
        "zeroTestRejected": True,
        "inputsUnchanged": True,
        "sourceSha256": {str(path.relative_to(ROOT)): sha(path) for path in source_files},
        "outputSha256": {
            "pluginDll": sha(staged_dll),
            "stagedManifest": sha(staged_manifest),
            "testBinary": sha(test_binary),
            "positiveStdout": sha(out / "chat-host-positive.stdout"),
            "negativeStdout": sha(out / "wrong-filter-zero-test.stdout"),
        },
        "limitations": ["Prepared Wine execution, not native Windows or live game", "No deployment, unloading, or live FFXIV claim"],
    }
    (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    (out / "execution.json").write_text(json.dumps(ledger, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
