#!/usr/bin/env python3
"""Required x64 Linux/Windows GNU C11/C++17/Rust ABI gates, with raw evidence."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, required=True, help='fresh evidence directory')
    parser.add_argument('--platform', choices=['linux', 'windows-gnu', 'all'], default='all')
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ, LC_ALL='C', CARGO_NET_OFFLINE='true')
    records = []

    def run(label, command, reject=False):
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        log = out / (label + '.log')
        log.write_bytes(result.stdout)
        records.append({'label': label, 'command': list(map(str, command)), 'cwd': str(ROOT),
                        'exit': result.returncode, 'expectedRejection': reject, 'logSha256': sha(log)})
        (out / 'commands.json').write_text(json.dumps({'environment': {
            k: env[k] for k in ('PATH', 'LC_ALL', 'RUSTUP_TOOLCHAIN', 'WINEPREFIX', 'WINEDEBUG', 'CARGO_NET_OFFLINE')
            if k in env}, 'commands': records}, indent=2) + '\n')
        text = result.stdout.decode(errors='replace')
        if reject:
            marker = 'static assertion' if reject is True else reject
            if result.returncode == 0 or marker not in text:
                raise RuntimeError('missing deliberate layout rejection: ' + label + '\n' + text)
        elif result.returncode != 0:
            raise RuntimeError('failed: ' + label + '\n' + text)
        print(label + ': ' + ('rejected as expected' if reject else 'passed'), flush=True)
        return text

    families = json.loads((ROOT / 'scripts/ffxiv-api-coverage/c-api-families.json').read_bytes())['families']
    # No silent omission when a second complete implementation is introduced.
    family_source = (ROOT / 'andromeda-adapter-ffxiv/src/profiles/families.rs').read_text()
    variants = re.search(r'pub enum NativeImplementation\s*\{([^}]+)\}', family_source)[1]
    variants = [name.strip() for name in variants.split(',') if name.strip()]
    if sorted(variants) != sorted(row['implementation'] for row in families):
        raise RuntimeError('ABI matrix must cover every compiled NativeImplementation')
    for family in families:
        run('schema-' + family['implementation'], [sys.executable, 'tools/ffxiv-api-validation/verify_c_schema.py',
            '--api', family['api'], '--inventory', family['inventory'], '--routing', family['routing'],
            '--baseline', family['baseline']])
        # A genuine manifest with one field moved inside an unchanged-size type.
        # Refresh its file hashes so rejection must come from the schema identity,
        # rather than a shallow file checksum mismatch.
        mutant = out / ('stale-' + family['implementation'])
        (mutant / 'include').mkdir(parents=True)
        relative = 'include/andromeda_ffxiv_native.layout.json'
        original_layout = (ROOT / family['api'] / relative).read_bytes()
        layout = json.loads(original_layout)
        if json.dumps(layout, ensure_ascii=False, separators=(',', ':')).encode() != original_layout:
            raise RuntimeError('mutation roundtrip must preserve original manifest bytes')
        owner = next(row for row in layout['types'] if row['id'] ==
                     'T:FFXIVClientStructs.FFXIV.Component.Text.MacroDecoder')
        field = next(row for row in owner['fields'] if row['fieldOffset'] is not None)
        old_offset = field['fieldOffset']
        field['fieldOffset'] += 1
        (mutant / relative).write_text(json.dumps(layout, ensure_ascii=False, separators=(',', ':')), encoding='utf-8')
        inventory = json.loads((ROOT / family['inventory']).read_bytes())
        inventory['layoutManifestSha256'] = sha(mutant / relative)
        inventory['outputs'][relative] = sha(mutant / relative)
        (mutant / 'inventory.json').write_text(json.dumps(inventory))
        (mutant / 'mutation.json').write_text(json.dumps({'type': owner['id'], 'field': field['id'],
            'beforeOffset': old_offset, 'afterOffset': field['fieldOffset'],
            'unchangedSize': owner['effectiveSize'], 'unchangedAlignment': owner['alignment']}, indent=2))
        run('stale-layout-' + family['implementation'], [sys.executable,
            'tools/ffxiv-api-validation/verify_c_schema.py', '--api', mutant,
            '--inventory', mutant / 'inventory.json', '--routing', family['routing'], '--baseline', family['baseline']],
            reject='independently encoded schema differs')

    # Validate the committed generic ABI independently from game schema changes.
    baseline = json.loads((ROOT / 'scripts/ffxiv-api-coverage/wire-abi-baseline.json').read_bytes())
    for artifact in baseline['artifacts']:
        if sha(ROOT / artifact['path']) != artifact['sha256']:
            raise RuntimeError('generic ABI baseline drift: ' + artifact['path'])
    aggregate = (json.dumps(baseline['artifacts'], sort_keys=True, separators=(',', ':')) + '\n').encode()
    if hashlib.sha256(aggregate).hexdigest() != baseline['wireAbiSha256']:
        raise RuntimeError('generic ABI aggregate baseline drift')
    run('rustc-version', ['rustc', '-vV'])
    platforms = ['linux', 'windows-gnu'] if args.platform == 'all' else [args.platform]
    for platform in platforms:
        windows = platform == 'windows-gnu'
        prefix = 'x86_64-w64-mingw32-' if windows else ''
        runner = [env.get('WINE', 'wine')] if windows else []
        target = 'x86_64-pc-windows-gnu' if windows else 'x86_64-unknown-linux-gnu'
        for compiler, language, standard in [('gcc', 'c', 'c11'), ('g++', 'c++', 'c++17')]:
            label = platform + '-' + standard
            compiler = prefix + compiler
            run(label + '-version', [compiler, '--version'])
            run(label + '-target', [compiler, '-dumpmachine'])
            base = [compiler, '-x', language, '-std=' + standard, '-Wall', '-Wextra', '-Werror',
                    '-Iandromeda-abi/include']
            exe = out / (label + '.exe')
            run(label + '-compile', base + ['examples/plugins/c/layout_probe.c', '-o', exe])
            text = run(label + '-execute', runner + [exe])
            if 'ABI_LAYOUT_BODY_DONE pointer=8 AnUiV1.size=72 AnUiV1.align=8 input_text.offset=64' not in text:
                raise RuntimeError('UI probe body not observed: ' + label)
            for macro, value in [('AN_PROBE_EXPECT_UI_SIZE', '64'), ('AN_PROBE_EXPECT_INPUT_OFFSET', '56')]:
                run(label + '-' + macro, base + ['examples/plugins/c/layout_probe.c', '-D' + macro + '=' + value,
                    '-o', out / (label + '-rejected.exe')], reject=True)
            for family in families:
                name = label + '-' + family['implementation']
                binary = out / (name + '.exe')
                run(name + '-compile', base + ['-I' + family['api'] + '/include',
                    'examples/plugins/c/native_layout_probe.c', '-o', binary])
                text = run(name + '-execute', runner + [binary])
                inventory = json.loads((ROOT / family['inventory']).read_bytes())
                expected = ('NATIVE_ABI_LAYOUT_BODY_DONE value=16 descriptor=84 table=136 open=96 copy=128 '
                            f"count={inventory['frozenCount']} schema={inventory['schemaHex']}")
                if expected not in text:
                    raise RuntimeError('family probe body/schema differs: ' + name)
        # The ABI crate is dependency-free. Direct rustc avoids resolving the
        # full workspace graph on wire-only CI runners; it executes every test.
        binary = out / (platform + '-rust.exe')
        run(platform + '-rust-compile', ['rustc', '--edition=2024', '--test', 'andromeda-abi/src/lib.rs',
            '--target', target, '-o', binary])
        text = run(platform + '-rust-execute', runner + [binary, '--nocapture'])
        if ('RUST_ABI_LAYOUT_BODY_DONE' not in text or 'AnUiV1.size=72 input_text.offset=64' not in text or
            'RUST_NATIVE_ABI_LAYOUT_BODY_DONE value=16 descriptor=84 table=136 open=96 copy=128' not in text or
            not re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed', text)):
            raise RuntimeError('Rust ABI test body not observed: ' + platform)

    inputs = [*ROOT.glob('andromeda-abi/include/*.h'), *ROOT.glob('andromeda-abi/src/*.rs'),
              ROOT / 'examples/plugins/c/layout_probe.c', ROOT / 'examples/plugins/c/native_layout_probe.c',
              Path(__file__), ROOT / 'tools/ffxiv-api-validation/verify_c_schema.py',
              ROOT / 'scripts/ffxiv-api-coverage/c-api-families.json',
              ROOT / 'scripts/ffxiv-api-coverage/wire-abi-baseline.json']
    inputs += [ROOT / family[key] for family in families for key in ('inventory', 'routing', 'baseline')]
    (out / 'artifacts.json').write_text(json.dumps({
        'inputs': {str(p.relative_to(ROOT)): sha(p) for p in inputs},
        'binaries': {p.name: sha(p) for p in out.glob('*.exe')},
        'platforms': platforms, 'families': families}, indent=2) + '\n')
    print('ABI_MATRIX_DONE platforms=' + ','.join(platforms) + ' families=' + str(len(families)))


if __name__ == '__main__':
    main()
