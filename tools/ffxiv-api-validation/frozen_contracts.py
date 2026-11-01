"""Read the complete finite frozen Rust contract grammar, including callbacks.

No values are obtained from the frozen JSON mapping or a generator projection.
Unsupported or unconsumed declarations reject instead of narrowing the audit.
"""
from __future__ import annotations

from pathlib import Path
import re

from candidate_rust import Expression, call, carrier, enum, layout, method, require, route


def declarations(path: Path) -> tuple[dict, str]:
    text = path.read_text()
    text = re.sub(r'(?m)^\s*//[^\n]*\n?', '', text)
    text = re.sub(r'#!\[allow\([^]]*\)\]', '', text)
    text = re.sub(r'use crate::native::support::\{[^}]+\};', '', text)
    text = text.replace('use crate::native::support::BindingEntry;', '').replace('#[rustfmt::skip]', '')
    definitions = {}
    pattern = re.compile(r'pub\s+(?:const|static)\s+(\w+)\s*:[^=]+?=\s*(.*?);', re.S)
    for match in pattern.finditer(text):
        name, value = match.groups()
        require(name not in definitions, 'duplicate frozen declaration: ' + name)
        definitions[name] = Expression(value).parse()
    return definitions, pattern.sub('', text)


def abi_contract(value) -> dict:
    value, digest = method(value, 'with_compiled_contract_hash')
    value, callbacks = method(value, 'with_callbacks')
    convention, receiver, hidden, arguments, result = call(value, 'AbiContract::new', 5)
    require(convention == ('name', 'CallingConvention::Win64'), 'frozen calling convention')
    require(isinstance(digest, list) and len(digest) == 32 and all(type(b) is int and 0 <= b <= 255 for b in digest), 'frozen hash bytes')
    callback_contracts = []
    for callback in callbacks:
        position, args, returned = call(callback, 'CallbackContract::new', 3)
        callback_contracts.append({'position': position, 'arguments': [carrier(a) for a in args], 'result': carrier(returned)})
    return {'convention': 'win64', 'receiver': enum(receiver, 'ReceiverPlacement', {'None': 'none', 'FirstArgument': 'first-argument'}),
            'hiddenReturn': enum(hidden, 'HiddenReturn', {'None': 'none', 'MemberThisFirst': 'member-this-first', 'SretSecond': 'sret-second'}),
            'arguments': [carrier(a) for a in arguments], 'result': carrier(result), 'callbacks': callback_contracts,
            'compiledContractHash': bytes(digest).hex()}


def reference(value, label: str) -> str:
    require(isinstance(value, tuple) and value[0] == 'name', 'frozen reference: ' + label)
    return value[1]


def parse_frozen(root: Path) -> dict[str, dict]:
    layouts = {}
    records = {}
    entries = {}
    for path in sorted(root.glob('layouts_*.rs')):
        definitions, rest = declarations(path)
        require(not rest.strip(), 'unparsed layout shard: ' + path.name)
        for name, expression in definitions.items():
            require(re.fullmatch(r'Layout_[0-9a-f]{12}', name) is not None, 'unexpected layout name')
            if isinstance(expression, tuple) and expression[:2] == ('call', 'LayoutContract::new'):
                expression = ('method', expression, 'with_fields', [[]])
            layouts['super::' + path.stem + '::' + name] = layout(expression)
    for path in sorted(root.glob('specs_*.rs')):
        definitions, rest = declarations(path)
        markers = re.findall(r'pub struct Binding_([0-9a-f]{12});', rest)
        require(len(markers) == len(set(markers)), 'duplicate frozen marker')
        rest = re.sub(r'pub struct Binding_[0-9a-f]{12};', '', rest)
        impls = re.findall(r'impl Binding for Binding_([0-9a-f]{12})\s*\{\s*const SPEC: BindingSpec = SPEC_([0-9a-f]{12});\s*\}', rest)
        require(sorted(impls) == sorted((m, m) for m in markers), 'frozen marker/SPEC linkage')
        rest = re.sub(r'impl Binding for Binding_[0-9a-f]{12}\s*\{\s*const SPEC: BindingSpec = SPEC_[0-9a-f]{12};\s*\}', '', rest)
        require(not rest.strip(), 'unparsed spec shard: ' + path.name)
        for marker in markers:
            namespace, owner, member, logical_id = call(definitions.pop('ID_' + marker), 'BindingId::new', 4)
            require(logical_id not in records, 'duplicate frozen ID')
            abi = abi_contract(definitions.pop('ABI_' + marker))
            id_ref, kind, abi_ref, layout_ref = call(definitions.pop('SPEC_' + marker), 'BindingSpec::new', 4)
            require(id_ref == ('name', 'ID_' + marker) and abi_ref == ('name', 'ABI_' + marker), 'frozen SPEC references')
            key = reference(layout_ref, 'layout')
            require(key in layouts, 'missing frozen layout')
            records[logical_id] = {'marker': 'Binding_' + marker, 'namespace': namespace, 'typeName': owner, 'memberName': member,
                                   'bindingKind': enum(kind, 'BindingKind', {'Direct': 'member', 'Virtual': 'virtual', 'Static': 'static-address'}),
                                   'abi': abi, 'layout': layouts[key], 'layoutReference': key,
                                   'idReference': 'super::' + path.stem + '::ID_' + marker,
                                   'abiReference': 'super::' + path.stem + '::ABI_' + marker}
        require(not definitions, 'unknown frozen spec data')
    for path in sorted(root.glob('entries_*.rs')):
        definitions, rest = declarations(path)
        require(not rest.strip(), 'unparsed entry shard: ' + path.name)
        for name, expression in definitions.items():
            require(re.fullmatch(r'ENTRY_[0-9a-f]{12}', name) is not None, 'unexpected frozen entry name')
            key = path.stem + '::' + name
            require(key not in entries, 'duplicate frozen entry')
            id_ref, abi_ref, layout_ref, native_route = call(expression, 'BindingEntry::new', 4)
            native = route(native_route)
            require(native['moduleId'] == ('name', 'super::PINNED_MODULE_ID'), 'frozen module identity reference')
            native['moduleId'] = 0x4646585f4d41494e
            entries[key] = {'idReference': reference(id_ref, 'entry ID'), 'abiReference': reference(abi_ref, 'entry ABI'),
                            'layoutReference': reference(layout_ref, 'entry layout'), 'route': native}
    by_marker = {record['marker'].removeprefix('Binding_'): record for record in records.values()}
    for key, entry in entries.items():
        marker = key.split('::ENTRY_', 1)[1]
        require(marker in by_marker and 'route' not in by_marker[marker], 'unmatched/duplicate frozen entry marker')
        record = by_marker[marker]
        for name in ('idReference', 'abiReference', 'layoutReference'):
            require(record[name] == entry[name], 'frozen ENTRY/SPEC association: ' + name)
        record['route'] = entry['route']
    definitions, rest = declarations(root / 'profile_entries.rs')
    require(not rest.strip() and set(definitions) == {'PINNED_PROFILE_ENTRIES'}, 'frozen profile registry grammar')
    registry = [reference(item, 'registry item').removeprefix('super::') for item in definitions['PINNED_PROFILE_ENTRIES']]
    require(len(registry) == len(set(registry)) == len(records) == len(entries) == 2831, 'frozen profile completeness')
    require(set(registry) == entries.keys(), 'frozen profile registry entries')
    constants = (root / 'mod.rs').read_text()
    require(re.search(r'PINNED_MODULE_ID: u64 = 0x4646_585f_4d41_494e;', constants) is not None, 'frozen module constant')
    return records
