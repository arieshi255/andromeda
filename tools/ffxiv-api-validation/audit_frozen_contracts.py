#!/usr/bin/env python3
"""Compare frozen Rust values to retained IR without compatibility overrides.

This distinguishes frozen-byte preservation from source-fact correspondence.
A mismatch never rewrites or authorizes the frozen metadata/profile.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import time

from candidate_rust import ContractError, require
from frozen_contracts import parse_frozen


def normalize(value: str) -> str:
    return value.removeprefix('global::')


def split_arguments(value: str) -> list[str]:
    depth = 0
    start = 0
    result = []
    for index, char in enumerate(value):
        if char == '(':
            depth += 1
        elif char == ')':
            depth -= 1
        elif char == ',' and depth == 0:
            result.append(value[start:index])
            start = index + 1
    require(depth == 0, 'unbalanced callback argument shape')
    if value[start:]:
        result.append(value[start:])
    return result


def canonical(carrier: dict) -> str:
    return f"{carrier['kind']}:{carrier['width'] if carrier['width'] is not None else ''}:{carrier['alignment'] if carrier['alignment'] is not None else ''}"


def file_hash(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def framework_facts(path: Path, generator: Path, expected_sha256: str) -> list[dict]:
    require(file_hash(path) == expected_sha256, 'stale framework witness')
    data = json.loads(path.read_text())
    require(data['schemaVersion'] == 1 and data['discriminator'] == 'andromeda.framework-layout-witnesses.v1', 'framework witness schema')
    require(data['processArchitecture'] == 'X64' and data['probe'] == 'LayoutOracle.ObserveSingleForTesting', 'framework witness execution identity')
    require(file_hash(generator) == data['generatorBinarySha256'], 'framework witness generator identity')
    expected_types = {'global::System.Numerics.Vector3', 'global::System.Numerics.Vector4', 'global::System.Drawing.Point'}
    require(len(data['types']) == 3 and {r['signature'] for r in data['types']} == expected_types, 'framework witness selection')
    records = []
    for row in data['types']:
        require(file_hash(Path(row['assemblyPath'])) == row['assemblySha256'], 'framework assembly identity')
        observed = row['observation']
        for name in ('size', 'alignment', 'stride'):
            require(type(observed[name]) is int and observed[name] > 0, 'framework measurement missing: ' + name)
            require(observed[name + 'Failure'] == '' and observed[name + 'Evidence'], 'framework measurement failed: ' + name)
        require(observed['fieldOffsets'] and not observed['fieldOffsetFailures'], 'framework field-address observations missing')
        records.append({'id': 'T:framework:' + row['signature'], 'signature': row['signature'], 'kind': 'struct',
                        'effectiveSize': observed['size'], 'effectiveStride': observed['stride'],
                        'alignment': observed['alignment'], 'frameworkFieldOffsets': observed['fieldOffsets']})
    return records


class SourceFacts:
    def __init__(self, ir: dict, framework: list[dict] = ()):
        self.types = {normalize(t['signature']): t for t in ir['types']}
        self.owners = {t['id']: t for t in ir['types']}
        self.members = {m['id']: m for m in ir['members']}
        self.fields = defaultdict(list)
        self._integer_storage_cache = set()
        for member in ir['members']:
            if member['kind'] == 'Field' and not member['isStatic'] and member['constantValue'] is None:
                self.fields[member['containingTypeId']].append(member)
        for record in framework:
            key = normalize(record['signature'])
            if key in self.types:
                require(all(self.types[key].get(k) == record[k] for k in ('effectiveSize', 'effectiveStride', 'alignment')), 'framework/IR layout conflict: ' + key)
            else:
                self.types[key] = record

    @staticmethod
    def value(kind: str, width=None, alignment=None) -> dict:
        return {'kind': kind, 'width': width, 'alignment': alignment}

    def scalar(self, display: str):
        display = normalize(display)
        aliases = {'System.Void': 'void', 'System.Boolean': 'bool', 'System.Byte': 'byte', 'System.SByte': 'sbyte',
                   'System.Int16': 'short', 'System.UInt16': 'ushort', 'System.Char': 'char', 'System.Int32': 'int',
                   'System.UInt32': 'uint', 'System.Int64': 'long', 'System.UInt64': 'ulong', 'System.Single': 'float',
                   'System.Double': 'double', 'System.IntPtr': 'nint', 'System.UIntPtr': 'nuint'}
        display = aliases.get(display, display)
        integers = {'bool': 8, 'byte': 8, 'sbyte': 8, 'char': 16, 'short': 16, 'ushort': 16,
                    'int': 32, 'uint': 32, 'long': 64, 'ulong': 64}
        if display == 'void':
            return self.value('void')
        if display in ('nint', 'nuint'):
            return self.value('pointer', 8)
        if display in integers:
            return self.value('integer', integers[display])
        if display in ('float', 'double'):
            return self.value('float', 32 if display == 'float' else 64)
        return None

    def integer_storage(self, name: str, visiting: tuple = ()) -> bool:
        require(name not in visiting, 'aggregate storage cycle: ' + name)
        if name in self._integer_storage_cache:
            return True
        record = self.types[name]
        fields = self.fields[record['id']]
        require(bool(fields), 'aggregate storage not observed: ' + name)
        for field in fields:
            shape = field['typeShape']
            if shape.startswith(('pointer(', 'function-pointer(')) or field['isPointer']:
                continue
            display = normalize(field['elementType'] if field.get('fixedLength') else field['type'])
            scalar = self.scalar(display)
            if scalar is not None:
                require(scalar['kind'] not in ('float', 'void'), 'non-integer aggregate storage: ' + display)
                continue
            require(display in self.types, 'unresolved aggregate field: ' + field['id'])
            nested = self.types[display]
            if nested['kind'] != 'enum':
                self.integer_storage(display, visiting + (name,))
        self._integer_storage_cache.add(name)
        return True

    def carrier(self, display: str, shape: str, *, member_return=False) -> dict:
        display = normalize(display)
        if shape.startswith(('pointer(', 'function-pointer(')) or display.endswith('*'):
            return self.value('pointer', 8)
        scalar = self.scalar(display)
        if scalar is not None:
            return scalar
        require(display in self.types, 'missing ABI type: ' + display)
        record = self.types[display]
        if record['kind'] == 'enum':
            return self.carrier(record['enumUnderlyingType'], '')
        size, align = record.get('effectiveSize'), record.get('alignment')
        require(type(size) is int and size > 0 and type(align) is int and 0 < align <= 8 and align & (align - 1) == 0, 'missing aggregate ABI facts: ' + display)
        self.integer_storage(display)
        if not member_return and size in (1, 2, 4, 8):
            return self.value('integer', size * 8)
        return self.value('aggregate', size, align)

    def callback(self, position: int, shape: str) -> dict:
        require(shape.startswith('function-pointer('), 'callback shape')
        depth = 1
        close = None
        start = len('function-pointer(')
        for index in range(start, len(shape)):
            depth += (shape[index] == '(') - (shape[index] == ')')
            if depth == 0:
                close = index
                break
        require(close is not None and shape[close:close + 3] == ')->', 'callback return shape')
        convention, arguments = shape[start:close].split(';', 1)
        require(convention == 'Unmanaged', 'unreviewed callback convention: ' + convention)
        args = []
        for parameter in split_arguments(arguments):
            reference, argument = parameter.split(':', 1)
            args.append(self.value('pointer', 8) if reference != 'None' else self.carrier(argument, argument))
        result = shape[close + 3:]
        return {'position': position, 'arguments': args, 'result': self.carrier(result, result)}

    def abi(self, member: dict) -> dict:
        receiver = not member['isStatic'] or member['bindingKind'] == 'virtual'
        arguments = []
        hash_arguments = []
        callbacks = []
        for index, parameter in enumerate(member['parameters']):
            abi = self.value('pointer', 8) if parameter['refKind'].lower() != 'none' else self.carrier(parameter['type'], parameter['typeShape'])
            arguments.append(abi)
            native_sized = normalize(parameter['type']) in ('nint', 'nuint', 'System.IntPtr', 'System.UIntPtr') and parameter['refKind'].lower() == 'none'
            hash_arguments.append(self.value('integer', 64) if native_sized else abi)
            if parameter['typeShape'].startswith('function-pointer('):
                callbacks.append(self.callback(index, parameter['typeShape']))
        result = self.carrier(member['returnType'], member['typeShape'], member_return=receiver)
        hidden = ('sret-second' if receiver else 'sret-first') if result['kind'] == 'aggregate' else 'none'
        native_sized = normalize(member['returnType']) in ('nint', 'nuint', 'System.IntPtr', 'System.UIntPtr')
        hash_result = self.value('integer', 64) if native_sized else result
        canonical_abi = f"win64|{member['id']}|{'receiver' if receiver else 'static'}|{hidden}"
        canonical_abi += ''.join('|arg:' + canonical(a) for a in hash_arguments)
        canonical_abi += '|result:' + canonical(hash_result)
        for callback in callbacks:
            canonical_abi += f"|callback:{callback['position']}:" + ','.join(canonical(a) for a in callback['arguments']) + '->' + canonical(callback['result'])
        return {'convention': 'win64', 'receiver': 'first-argument' if receiver else 'none', 'hiddenReturn': hidden,
                'arguments': arguments, 'result': result, 'callbacks': callbacks,
                'compiledContractHash': hashlib.sha256(canonical_abi.encode()).hexdigest()}

    def geometry(self, field: dict) -> dict:
        if field['typeShape'].startswith(('pointer(', 'function-pointer(')) or field['isPointer']:
            width, align, stride, kind = 8, 8, 8, 'pointer'
        else:
            display = normalize(field['type'])
            scalar = self.scalar(display)
            count = field.get('fixedLength')
            if scalar is not None:
                element = 8 if scalar['kind'] == 'pointer' else scalar['width'] // 8
                width, align, stride = element * (count or 1), min(element, 8), element
                kind = 'float' if scalar['kind'] == 'float' else 'integer'
            else:
                if display not in self.types and count and field.get('elementType'):
                    element = dict(field, type=field['elementType'], fixedLength=None)
                    geometry = self.geometry(element)
                    width, align, stride = geometry['stride'] * count, geometry['alignment'], geometry['stride']
                else:
                    require(display in self.types, 'unresolved field geometry: ' + field['id'])
                    nested = self.types[display]
                    if nested['kind'] == 'enum':
                        underlying = self.scalar(nested['enumUnderlyingType'])
                        require(underlying is not None and underlying['kind'] == 'integer', 'unresolved enum field geometry: ' + field['id'])
                        width = align = stride = underlying['width'] // 8
                    else:
                        width, align, stride = (nested.get(k) for k in ('effectiveSize', 'alignment', 'effectiveStride'))
                    require(all(type(v) is int and v > 0 for v in (width, align, stride)), 'unmeasured field geometry: ' + field['id'])
                    if count is not None:
                        require(f'System.Runtime.CompilerServices.InlineArrayAttribute({count})' in nested['attributes'], 'ambiguous inline-array geometry: ' + field['id'])
                kind = 'bytes' if count else 'aggregate'
        require(field['fieldOffsetVerified'] and field['fieldOffset'] is not None, 'unverified field offset: ' + field['id'])
        return {'offset': field['fieldOffset'], 'width': width, 'alignment': align, 'stride': stride, 'kind': kind}


def audit(root: Path, ir_path: Path, framework: list[dict] = (), *, source_facts: SourceFacts | None = None) -> dict:
    start = time.monotonic()
    records = parse_frozen(root)
    facts = source_facts if source_facts is not None else SourceFacts(json.loads(ir_path.read_text()), framework)
    findings = []
    unavailable = []
    counts = Counter()
    layouts = {}
    for identifier, record in records.items():
        require(identifier in facts.members, 'frozen member missing from IR: ' + identifier)
        member = facts.members[identifier]
        owner = facts.owners[member['containingTypeId']]
        counts['bindings'] += 1
        expected_marker = 'Binding_' + hashlib.sha256(identifier.encode()).hexdigest()[:12]
        require(record['marker'] == expected_marker, 'frozen marker identity')
        try:
            abi = facts.abi(member)
        except ContractError as error:
            unavailable.append({'id': identifier, 'section': 'abi', 'reason': str(error)})
        else:
            counts['abiRows'] += 1
            if abi != record['abi']:
                findings.append({'id': identifier, 'section': 'abi', 'ir': abi, 'rust': record['abi']})
        native = record['route']
        expected = {'bindingKind': member['bindingKind'], 'moduleId': 0x4646585f4d41494e}
        if member['bindingKind'] == 'virtual':
            expected.update(vtableSlot=member['vtableSlot'], receiverAdjustment=0, domain='MainExecutable')
        else:
            tokens = member['bindingAddress'].split()
            expected.update(bytes=[0 if token == '??' else int(token, 16) for token in tokens], mask=[0 if token == '??' else 255 for token in tokens],
                            autoRelativeFollow=member['autoRelativeFollow'], relativeFollowOffsets=member['relativeFollowOffsets'])
            if member['bindingKind'] == 'static-address':
                # The slot read is separately eight bytes. StaticRoute.length
                # validates the returned object's readable span after following it.
                expected.update(staticIndirection=member['staticIndirection'], length=owner['effectiveSize'])
            else:
                expected['domain'] = 'MainExecutable'
        counts['routeRows'] += 1
        if native != expected or record['bindingKind'] != member['bindingKind']:
            findings.append({'id': identifier, 'section': 'route', 'ir': expected, 'rust': native})
        if owner['id'] not in layouts:
            fields = sorted(facts.fields[owner['id']], key=lambda f: (f['fieldOffset'] if f['fieldOffset'] is not None else -1, f['id']))
            projected = []
            for field in fields:
                try:
                    projected.append(facts.geometry(field))
                except ContractError as error:
                    unavailable.append({'id': owner['id'], 'field': field['id'], 'section': 'layout', 'reason': str(error)})
                    projected.append(None)
            layouts[owner['id']] = (fields, projected)
            native_fields = record['layout']['fields']
            if len(native_fields) != len(projected):
                findings.append({'id': owner['id'], 'section': 'field-inventory', 'ir': len(projected), 'rust': len(native_fields)})
            expected_groups = defaultdict(list)
            native_groups = defaultdict(list)
            for field, geometry in zip(fields, projected):
                expected_groups[field['fieldOffset']].append((field['id'], geometry))
            for field in native_fields:
                native_groups[field['offset']].append(field)
            def tuples(values):
                return [tuple(v[k] for k in ('offset', 'width', 'alignment', 'stride', 'kind')) for v in values]
            for offset in expected_groups.keys() | native_groups.keys():
                group = expected_groups[offset]
                if any(value is None for _, value in group):
                    continue
                expected_values = [value for _, value in group]
                actual_values = native_groups[offset]
                counts['fieldContracts'] += len(expected_values)
                if sorted(tuples(expected_values)) != sorted(tuples(actual_values)):
                    findings.append({'id': owner['id'], 'fields': [name for name, _ in group], 'section': 'field-group', 'ir': expected_values, 'rust': actual_values})
                elif tuples(expected_values) != tuples(actual_values):
                    counts['aliasOrderQualifications'] += 1
            for actual in native_fields:
                if actual['offset'] + actual['width'] > record['layout']['pointeeSize']:
                    findings.append({'id': owner['id'], 'section': 'frozen-field-out-of-bounds', 'ownerSize': record['layout']['pointeeSize'], 'rust': actual})
        for ir_key, rust_key in [('effectiveSize', 'pointeeSize'), ('alignment', 'pointeeAlignment'), ('effectiveStride', 'stride')]:
            if owner[ir_key] is None:
                unavailable.append({'id': identifier, 'section': 'owner-layout', 'reason': ir_key})
            elif owner[ir_key] != record['layout'][rust_key]:
                findings.append({'id': identifier, 'section': 'owner-layout.' + rust_key, 'ir': owner[ir_key], 'rust': record['layout'][rust_key]})
    return {'status': 'PASS' if not findings and not unavailable else 'HOLD', 'elapsedSeconds': time.monotonic() - start,
            'counts': dict(counts), 'findingCounts': dict(Counter(f['section'] for f in findings)),
            'unavailableCounts': dict(Counter(f['section'] for f in unavailable)), 'findings': findings, 'unavailable': unavailable,
            'limits': ['no native execution', 'frozen schema identifiers are retained rather than reauthorized',
                       'same-offset aliases are compared as physical-layout multisets; exact frozen ordering is not regenerated',
                       'no baseline or profile writes']}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--metadata', type=Path, required=True)
    parser.add_argument('--ir', type=Path, required=True)
    parser.add_argument('--report', type=Path, required=True)
    parser.add_argument('--framework-witness', type=Path)
    parser.add_argument('--witness-generator', type=Path)
    parser.add_argument('--framework-witness-sha256')
    args = parser.parse_args()
    framework = framework_facts(args.framework_witness, args.witness_generator, args.framework_witness_sha256) if args.framework_witness else []
    report = audit(args.metadata.resolve(), args.ir.resolve(), framework)
    args.report.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: v for k, v in report.items() if k not in ('findings', 'unavailable')}, indent=2))
    raise SystemExit(0 if report['status'] == 'PASS' else 1)
