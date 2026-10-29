"""Parse the candidate emitter's Rust data grammar without invoking the emitter.

Unknown syntax, duplicate items and unconsumed tokens fail closed. This parser
checks data correspondence, not native ABI execution or profile authorization.
"""
from __future__ import annotations

import json
import re


class ContractError(ValueError):
    pass


TOKEN = re.compile(r'\s+|"(?:\\.|[^"\\])*"|0x[0-9a-fA-F_]+(?:u\d+|i\d+)?|\d+(?:u\d+|i\d+)?|[A-Za-z_]\w*|::|[(){}\[\],.:&-]')


class Expression:
    def __init__(self, text: str):
        self.tokens = []
        position = 0
        while position < len(text):
            token = TOKEN.match(text, position)
            if token is None:
                raise ContractError(f"unknown Rust token at {text[position:position + 40]!r}")
            position = token.end()
            if not token.group().isspace():
                self.tokens.append(token.group())
        self.position = 0

    def take(self, expected: str | None = None) -> str:
        if self.position >= len(self.tokens):
            raise ContractError("unexpected end of Rust expression")
        value = self.tokens[self.position]
        if expected is not None and value != expected:
            raise ContractError(f"expected {expected!r}, got {value!r}")
        self.position += 1
        return value

    def peek(self) -> str | None:
        return self.tokens[self.position] if self.position < len(self.tokens) else None

    def sequence(self, end: str) -> list:
        values = []
        while self.peek() != end:
            values.append(self.value())
            if self.peek() != end:
                self.take(',')
        self.take(end)
        return values

    def value(self):
        token = self.take()
        if token == '&':
            value = self.value()
        elif token == '-':
            value = -self.value()
        elif token == '[':
            value = self.sequence(']')
        elif token.startswith('"'):
            value = json.loads(token)
        elif token[0].isdigit():
            value = int(re.sub(r'(?:u|i)\d+$', '', token).replace('_', ''), 0)
        elif re.fullmatch(r'[A-Za-z_]\w*', token):
            path = token
            while self.peek() == '::':
                self.take('::')
                path += '::' + self.take()
            if self.peek() == '(':
                self.take('(')
                value = ('call', path, self.sequence(')'))
            elif self.peek() == '{':
                self.take('{')
                fields = {}
                while self.peek() != '}':
                    key = self.take()
                    if key in fields:
                        raise ContractError('duplicate struct field: ' + key)
                    self.take(':')
                    fields[key] = self.value()
                    if self.peek() != '}':
                        self.take(',')
                self.take('}')
                value = ('struct', path, fields)
            else:
                value = ('name', path)
        else:
            raise ContractError('unexpected Rust expression: ' + token)
        while self.peek() == '.':
            self.take('.')
            name = self.take()
            self.take('(')
            value = ('method', value, name, self.sequence(')'))
        return value

    def parse(self):
        value = self.value()
        if self.peek() is not None:
            raise ContractError('unconsumed Rust expression')
        return value


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ContractError(message)


def call(value, name: str, count: int) -> list:
    require(isinstance(value, tuple) and value[:2] == ('call', name), 'expected call: ' + name)
    require(len(value[2]) == count, 'argument count: ' + name)
    return value[2]


def method(value, name: str):
    require(isinstance(value, tuple) and value[0] == 'method' and value[2] == name and len(value[3]) == 1, 'expected method: ' + name)
    return value[1], value[3][0]


def enum(value, prefix: str, choices: dict):
    require(isinstance(value, tuple) and value[0] == 'name', 'expected enum: ' + prefix)
    require(value[1].startswith(prefix + '::'), 'enum namespace: ' + prefix)
    name = value[1][len(prefix) + 2:]
    require(name in choices, 'unknown enum variant: ' + value[1])
    return choices[name]


def carrier(value) -> dict:
    if value == ('name', 'ValueCarrier::Pointer'):
        return {'kind': 'pointer', 'width': 8, 'alignment': None}
    if value == ('name', 'ValueCarrier::Void'):
        return {'kind': 'void', 'width': None, 'alignment': None}
    for name, kind in [('Integer', 'integer'), ('Float', 'float')]:
        if isinstance(value, tuple) and value[:2] == ('call', 'ValueCarrier::' + name):
            width, = call(value, 'ValueCarrier::' + name, 1)
            return {'kind': kind, 'width': width, 'alignment': None}
    require(isinstance(value, tuple) and value[:2] == ('struct', 'ValueCarrier::Aggregate'), 'unknown carrier')
    require(set(value[2]) == {'size', 'align'}, 'aggregate fields')
    return {'kind': 'aggregate', 'width': value[2]['size'], 'alignment': value[2]['align']}


def abi(value) -> dict:
    value, digest = method(value, 'with_compiled_contract_hash')
    value, callbacks = method(value, 'with_callbacks')
    require(callbacks == [], 'selected bindings must have no callbacks')
    convention, receiver, hidden, arguments, result = call(value, 'AbiContract::new', 5)
    require(convention == ('name', 'CallingConvention::Win64'), 'calling convention')
    require(isinstance(digest, list) and len(digest) == 32 and all(type(b) is int and 0 <= b <= 255 for b in digest), 'contract hash bytes')
    return {'convention': 'win64', 'receiver': enum(receiver, 'ReceiverPlacement', {'None': 'none', 'FirstArgument': 'first-argument'}),
            'hiddenReturn': enum(hidden, 'HiddenReturn', {'None': 'none', 'SretSecond': 'sret-second', 'MemberThisFirst': 'member-this-first'}),
            'arguments': [carrier(v) for v in arguments], 'result': carrier(result), 'compiledContractHash': bytes(digest).hex()}


def layout(value) -> dict:
    value, fields = method(value, 'with_fields')
    schema, size, alignment, stride = call(value, 'LayoutContract::new', 4)
    result = []
    for field in fields:
        offset, width, align, step, kind = call(field, 'FieldContract::new', 5)
        result.append({'offset': offset, 'width': width, 'alignment': align, 'stride': step,
                       'kind': enum(kind, 'FieldKind', {v: v.lower() for v in ('Pointer', 'Integer', 'Float', 'Bytes', 'Aggregate')})})
    return {'schemaId': schema, 'pointeeSize': size, 'pointeeAlignment': alignment, 'stride': stride, 'fields': result}


def route(value) -> dict:
    require(isinstance(value, tuple) and value[0] == 'call' and len(value[2]) == 1, 'route expression')
    kind = {'BindingRoute::Virtual': 'virtual', 'BindingRoute::Direct': 'member', 'BindingRoute::Static': 'static-address'}.get(value[1])
    require(kind is not None, 'unknown route')
    body = value[2][0]
    name = {'virtual': 'VirtualRoute', 'member': 'DirectRoute', 'static-address': 'StaticRoute'}[kind]
    require(isinstance(body, tuple) and body[:2] == ('struct', name), 'route body')
    fields = body[2]
    keys = {'module_id', 'slot', 'receiver_adjustment', 'domain'} if kind == 'virtual' else {'module_id', 'signature', 'indirection', 'length'} if kind == 'static-address' else {'module_id', 'signature', 'domain'}
    require(set(fields) == keys, 'route field membership')
    result = {'bindingKind': kind, 'moduleId': fields['module_id']}
    if kind == 'virtual':
        result.update(vtableSlot=fields['slot'], receiverAdjustment=fields['receiver_adjustment'])
    else:
        signature = fields['signature']
        follow = None
        if isinstance(signature, tuple) and signature[0] == 'method':
            signature, follow = method(signature, 'with_follow')
        data, mask = call(signature, 'Signature::new', 2)
        result.update(bytes=data, mask=mask, autoRelativeFollow=follow == ('name', 'RelativeFollow::Auto'), relativeFollowOffsets=[])
        if follow is not None and follow != ('name', 'RelativeFollow::Auto'):
            require(isinstance(follow, tuple) and follow[:2] == ('struct', 'RelativeFollow::Explicit') and set(follow[2]) == {'offsets'}, 'relative follow')
            result['relativeFollowOffsets'] = follow[2]['offsets']
        if kind == 'static-address':
            result.update(staticIndirection=enum(fields['indirection'], 'StaticIndirection', {'Pointer': True, 'Address': False}), length=fields['length'])
    if kind != 'static-address':
        result['domain'] = enum(fields['domain'], 'TargetDomain', {'MainExecutable': 'MainExecutable', 'AnyExecutable': 'AnyExecutable'})
    return result


def parse_metadata(text: str) -> dict[str, dict]:
    text = re.sub(r'(?m)^\s*//[^\n]*\n?', '', text)
    text = re.sub(r'#!\[allow\([^]]*\)\]', '', text)
    text = re.sub(r'use crate::native::support::\{[^}]+\};', '', text)
    definitions = {}
    pattern = re.compile(r'pub\s+(?:const|static)\s+(\w+)\s*:[^=]+?=\s*(.*?);', re.S)
    for match in pattern.finditer(text):
        name, value = match.groups()
        require(name not in definitions, 'duplicate Rust item: ' + name)
        definitions[name] = Expression(value).parse()
    text = pattern.sub('', text)
    markers = re.findall(r'pub struct (Binding_[a-f0-9]{12});', text)
    require(len(markers) == len(set(markers)), 'duplicate binding marker')
    text = re.sub(r'pub struct Binding_[a-f0-9]{12};', '', text)
    impls = re.findall(r'impl Binding for Binding_([a-f0-9]{12})\s*\{\s*const SPEC: BindingSpec = SPEC_([a-f0-9]{12});\s*\}', text)
    require(sorted(a for a, b in impls if a == b) == sorted(m.removeprefix('Binding_') for m in markers), 'Binding/SPEC linkage')
    text = re.sub(r'impl Binding for Binding_[a-f0-9]{12}\s*\{\s*const SPEC: BindingSpec = SPEC_[a-f0-9]{12};\s*\}', '', text)
    require(not text.strip(), 'unparsed candidate Rust declarations')
    records = {}
    for marker in markers:
        suffix = marker.removeprefix('Binding_')
        identifier = call(definitions.pop('ID_' + suffix), 'BindingId::new', 4)
        namespace, type_name, member_name, logical_id = identifier
        require(logical_id not in records, 'duplicate binding ID')
        convention = abi(definitions.pop('ABI_' + suffix))
        native_layout = layout(definitions.pop('LAYOUT_' + suffix))
        id_ref, kind, abi_ref, layout_ref = call(definitions.pop('SPEC_' + suffix), 'BindingSpec::new', 4)
        require([id_ref, abi_ref, layout_ref] == [('name', p + suffix) for p in ('ID_', 'ABI_', 'LAYOUT_')], 'SPEC references')
        entry_id, entry_abi, entry_layout, native_route = call(definitions.pop('ENTRY_' + suffix), 'BindingEntry::new', 4)
        require([entry_id, entry_abi, entry_layout] == [id_ref, abi_ref, layout_ref], 'ENTRY references')
        records[logical_id] = {'marker': marker, 'namespace': namespace, 'typeName': type_name, 'memberName': member_name,
                               'overload': logical_id, 'abi': convention, 'layout': native_layout, 'route': route(native_route),
                               'bindingKind': enum(kind, 'BindingKind', {'Direct': 'member', 'Virtual': 'virtual', 'Static': 'static-address'})}
    entries = definitions.pop('CANDIDATE_ENTRIES')
    require(entries == [('name', 'ENTRY_' + m.removeprefix('Binding_')) for m in markers], 'candidate entry registry membership/order')
    require(not definitions, 'unknown candidate metadata items')
    return records
