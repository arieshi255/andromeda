#!/usr/bin/env python3
"""Stage the accepted thirteen-declaration 3.3 capture in an isolated Rust namespace.

Only crate-local paths change. ABI/layout metadata and wrapper bodies remain
source-generated. The destination must be new; this cannot overwrite a family.
"""
import argparse
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--check', action='store_true', help='verify the staged family without writing')
    args = parser.parse_args()
    candidate = args.candidate.resolve()
    output = args.output.resolve()
    if output.exists() and not args.check:
        parser.error('destination already exists')
    ir = (candidate / 'ir.v2.json').read_bytes()
    if digest(ir) != '0def465b6bfafe327cb81c767af439b1c87622db4a2edb4dd296f368c4231162':
        parser.error('candidate is not the accepted richpresence-full-01 IR')
    metadata_bytes = (candidate / 'recovered-bindings.json').read_bytes()
    specification = (candidate / 'recovered-source-input.json').read_bytes()
    if digest(metadata_bytes) != '636ac77af15759050b31c5a00741a94eed594f22ecfb8d53223c2ac71e396077':
        parser.error('binding manifest differs from accepted capture')
    if digest(specification) != '8e698406c16965b176ebb0aa75b9e311e88e515d1358079b2607356298f71515':
        parser.error('source specification differs from accepted capture')
    metadata = json.loads(metadata_bytes)
    if metadata['irSha256'] != digest(ir) or len(metadata['records']) != 11:
        parser.error('binding manifest disagrees with accepted IR')
    root = candidate / 'rust/src'
    source_files = sorted((root / 'native').rglob('*.rs'))
    source_files += [root / 'layout_assertions.rs', root / 'layout_assertions_items.rs']
    staged = {}
    sources = {}
    for source in source_files:
        relative = source.relative_to(root).as_posix()
        destination = relative.removeprefix('native/')
        original = source.read_bytes()
        transformed = original.decode().replace('crate::native::', 'crate::native::recovered33::')
        if destination == 'mod.rs':
            transformed = ('//! Generated FFXIV 3.3 family; separate from the pinned modern layouts.\n'
                           '#![allow(dead_code, unsafe_op_in_unsafe_fn)]\n' + transformed +
                           '\n#[cfg(test)]\nmod layout_assertions;\n')
        staged[destination] = transformed.encode()
        sources[relative] = digest(original)
    source_manifest = json.dumps(sources, sort_keys=True, separators=(',', ':')).encode()
    if digest(source_manifest) != '7d1a074bed1c8001d3dce502751f2ecc2a1c7554b0a934b93604b7e1109a1abc':
        parser.error('generated Rust differs from the accepted Windows/Wine capture')
    outputs = {name: digest(data) for name, data in sorted(staged.items())}
    manifest_bytes = json.dumps(outputs, sort_keys=True, separators=(',', ':')).encode()
    record = {
        'schemaVersion': 1,
        'sourceIrSha256': digest(ir),
        'sourceSpecificationSha256': metadata['sourceSpecificationSha256'],
        'bindingManifestSha256': digest((candidate / 'recovered-bindings.json').read_bytes()),
        'pathRewrite': ['crate::native::', 'crate::native::recovered33::'],
        'sourceFiles': sources,
        'outputFiles': outputs,
        'generatedSourceSha256': digest(manifest_bytes),
    }
    staged['provenance.json'] = (json.dumps(record, indent=2) + '\n').encode()
    staged['recovered-bindings.json'] = metadata_bytes
    staged['recovered-source-input.json'] = specification
    if args.check:
        actual = {path.relative_to(output).as_posix() for path in output.rglob('*') if path.is_file()}
        if actual != set(staged) or any((output / name).read_bytes() != data for name, data in staged.items()):
            parser.error('staged family differs from accepted deterministic transformation')
        print(json.dumps({'checked': True, 'generatedSourceSha256': record['generatedSourceSha256']}))
        return
    output.mkdir(parents=True)
    for name, data in staged.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    print(json.dumps(record, indent=2))


if __name__ == '__main__':
    main()
