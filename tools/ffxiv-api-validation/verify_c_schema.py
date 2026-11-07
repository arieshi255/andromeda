#!/usr/bin/env python3
"""Independently check the promoted C schema, its layout inputs and emitted pair."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(api, inventory_path, routing_path, baseline_path):
    inventory = json.loads(inventory_path.read_bytes())
    routing = json.loads(routing_path.read_bytes())
    baseline = json.loads(baseline_path.read_bytes())
    assert inventory['schemaVersion'] == 2
    assert routing['entries'] == baseline['entries'], 'frozen binding/route/projection drift'
    assert routing['coverageIdSetSha256'] == baseline['coverageIdSetSha256']
    assert inventory['irSha256'] == routing['irSha256']
    assert inventory['frozenRoutingSha256'] == digest(routing_path)
    layout_path = api / 'include/andromeda_ffxiv_native.layout.json'
    assert inventory['layoutManifestSha256'] == digest(layout_path)
    layout = json.loads(layout_path.read_bytes())
    assert layout['schemaVersion'] == 2
    assert layout['discriminator'] == 'andromeda.ffxiv.layout-projections.v2'
    assert layout['bindings'] == [{'logicalId': row['logicalId'], 'layout': row['layout']}
                                  for row in routing['entries']]
    types = {row['id']: row for row in layout['types']}
    assert len(types) == len(layout['types'])

    def kind(value):
        wire = value['wireKind']
        if wire == 'void':
            return 0
        if wire == 'pointer':
            return 11
        if wire == 'float':
            return {32: 9, 64: 10}[value['wireWidth']]
        assert wire == 'integer'
        signed = value['rustType'] in ('i8', 'i16', 'i32', 'i64', 'isize')
        if value['semanticKind'] == 'enum-value':
            name = 'T:' + value['sourceType'].removeprefix('global::')
            underlying = types[name]['enumUnderlyingType'].removeprefix('global::')
            signed = underlying in ('sbyte', 'short', 'int', 'long',
                                    'System.SByte', 'System.Int16', 'System.Int32', 'System.Int64')
        return {8: 1, 16: 3, 32: 5, 64: 7}[value['wireWidth']] + int(signed)

    def span(data):
        if isinstance(data, str):
            data = data.encode()
        return struct.pack('<I', len(data)) + data

    encoded = bytearray(struct.pack('<I', 2) + span('andromeda.ffxiv.native.schema') +
                        span(bytes.fromhex(inventory['layoutManifestSha256'])))
    count = baseline['callableCount']
    assert len(inventory['rows']) == len(routing['entries']) == inventory['frozenCount'] == count
    for row, frozen in zip(inventory['rows'], routing['entries']):
        assert row['logicalId'] == frozen['logicalId']
        binding = hashlib.sha256(row['logicalId'].encode()).digest()[:16]
        assert binding.hex() == row['bindingId']
        callback = bool(frozen['callbacks'])
        result_kind = kind(row['result'])
        encoded += span(row['logicalId']) + binding + bytes.fromhex(frozen['compiledContractHash'])
        encoded += bytes([result_kind, int(callback), len(frozen['arguments'])])
        assert len(row['arguments']) == len(frozen['arguments'])
        for value, carrier in zip(row['arguments'], frozen['arguments']):
            encoded += bytes([kind(value), carrier['width'] or 0])
        encoded += bytes([result_kind, frozen['result']['width'] or 0, int(callback)])
    schema = hashlib.sha256(encoded).hexdigest()
    assert schema == inventory['schemaHex'], 'independently encoded schema differs'
    assert (api / 'include/andromeda_ffxiv_native.schema').read_text().strip() == schema
    for relative, expected in inventory['outputs'].items():
        assert digest(api / relative) == expected, 'generated output drift: ' + relative
    rust = (api / 'src/c_api/mod.rs').read_text()
    header = (api / 'include/andromeda_ffxiv_native.h').read_text()
    for text, pattern in [(rust, r'pub const SCHEMA:.*?bytes: \[(.*?)\]'),
                          (header, r'ANDROMEDA_FFXIV_SCHEMA = \{\{(.*?)\}\}')]:
        match = re.search(pattern, text, re.S)
        assert match
        assert bytes(int(x, 16) for x in re.findall(r'0x([0-9a-f]{2})', match[1])).hex() == schema
    assert f'#define ANDROMEDA_FFXIV_BINDING_COUNT {count}u' in header
    print(f'C_SCHEMA_VERIFIED schema={schema} bindings={count} types={len(types)} frozen-replay=equal')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--api', type=Path, default=Path('andromeda-ffxiv-api'))
    parser.add_argument('--inventory', type=Path, default=Path('scripts/ffxiv-api-coverage/c-api-inventory.json'))
    parser.add_argument('--routing', type=Path, default=Path('scripts/ffxiv-api-coverage/c-api-routing.v2.json'))
    parser.add_argument('--baseline', type=Path, default=Path('scripts/ffxiv-api-coverage/frozen-routing.v1.json'))
    args = parser.parse_args()
    verify(args.api, args.inventory, args.routing, args.baseline)
