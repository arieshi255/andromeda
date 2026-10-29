#!/usr/bin/env python3
"""Export only the three proven emitted event bindings; preserve the frozen API."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from candidate_rust import parse_metadata, require


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def export(candidate: Path, ir_path: Path, output: Path):
    identifiers = {'5798e28e9281': 'instance_5798e28e92', 'bd062a609896': 'tick_bd062a6098',
                   '21b1ff199ed6': 'get_agent_by_internal_id_21b1ff199e'}
    native = candidate / 'rust/src/native'
    metadata = native / 'candidate_metadata.rs'
    parsed = parse_metadata(metadata.read_text())
    require({r['marker'] for r in parsed.values()} == {'Binding_' + k for k in identifiers},
            'event supplement must contain exactly the three selected bindings')
    require(not output.exists(), 'event binding destination must be new')
    methods = []
    source_hashes = {str(metadata): sha(metadata), str(native / 'candidate_hooks.rs'): sha(native / 'candidate_hooks.rs')}
    for marker, name in identifiers.items():
        matches = []
        for path in native.joinpath('client').rglob('*.rs'):
            text = path.read_text()
            for item in text.split('// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__'):
                if 'pub unsafe fn ' + name + '<' in item:
                    require('Binding_' + marker in item, 'generated method/spec association changed')
                    matches.append(item.strip())
                    source_hashes[str(path)] = sha(path)
        require(len(matches) == 1, 'selected emitted method must be unique: ' + name)
        methods.append(matches[0].replace('crate::native::candidate_metadata', 'crate::native::event_bindings::metadata'))
    ir = json.loads(ir_path.read_text())
    members = {m['id']: m for m in ir['members']}
    fields = {
        'FRAMEWORK_UI_MODULE_OFFSET': 'FFXIV.Client.System.Framework.Framework.UIModule',
        'UI_MODULE_INTERFACE_OFFSET': 'FFXIV.Client.UI.UIModule.UIModuleInterface',
        'LOBBY_AGENT_INTERFACE_OFFSET': 'FFXIV.Client.UI.Agent.AgentLobby.AgentInterface',
        'LOBBY_LOGOUT_INTERFACE_OFFSET': 'FFXIV.Client.UI.Agent.AgentLobby.LogoutCallbackInterface',
        'GAME_OBJECT_ARRAYS_OFFSET': 'FFXIV.Client.Game.Object.GameObjectManager.Objects',
        'INDEX_SORTED_OFFSET': 'FFXIV.Client.Game.Object.GameObjectManager.ObjectArrays._indexSorted',
        'CONDITION_FLAGS_OFFSET': 'FFXIV.Client.Game.Conditions._flags'
    }
    projections = []
    for constant, name in fields.items():
        member = members['F:FFXIVClientStructs.' + name]
        require(member['fieldOffsetVerified'] and type(member['fieldOffset']) is int, 'unverified pointer projection')
        projections.extend(['/// ' + member['id'], f'pub const {constant}: usize = {member["fieldOffset"]};'])
    flags = members['F:FFXIVClientStructs.FFXIV.Client.Game.Conditions._flags']
    require(flags['fixedLength'] == 112, 'condition flag selection changed')
    projections.append('pub const CONDITION_FLAG_COUNT: usize = 112;')
    output.mkdir(parents=True)
    output.joinpath('metadata.rs').write_text(metadata.read_text().replace(
        '//! Isolated additive candidate metadata; never registered by the frozen profile.',
        '//! Generated additive event bindings; frozen binding metadata remains unchanged.').replace('CANDIDATE_ENTRIES', 'EVENT_ENTRIES'))
    output.joinpath('hooks.rs').write_text((native / 'candidate_hooks.rs').read_text().replace(
        'crate::native::candidate_metadata', 'crate::native::event_bindings::metadata'))
    output.joinpath('methods.rs').write_text('//! Selected generated native methods.\n\n' + '\n\n'.join(methods) + '\n')
    output.joinpath('projections.rs').write_text('//! Generated source offsets for original-address projections, never by-value receivers.\n\n' + '\n'.join(projections) + '\n')
    output.joinpath('provenance.json').write_text(json.dumps({
        'schema': 'andromeda.event-binding-export.v1', 'sourceCommit': 'cbc865fb8a24b434db4437daa565e024e4285f7b',
        'irSha256': sha(ir_path), 'exporterSha256': sha(Path(__file__)),
        'selectedMarkers': list(identifiers), 'inputFiles': source_hashes
    }, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', type=Path, required=True)
    parser.add_argument('--ir', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    export(args.candidate.resolve(), args.ir.resolve(), args.output.resolve())
