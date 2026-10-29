#!/usr/bin/env python3
"""Link actual selected wrappers to independent C callees and execute under Wine.

Requires an already emitted complete candidate crate. Does not emit bindings,
select production profiles, create a Cargo project, or touch game/config files.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
TEST = 'event_native::selected_native_calls_preserve_original_live_receivers'
MARKER = 'EVENT_NATIVE_BODY_DONE tick=3 agent=2 logout=2 invalid=0 base=48 replacement=observed null=none stale=blocked'


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def executed_body(text):
    return (MARKER in text and re.search(r'test result: ok\.\s+1 passed;\s+0 failed;', text) is not None
            and 'running 0 tests' not in text)


def prepare(rust, out):
    require((rust / 'Cargo.toml').is_file(), 'Requires the existing emitted candidate crate')
    require(rust.is_relative_to(ROOT / 'target'), 'Only generated candidates under target/ may be modified')
    native = rust / 'src/native'
    require(not (native / 'binding_metadata').exists(), 'Use a fresh candidate: fixture metadata is already present')
    source = ROOT / 'andromeda-ffxiv-api/src/native/generated/application/network/logout_callback_interface.rs'
    text = source.read_text()
    start = text.index('impl crate::native::application::network::LogoutCallbackInterface {')
    implementation = text[start:]
    require('pub unsafe fn on_logout_aaf5ef3508' in implementation and implementation.count('\nimpl ') == 0,
            'Shipping wrapper item changed; inspect rather than guessing an extraction')
    destination = rust / 'src/event_native_shipping_impl.rs'
    destination.write_text(implementation)
    metadata = ROOT / 'andromeda-ffxiv-api/src/native/binding_metadata'
    shutil.copytree(metadata, native / 'binding_metadata')
    module = native / 'mod.rs'
    module.write_text(module.read_text() + '\n#[cfg(test)]\npub mod binding_metadata;\n')
    lib = rust / 'src/lib.rs'
    lib.write_text(lib.read_text() + '\n#[cfg(all(test, target_os = "windows", target_arch = "x86_64"))]\n'
                   'mod event_native_shipping_impl;\n'
                   '#[cfg(all(test, target_os = "windows", target_arch = "x86_64"))]\n'
                   f'#[path = {json.dumps(str(HERE / "event_native.rs"))}]\nmod event_native;\n')
    (out / 'source-associations.json').write_text(json.dumps({
        'shippingWrapperSource': str(source), 'shippingWrapperSha256': digest(source),
        'compiledWrapperItem': str(destination), 'compiledItemSha256': digest(destination),
        'exactUnchangedImplItem': source.read_text()[start:] == destination.read_text(),
        'metadataFiles': {p.name: digest(p) for p in sorted(metadata.glob('*.rs'))},
        'claims': 'Actual selected emitted wrappers plus unchanged shipping OnLogout item; not a production profile'
    }, indent=2) + '\n')


def run(command, name, deadline, env, out, ledger):
    started = time.monotonic()
    timed_out = False
    with (out / (name + '.stdout')).open('w') as stdout, (out / (name + '.stderr')).open('w') as stderr:
        process = subprocess.Popen(command, cwd=ROOT, env=env, stdout=stdout, stderr=stderr, start_new_session=True)
        try:
            process.wait(timeout=max(0.01, deadline - 5))
        except subprocess.TimeoutExpired:
            timed_out = True
            try:
                os.killpg(process.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
        finally:
            # Also prevent descendants surviving their parent or a deadline.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait(timeout=5)
    record = {'name': name, 'command': command, 'cwd': str(ROOT), 'deadlineSeconds': deadline,
              'elapsedSeconds': time.monotonic() - started, 'exit': process.returncode, 'timedOut': timed_out}
    ledger.append(record)
    (out / 'execution.json').write_text(json.dumps(ledger, indent=2) + '\n')
    require(process.returncode == 0 and not timed_out, f'{name} failed; inspect {out / (name + ".stderr")}')
    return (out / (name + '.stdout')).read_text(errors='replace')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rust-root', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--cargo-target', type=Path, required=True)
    parser.add_argument('--wine-prefix', type=Path, required=True)
    args = parser.parse_args()
    rust = args.rust_root.resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    require(not (out / 'execution.json').exists(), 'This evidence run already exists; no automatic retry')
    require(args.wine_prefix.is_dir(), 'Reuse a prepared Wine prefix; do not initialize a new one here')
    prepare(rust, out)
    environment = {'CARGO_INCREMENTAL': '0', 'CARGO_NET_OFFLINE': 'true',
                   'CARGO_TARGET_DIR': str(args.cargo_target.resolve()), 'CARGO_BUILD_JOBS': '1',
                   'CARGO_PROFILE_TEST_DEBUG': '0', 'CARGO_PROFILE_DEV_DEBUG': '0',
                   'WINEPREFIX': str(args.wine_prefix.resolve()), 'WINEDEBUG': '-all',
                   'RUSTFLAGS': f'-Ztime-passes -L native={out}'}
    require(not os.environ.get('RUSTFLAGS') and not os.environ.get('CARGO_ENCODED_RUSTFLAGS'), 'Unexpected ambient Rust flags')
    env = dict(os.environ, **environment)
    (out / 'environment.json').write_text(json.dumps(environment, indent=2) + '\n')
    ledger = []
    files = list(rust.rglob('*.rs')) + list((ROOT / 'andromeda-native/src').rglob('*.rs'))
    files += [rust / 'Cargo.toml', rust / 'Cargo.lock', HERE / 'event_native.c', HERE / 'event_native.rs', Path(__file__).resolve()]
    before = {str(p): digest(p) for p in sorted(files)}
    (out / 'inputs-before.json').write_text(json.dumps(before, indent=2) + '\n')
    run(['x86_64-w64-mingw32-gcc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-c',
         str(HERE / 'event_native.c'), '-o', str(out / 'fixture.o')], 'c-compile', 30, env, out, ledger)
    run(['x86_64-w64-mingw32-ar', 'rcs', str(out / 'libffxiv_event_native.a'), str(out / 'fixture.o')], 'c-archive', 15, env, out, ledger)
    build = run(['cargo', 'test', '--manifest-path', str(rust / 'Cargo.toml'), '--lib', '--no-run',
                 '--target', 'x86_64-pc-windows-gnu', '--offline', '--locked', '--message-format=json'],
                'rust-build', 350, env, out, ledger)
    artifacts = [json.loads(line) for line in build.splitlines() if line.strip().startswith('{')]
    executables = [a['executable'] for a in artifacts if a.get('reason') == 'compiler-artifact' and a.get('executable') and a.get('profile', {}).get('test')]
    require(len(executables) == 1, 'Expected exactly one native test binary')
    binary = Path(executables[0])
    positive = run(['wine', str(binary), TEST, '--exact', '--nocapture', '--test-threads=1'], 'wine-positive', 90, env, out, ledger)
    require(executed_body(positive), 'Positive execution must include the exact body marker and one passed test')
    negative = run(['wine', str(binary), TEST + '_absent', '--exact', '--nocapture', '--test-threads=1'], 'wine-zero-test', 30, env, out, ledger)
    require('running 0 tests' in negative and not executed_body(negative), 'Wrong-filter control must be rejected as execution proof')
    after = {str(p): digest(p) for p in sorted(files)}
    (out / 'inputs-after.json').write_text(json.dumps(after, indent=2) + '\n')
    require(before == after, 'Inputs changed during native proof')
    result = {'status': 'PASS', 'bodyExecuted': True, 'zeroTestRejected': True, 'inputsUnchanged': True,
              'nativeTestBinary': str(binary), 'binarySha256': digest(binary),
              'cObjectSha256': digest(out / 'fixture.o'), 'archiveSha256': digest(out / 'libffxiv_event_native.a'),
              'lifetimePolicy': 'Fixture-owned synchronous native callbacks; no cross-callback receiver caching',
              'limitations': ['Wine, not native Windows or live FFXIV', 'No production object-lifetime oracle or new lifetime system',
                             'No installed producer detour or plugin event delivery', 'No full Framework-to-lobby bootstrap chain claim']}
    (out / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
