#!/usr/bin/env python3
"""Bounded offline GNU/Wine verification of the installed FFXIV chat hook."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEST = 'chat::integration_tests::real_installed_chat_hook_dispatches_c_consumer'
MARKER = 'CHAT_COMMANDS_NATIVE_BODY_DONE'


def sha(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--cargo-target', required=True, type=Path)
    parser.add_argument('--wine-prefix', required=True, type=Path)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    require(not (out / 'execution.json').exists(), 'No automatic retry of an evidence run')
    require(args.wine_prefix.is_dir(), 'Reuse a prepared Wine prefix')

    spec = importlib.util.spec_from_file_location('native_runner', ROOT / 'scripts/ffxiv-api-fixtures/run-event-native.py')
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    overrides = {
        'CARGO_INCREMENTAL': '0',
        'CARGO_NET_OFFLINE': 'true',
        'CARGO_BUILD_JOBS': '1',
        'CARGO_TARGET_DIR': str(args.cargo_target.resolve()),
        'CARGO_PROFILE_DEV_DEBUG': '0',
        'CARGO_PROFILE_TEST_DEBUG': '0',
        'WINEPREFIX': str(args.wine_prefix.resolve()),
        'WINEDEBUG': '-all',
    }
    env = dict(os.environ, **overrides)
    (out / 'environment.json').write_text(json.dumps(overrides, indent=2) + '\n')
    fixture = ROOT / 'scripts/ffxiv-api-fixtures/chat_producer.c'
    consumer = ROOT / 'scripts/ffxiv-api-fixtures/commands_client.c'
    recovered = ROOT / 'scripts/ffxiv-33/adapter_fixture.c'
    runner = ROOT / 'scripts/ffxiv-api-fixtures/run-event-native.py'
    files = []
    for directory in ('andromeda-adapter-ffxiv', 'andromeda-ffxiv-api', 'andromeda-common', 'andromeda-native'):
        files.extend(p for p in (ROOT / directory).rglob('*') if p.is_file() and p.suffix in ('.rs', '.h', '.toml', '.json'))
    files += [ROOT / 'Cargo.toml', ROOT / 'Cargo.lock', ROOT / 'rust-toolchain.toml', ROOT / '.cargo/config.toml',
              fixture, consumer, recovered, runner, Path(__file__).resolve()]
    before = {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)}
    (out / 'inputs-before.json').write_text(json.dumps(before, indent=2) + '\n')
    ledger = []
    helper.run([
        'x86_64-w64-mingw32-gcc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-shared', '-static-libgcc',
        '-I' + str(ROOT / 'andromeda-abi/include'), str(fixture), str(consumer), str(recovered), '-o', str(out / 'chat-producer.dll')
    ], 'fixture-build', 30, env, out, ledger)
    env['ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL'] = helper.run(
        ['winepath', '-w', str(out / 'chat-producer.dll')], 'fixture-path', 30, env, out, ledger
    ).strip()
    (out / 'environment.json').write_text(json.dumps({**overrides, 'ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL': env['ANDROMEDA_FFXIV_CHAT_PRODUCER_DLL']}, indent=2) + '\n')
    build = helper.run([
        'cargo', 'test', '-p', 'andromeda-adapter-ffxiv', '--lib', '--no-run', '--offline', '--locked',
        '--target', 'x86_64-pc-windows-gnu', '--message-format=json'
    ], 'rust-build', 450, env, out, ledger)
    artifacts = [json.loads(line) for line in build.splitlines() if line.startswith('{')]
    binaries = [a['executable'] for a in artifacts if a.get('reason') == 'compiler-artifact' and a.get('executable') and a.get('profile', {}).get('test')]
    require(len(binaries) == 1, 'Expected exactly one adapter test binary')
    binary = binaries[0]
    for family, test in [('pinned', TEST), ('recovered33', 'chat::integration_tests::recovered33_installed_chat_hook_dispatches_c_consumer')]:
        positive = helper.run(
            ['wine', binary, test, '--ignored', '--exact', '--nocapture', '--test-threads=1'],
            'chat-native-' + family, 90, env, out, ledger
        )
        require('test result: ok. 1 passed; 0 failed;' in positive and MARKER in positive and 'running 0 tests' not in positive,
                family + ': installed native chat body not established')
    tick = helper.run(
        ['wine', binary, 'events::recovered33::tests::installed_recovered_tick_preserves_byte_result_and_presence_epochs',
         '--ignored', '--exact', '--nocapture', '--test-threads=1'], 'recovered-tick', 90, env, out, ledger)
    require('test result: ok. 1 passed; 0 failed;' in tick and 'RECOVERED_33_TICK_BODY_DONE' in tick,
            'Recovered installed Framework body not established')
    negative = helper.run(
        ['wine', binary, TEST + '_absent', '--ignored', '--exact', '--nocapture'],
        'zero-test', 30, env, out, ledger
    )
    require('running 0 tests' in negative and MARKER not in negative, 'Zero-test control failed')
    after = {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)}
    (out / 'inputs-after.json').write_text(json.dumps(after, indent=2) + '\n')
    require(before == after, 'Inputs changed during verification')
    result = {
        'status': 'PASS',
        'installedNativeHookBody': True,
        'zeroTestRejected': True,
        'inputsUnchanged': True,
        'sourceSha256': {str(p.relative_to(ROOT)): sha(p) for p in (fixture, consumer, recovered, runner, Path(__file__).resolve())},
        'outputSha256': {'fixtureDll': sha(out / 'chat-producer.dll'), 'testBinary': sha(Path(binary))},
        'limits': ['Wine, not native Windows or live FFXIV', 'One independently compiled fixture DLL; both typed families in separate processes'],
    }
    (out / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
