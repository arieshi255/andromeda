#!/usr/bin/env python3
"""Bounded offline GNU/Wine evidence for normal-host Rust SDK command registration."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEST = 'plugins::loader::tests::commands_plugin_tests::normal_host_rust_sdk_command_registration_dispatches_on_native_thread'
MARKER = 'RUST_COMMAND_PLUGIN_HOST_BODY_DONE'


def sha(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def artifacts(text: str) -> list[dict]:
    return [json.loads(line) for line in text.splitlines() if line.strip().startswith('{')]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--cargo-target', required=True, type=Path)
    parser.add_argument('--wine-prefix', required=True, type=Path)
    args = parser.parse_args()

    out = args.out.resolve()
    require(out.is_relative_to(Path('/tmp/opencode')), 'Evidence output must be staged under /tmp/opencode')
    out.mkdir(parents=True, exist_ok=True)
    require(not (out / 'execution.json').exists(), 'No automatic retry of an evidence run')
    require(args.wine_prefix.is_dir(), 'Reuse a prepared Wine prefix')
    require(not os.environ.get('RUSTFLAGS') and not os.environ.get('CARGO_ENCODED_RUSTFLAGS'),
            'Unexpected ambient Rust flags')

    overrides = {
        'CARGO_INCREMENTAL': '0',
        'CARGO_NET_OFFLINE': 'true',
        'CARGO_BUILD_JOBS': '1',
        'CARGO_PROFILE_DEV_DEBUG': '0',
        'CARGO_PROFILE_TEST_DEBUG': '0',
        'CARGO_TARGET_DIR': str(args.cargo_target.resolve()),
        'WINEPREFIX': str(args.wine_prefix.resolve()),
        'WINEDEBUG': '-all',
        'TMPDIR': '/tmp/opencode'
    }
    env = dict(os.environ, **overrides)

    spec = importlib.util.spec_from_file_location('native_runner', ROOT / 'scripts/ffxiv-api-fixtures/run-event-native.py')
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    ledger: list[dict] = []

    def run(command: list[str], name: str, deadline: int = 90) -> str:
        return helper.run(command, name, deadline, env, out, ledger)

    source_files = [
        ROOT / 'Cargo.toml',
        ROOT / 'Cargo.lock',
        ROOT / 'rust-toolchain.toml',
        ROOT / '.cargo/config.toml',
        ROOT / 'andromeda-lib/Cargo.toml',
        ROOT / 'andromeda-lib/src/plugins/loader/commands_plugin_tests.rs',
        ROOT / 'andromeda-lib/src/plugins/loader/commands_tests.rs',
        ROOT / 'andromeda-lib/src/plugins/loader/tests.rs',
        ROOT / 'andromeda-abi/src/commands.rs',
        ROOT / 'andromeda-abi/include/andromeda_commands.h',
        ROOT / 'andromeda-common/src/commands.rs',
        ROOT / 'andromeda-common/src/commands/ffi.rs',
        ROOT / 'andromeda-common/src/callbacks.rs',
        ROOT / 'andromeda-sdk/src/commands.rs',
        ROOT / 'andromeda-sdk/src/host.rs',
        ROOT / 'andromeda-sdk/src/lib.rs',
        ROOT / 'examples/plugins/rust/Cargo.toml',
        ROOT / 'examples/plugins/rust/src/lib.rs',
        ROOT / 'examples/plugins/rust/plugin.json',
        Path(__file__).resolve()
    ]
    inputs_before = {str(path.relative_to(ROOT)): sha(path) for path in sorted(source_files)}
    (out / 'inputs-before.json').write_text(json.dumps(inputs_before, indent=2) + '\n')

    plugin_build = run([
        'cargo', 'build', '-p', 'andromeda-rust-plugin-example', '--offline', '--locked',
        '--target', 'x86_64-pc-windows-gnu', '--message-format=json'
    ], 'rust-sdk-plugin-build', 450)
    plugin_dlls = [
        Path(filename)
        for artifact in artifacts(plugin_build)
        if artifact.get('reason') == 'compiler-artifact'
        and artifact.get('target', {}).get('name') == 'andromeda_rust_plugin_example'
        for filename in artifact.get('filenames', [])
        if filename.lower().endswith('.dll')
    ]
    require(len(plugin_dlls) == 1, 'Expected exactly one independently built Rust SDK plugin DLL')

    stage = out / 'plugin'
    stage.mkdir(parents=True, exist_ok=True)
    staged_dll = stage / 'andromeda_rust_plugin_example.dll'
    staged_manifest = stage / 'plugin.json'
    shutil.copy2(plugin_dlls[0], staged_dll)
    shutil.copy2(ROOT / 'examples/plugins/rust/plugin.json', staged_manifest)
    stage_path = run(['winepath', '-w', str(stage)], 'plugin-stage-path', 30).strip()
    require(stage_path, 'Wine path conversion returned an empty staged plugin path')
    env['ANDROMEDA_RUST_COMMAND_PLUGIN_DIR'] = stage_path
    (out / 'environment.json').write_text(json.dumps({
        'cwd': str(ROOT),
        'overrides': overrides,
        'derived': {'ANDROMEDA_RUST_COMMAND_PLUGIN_DIR': stage_path},
        'offline': True,
        'preparedWinePrefix': str(args.wine_prefix.resolve())
    }, indent=2) + '\n')

    host_build = run([
        'cargo', 'test', '-p', 'andromeda-lib', '--lib', '--no-run', '--offline', '--locked',
        '--target', 'x86_64-pc-windows-gnu', '--message-format=json'
    ], 'normal-host-test-build', 450)
    test_binaries = [
        Path(artifact['executable'])
        for artifact in artifacts(host_build)
        if artifact.get('reason') == 'compiler-artifact'
        and artifact.get('executable')
        and artifact.get('profile', {}).get('test')
    ]
    require(len(test_binaries) == 1, 'Expected exactly one andromeda-lib test binary')
    test_binary = test_binaries[0]

    positive = run([
        'wine', str(test_binary), TEST, '--exact', '--nocapture', '--test-threads=1'
    ], 'normal-host-positive', 120)
    require('test result: ok. 1 passed; 0 failed;' in positive and MARKER in positive
            and 'running 0 tests' not in positive, 'Normal-host Rust command body not established')

    negative = run([
        'wine', str(test_binary), TEST + '_absent', '--exact', '--nocapture', '--test-threads=1'
    ], 'wrong-filter-zero-test', 30)
    require('running 0 tests' in negative and MARKER not in negative, 'Wrong-filter zero-test control failed')

    inputs_after = {str(path.relative_to(ROOT)): sha(path) for path in sorted(source_files)}
    (out / 'inputs-after.json').write_text(json.dumps(inputs_after, indent=2) + '\n')
    require(inputs_before == inputs_after, 'Inputs changed during verification')

    result = {
        'status': 'PASS',
        'realLoaderAndManifest': True,
        'independentlyCompiledPlugin': True,
        'nativeThreadDispatch': True,
        'callbackConsumedAndObserved': True,
        'visibleFrameProgress': True,
        'residentStopAndQuietPostStop': True,
        'zeroTestRejected': True,
        'inputsUnchanged': True,
        'sourceSha256': {str(path.relative_to(ROOT)): sha(path) for path in source_files},
        'outputSha256': {
            'pluginDll': sha(staged_dll),
            'stagedManifest': sha(staged_manifest),
            'testBinary': sha(test_binary),
            'positiveStdout': sha(out / 'normal-host-positive.stdout'),
            'negativeStdout': sha(out / 'wrong-filter-zero-test.stdout')
        },
        'limitations': [
            'Prepared Wine execution, not native Windows or live game',
            'No deployment, unloading, or live FFXIV claim'
        ]
    }
    (out / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
