#!/usr/bin/env python3
"""Bounded offline GNU/Wine verification of the actual optional event producers."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TEST = 'events::integration_tests::real_hooks_acquire_receivers_on_tick_and_queue_copied_events'


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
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
    overrides = {'CARGO_INCREMENTAL': '0', 'CARGO_NET_OFFLINE': 'true', 'CARGO_BUILD_JOBS': '1',
                 'CARGO_TARGET_DIR': str(args.cargo_target.resolve()), 'CARGO_PROFILE_DEV_DEBUG': '0',
                 'CARGO_PROFILE_TEST_DEBUG': '0', 'WINEPREFIX': str(args.wine_prefix.resolve()), 'WINEDEBUG': '-all'}
    env = dict(os.environ, **overrides)
    (out / 'environment.json').write_text(json.dumps(overrides, indent=2) + '\n')
    files = []
    for directory in ('andromeda-adapter-ffxiv', 'andromeda-ffxiv-api', 'andromeda-common', 'andromeda-native'):
        files.extend(p for p in (ROOT / directory).rglob('*') if p.is_file() and p.suffix in ('.rs', '.h', '.toml', '.json'))
    files += [ROOT / 'Cargo.toml', ROOT / 'Cargo.lock', ROOT / 'rust-toolchain.toml', ROOT / '.cargo/config.toml',
              ROOT / 'scripts/ffxiv-api-fixtures/event_producer.c', ROOT / 'scripts/ffxiv-api-fixtures/framework_client.c', ROOT / 'scripts/ffxiv-api-fixtures/interception_client.c', ROOT / 'scripts/ffxiv-api-fixtures/object_lifecycle_client.c', ROOT / 'scripts/ffxiv-api-fixtures/agent_lifecycle_client.c', ROOT / 'scripts/ffxiv-api-fixtures/addon_lifecycle_producer.c', ROOT / 'scripts/ffxiv-api-fixtures/addon_lifecycle_client.c', Path(__file__).resolve(),
              ROOT / 'scripts/ffxiv-api-fixtures/run-event-native.py']
    files += [ROOT/'scripts/ffxiv-api-fixtures/addon_initialization_source.c',ROOT/'scripts/ffxiv-api-fixtures/addon_initialization_client.c']
    before = {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)}
    (out / 'inputs-before.json').write_text(json.dumps(before, indent=2) + '\n')
    ledger = []
    helper.run(['x86_64-w64-mingw32-gcc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-shared', '-static-libgcc',
                '-I'+str(ROOT/'andromeda-abi/include'), '-I'+str(ROOT/'andromeda-ffxiv-api/include'), str(ROOT / 'scripts/ffxiv-api-fixtures/event_producer.c'), str(ROOT / 'scripts/ffxiv-api-fixtures/framework_client.c'), str(ROOT / 'scripts/ffxiv-api-fixtures/interception_client.c'), str(ROOT / 'scripts/ffxiv-api-fixtures/object_lifecycle_client.c'), str(ROOT / 'scripts/ffxiv-api-fixtures/agent_lifecycle_client.c'), str(ROOT / 'scripts/ffxiv-api-fixtures/addon_lifecycle_producer.c'), str(ROOT / 'scripts/ffxiv-api-fixtures/addon_lifecycle_client.c'),str(ROOT/'scripts/ffxiv-api-fixtures/addon_initialization_source.c'),str(ROOT/'scripts/ffxiv-api-fixtures/addon_initialization_client.c'), '-o', str(out / 'event-producer.dll')],
                'fixture-build', 30, env, out, ledger)
    # Wine path conversion is local; no new prefix or live launcher is involved.
    env['ANDROMEDA_EVENT_PRODUCER_DLL'] = helper.run(['winepath', '-w', str(out / 'event-producer.dll')],
                                                  'fixture-path', 30, env, out, ledger).strip()
    (out / 'environment.json').write_text(json.dumps({**overrides, 'ANDROMEDA_EVENT_PRODUCER_DLL': env['ANDROMEDA_EVENT_PRODUCER_DLL']}, indent=2) + '\n')
    build = helper.run(['cargo', 'test', '-p', 'andromeda-adapter-ffxiv', '--lib', '--no-run', '--offline', '--locked',
                        '--target', 'x86_64-pc-windows-gnu', '--message-format=json'], 'rust-build', 450, env, out, ledger)
    artifacts = [json.loads(line) for line in build.splitlines() if line.startswith('{')]
    binaries = [a['executable'] for a in artifacts if a.get('reason') == 'compiler-artifact' and a.get('executable') and a.get('profile', {}).get('test')]
    require(len(binaries) == 1, 'Expected exactly one adapter test binary')
    binary = binaries[0]
    # Keep this gate scoped to the producer. Delivery has its own driver and
    # adding delivery tests must not silently change the accepted body count.
    for module, count in [('dispatch', 2), ('stream', 4)]:
        units = helper.run(['wine', binary, 'events::' + module + '::tests::', '--nocapture', '--test-threads=1'],
                           'producer-' + module, 90, env, out, ledger)
        require(f'test result: ok. {count} passed; 0 failed;' in units, 'Producer unit bodies not established: ' + module)
        if module == 'dispatch':
            require('EVENT_PRODUCER_DISPATCH_BODY_DONE' in units, 'Producer dispatch body absent')
    native = helper.run(['wine', binary, TEST, '--ignored', '--exact', '--nocapture', '--test-threads=1'], 'producer-native', 90, env, out, ledger)
    require('test result: ok. 1 passed; 0 failed;' in native and 'EVENT_PRODUCER_NATIVE_BODY_DONE' in native and 'running 0 tests' not in native,
            'Installed native producer body not established')
    negative = helper.run(['wine', binary, TEST + '_absent', '--ignored', '--exact', '--nocapture'], 'zero-test', 30, env, out, ledger)
    require('running 0 tests' in negative and 'EVENT_PRODUCER_NATIVE_BODY_DONE' not in negative, 'Zero-test control failed')
    after = {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)}
    (out / 'inputs-after.json').write_text(json.dumps(after, indent=2) + '\n')
    require(before == after, 'Inputs changed during verification')
    report = {'status': 'PASS', 'unitBodies': 6, 'installedNativeHookBody': True, 'zeroTestRejected': True,
              'inputsUnchanged': True, 'binarySha256': sha(Path(binary)), 'fixtureSha256': sha(out / 'event-producer.dll'),
              'limits': ['Wine, not live FFXIV/native Windows', 'This gate covers producers/ingress; use check-ffxiv-event-delivery.py for plugin delivery']}
    (out / 'result.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))


if __name__ == '__main__':
    main()
