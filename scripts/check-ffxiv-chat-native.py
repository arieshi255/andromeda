#!/usr/bin/env python3
"""Bounded candidate-only PrintMessage ABI proof under Windows GNU/Wine."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
HERE = ROOT / 'scripts' / 'ffxiv-api-fixtures'
TEST = 'chat_native::selected_print_message_wrapper_and_typed_hook_preserve_raw_abi'
MARKER = 'CHAT_NATIVE_BODY_DONE calls=2 log_info=0xf3a5 timestamp=-74565 silent=0,1 distinct_pointers=true return=0xc0de1234 hook_original=true'


def sha(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def run(command: list[str], name: str, deadline: int, env: dict[str, str], out: Path, ledger: list[dict]) -> str:
    started = time.monotonic()
    timed_out = False
    with (out / (name + '.stdout')).open('w') as stdout, (out / (name + '.stderr')).open('w') as stderr:
        process = subprocess.Popen(command, cwd=ROOT, env=env, stdout=stdout, stderr=stderr,
                                   start_new_session=True)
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


def hash_tree(root: Path) -> dict[str, str]:
    return {str(path.relative_to(root)): sha(path) for path in sorted(root.rglob('*')) if path.is_file()}


def validate_candidate(source: Path) -> None:
    require((source / 'Cargo.toml').is_file(), 'Requires the emitted candidate Cargo crate')
    specs = json.loads((source.parent / 'candidate-specs.json').read_text())
    require(len(specs) == 1, 'Candidate selection must contain exactly PrintMessage')
    spec = specs[0]
    require(spec['id'].endswith('RaptureLogModule.PrintMessage(FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Boolean)~System.UInt32'),
            'Candidate is not the exact PrintMessage source ID')
    abi = spec['abi']
    require((abi['convention'], abi['receiver'], abi['hiddenReturn']) == ('win64', 'first-argument', 'none'),
            'Candidate ABI route is not receiver-first Win64')
    require([argument['width'] for argument in abi['arguments']] == [16, 8, 8, 32, 8],
            'Candidate argument carriers are not LogInfo-u16/pointer/pointer/i32/bool')
    require(abi['result']['width'] == 32, 'Candidate result carrier is not u32')
    metadata = (source / 'src' / 'native' / 'candidate_metadata.rs').read_text()
    hooks = (source / 'src' / 'native' / 'candidate_hooks.rs').read_text()
    require('ValueCarrier::Integer(16)' in metadata and 'CANDIDATE_ENTRIES' in metadata,
            'Selected candidate metadata lacks the witnessed two-byte carrier')
    require('pub type Binding_bbac454dc957Fn = unsafe extern "win64" fn' in hooks,
            'Selected candidate typed hook association is absent')
    generated = (source / 'src' / 'native' / 'client' / 'ui' / 'misc' / 'rapture_log_module.rs').read_text()
    require('pub unsafe fn print_message_bbac454dc9' in generated and 'log_info: crate::native::client::ui::misc::LogInfo' in generated,
            'Selected generated wrapper is absent or has changed')
    require('timestamp: i32' in generated and 'silent: u8' in generated, 'Typed wrapper carriers changed')
    require('pub struct LogInfo' in generated and 'pub value: u16' in generated, 'Generated LogInfo value is not u16')


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rust-root', type=Path, default=ROOT / 'target' / 'discordbridge-generator' / 'chat' / 'rust')
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--cargo-target', required=True, type=Path)
    parser.add_argument('--wine-prefix', required=True, type=Path)
    args = parser.parse_args()
    source = args.rust_root.resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    require(not (out / 'execution.json').exists(), 'No automatic retry of an evidence run')
    require(args.wine_prefix.is_dir(), 'Reuse a prepared Wine prefix; do not initialize one here')
    validate_candidate(source)

    scratch = out / 'rust'
    require(not scratch.exists(), 'Fixture scratch already exists; use a fresh evidence output')
    shutil.copytree(source, scratch)
    lib = scratch / 'src' / 'lib.rs'
    lib.write_text(lib.read_text() + '\n#[cfg(all(test, target_arch = "x86_64", target_os = "windows"))]\n'
                   f'#[path = {json.dumps(str(HERE / "chat_native.rs"))}]\nmod chat_native;\n')
    require(not os.environ.get('RUSTFLAGS') and not os.environ.get('CARGO_ENCODED_RUSTFLAGS'),
            'Unexpected ambient Rust flags')
    environment = {
        'CARGO_INCREMENTAL': '0', 'CARGO_NET_OFFLINE': 'true', 'CARGO_BUILD_JOBS': '1',
        'CARGO_TARGET_DIR': str(args.cargo_target.resolve()), 'CARGO_PROFILE_TEST_DEBUG': '0',
        'CARGO_PROFILE_DEV_DEBUG': '0', 'WINEPREFIX': str(args.wine_prefix.resolve()), 'WINEDEBUG': '-all',
        'RUSTFLAGS': f'-Ztime-passes -L native={out}'
    }
    env = dict(os.environ, **environment)
    (out / 'environment.json').write_text(json.dumps(environment, indent=2) + '\n')
    ledger: list[dict] = []
    immutable = list((ROOT / 'andromeda-native' / 'src').rglob('*.rs')) + [
        HERE / 'chat_native.c', HERE / 'chat_native.rs', Path(__file__).resolve(),
        source / 'Cargo.toml', source / 'Cargo.lock', source.parent / 'candidate-specs.json',
        source.parent / 'candidate-manifest.json'
    ]
    before = {str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path): sha(path)
              for path in sorted(immutable) if path.is_file()}
    (out / 'candidate-source-before.json').write_text(json.dumps(before, indent=2) + '\n')
    scratch_before = hash_tree(scratch)
    (out / 'inputs-before.json').write_text(json.dumps(scratch_before, indent=2) + '\n')

    run(['x86_64-w64-mingw32-gcc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-c',
         str(HERE / 'chat_native.c'), '-o', str(out / 'chat_native.o')], 'c-compile', 30, env, out, ledger)
    run(['x86_64-w64-mingw32-ar', 'rcs', str(out / 'libffxiv_chat_native.a'), str(out / 'chat_native.o')],
        'c-archive', 15, env, out, ledger)
    build = run(['cargo', 'test', '--manifest-path', str(scratch / 'Cargo.toml'), '--lib', '--no-run',
                 '--target', 'x86_64-pc-windows-gnu', '--offline', '--locked', '--message-format=json'],
                'rust-build', 450, env, out, ledger)
    artifacts = [json.loads(line) for line in build.splitlines() if line.strip().startswith('{')]
    binaries = [item['executable'] for item in artifacts if item.get('reason') == 'compiler-artifact' and
                item.get('executable') and item.get('profile', {}).get('test')]
    require(len(binaries) == 1, 'Expected exactly one candidate native test binary')
    binary = Path(binaries[0])
    positive = run(['wine', str(binary), TEST, '--exact', '--nocapture', '--test-threads=1'],
                   'wine-positive', 90, env, out, ledger)
    require('test result: ok. 1 passed; 0 failed;' in positive and MARKER in positive and
            'running 0 tests' not in positive, 'Selected native body was not executed')
    negative = run(['wine', str(binary), TEST + '_absent', '--exact', '--nocapture', '--test-threads=1'],
                   'wine-zero-test', 30, env, out, ledger)
    require('running 0 tests' in negative and MARKER not in negative,
            'Wrong-filter control must not count as execution proof')

    scratch_after = hash_tree(scratch)
    (out / 'inputs-after.json').write_text(json.dumps(scratch_after, indent=2) + '\n')
    require(scratch_before == scratch_after, 'Generated candidate scratch inputs changed during proof')
    result = {
        'status': 'PASS', 'candidateOnly': True, 'selectedWrapperExecuted': True,
        'typedHookOriginalExecuted': True, 'bodyExecuted': True, 'zeroTestRejected': True,
        'scratchInputsUnchanged': True, 'candidateSourceSha256': before,
        'outputSha256': {'cObject': sha(out / 'chat_native.o'), 'archive': sha(out / 'libffxiv_chat_native.a'),
                         'testBinary': sha(binary)},
        'limits': ['Wine, not native Windows or live FFXIV',
                   'Fixture provider profile is not production executable authorization',
                   'Independent C original and route signature; no live-game hook installation']
    }
    (out / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))


if __name__ == '__main__':
    main()
