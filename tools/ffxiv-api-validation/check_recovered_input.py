#!/usr/bin/env python3
"""Exercise recovered-input rejection through the real CLI, retaining each run."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--generator', type=Path, required=True)
    parser.add_argument('--clone', type=Path, required=True)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    generator = args.generator.resolve(strict=True)
    clone = args.clone.resolve(strict=True)
    original = args.manifest.resolve(strict=True).read_bytes()
    baseline = json.loads(original)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    cases = []

    def changed(name, mutate, expected):
        manifest = copy.deepcopy(baseline)
        mutate(manifest)
        cases.append((name, manifest, [], expected))

    changed('schema', lambda m: m.update(schemaVersion=999), 'schema or upstream toolchain commit mismatch')
    changed('discriminator', lambda m: m.update(discriminator='other'), 'schema or upstream toolchain commit mismatch')
    changed('commit', lambda m: m.update(upstreamCommit='0' * 40), 'schema or upstream toolchain commit mismatch')
    changed('digest', lambda m: m.update(executableSha256='not-a-hash'), 'exact executable SHA-256')
    changed('zero-digest', lambda m: m.update(executableSha256='0' * 64), 'exact executable SHA-256')
    changed('empty', lambda m: m.update(apiSources=[]), 'source selection is empty')
    changed('duplicate', lambda m: m['apiSources'].append(m['apiSources'][0].copy()), 'duplicate recovered API path')
    for name, path in [('escape', 'research/../Outside.cs'), ('absolute', '/Outside.cs'),
                       ('backslash', 'research/dir\\Outside.cs'), ('non-source', 'research/notes.txt')]:
        changed(name, lambda m, path=path: m['apiSources'][0].update(path=path), 'invalid or duplicate recovered API path')
    changed('hash', lambda m: m['apiSources'][0].update(sha256='0' * 64), 'source hash mismatch')
    for option in ['--ir', '--emit-c-api', '--emit-hook-bindings', '--emit-frozen-routing',
                   '--emit-candidate-metadata', '--emit-legacy-layout-candidate', '--selected-callables',
                   '--selected-binding-module', '--self-test', '--emit-readable-bindings']:
        cases.append((option[2:], baseline, [option, 'unused'], 'cannot be combined'))

    results = []
    for name, manifest, extra, expected in cases:
        case = output / name
        case.mkdir()
        source = case / 'input.json'
        source.write_text(json.dumps(manifest, indent=2) + '\n')
        candidate = case / 'candidate'
        command = ['dotnet', str(generator), '--clone', str(clone), '--recovered-source-manifest', str(source),
                   '--output', str(candidate), '--emit', '--skip-rust-check', *extra]
        process = subprocess.run(command, capture_output=True, timeout=60)
        (case / 'stdout.log').write_bytes(process.stdout)
        (case / 'stderr.log').write_bytes(process.stderr)
        passed = process.returncode == 1 and expected in process.stderr.decode(errors='replace') and not list(candidate.rglob('*.rs')) and not list(candidate.glob('ir.*.json'))
        record = {'command': command, 'cwd': str(Path.cwd()), 'exit': process.returncode, 'passed': passed,
                  'expectedDiagnostic': expected, 'inputSha256': hashlib.sha256(source.read_bytes()).hexdigest()}
        (case / 'result.json').write_text(json.dumps(record, indent=2) + '\n')
        results.append({'case': name, **record})
        print(f"{name}: {'PASS' if passed else 'FAIL'} exit={process.returncode}")
    summary = {'generatorSha256': hashlib.sha256(generator.read_bytes()).hexdigest(),
               'manifestSha256': hashlib.sha256(original).hexdigest(),
               'environment': {key: os.environ.get(key) for key in ['PATH', 'TMPDIR', 'NUGET_PACKAGES', 'DOTNET_CLI_HOME']},
               'results': results, 'passed': all(result['passed'] for result in results)}
    (output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    return 0 if summary['passed'] else 1


if __name__ == '__main__':
    sys.exit(main())
