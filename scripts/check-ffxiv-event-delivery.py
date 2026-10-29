#!/usr/bin/env python3
"""Offline Win64/Wine proof of typed delivery, host scheduling and the C example."""
import argparse
import hashlib
import importlib.util
import json
import os
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--cargo-target', type=Path, required=True)
    parser.add_argument('--wine-prefix', type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    spec = importlib.util.spec_from_file_location('runner', ROOT / 'scripts/ffxiv-api-fixtures/run-event-native.py')
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    helper.require(not (out / 'execution.json').exists(), 'No automatic retry')
    helper.require(args.wine_prefix.is_dir(), 'Prepared Wine prefix required')
    overrides = {'CARGO_INCREMENTAL': '0', 'CARGO_NET_OFFLINE': 'true', 'CARGO_BUILD_JOBS': '1',
                 'CARGO_PROFILE_DEV_DEBUG': '0', 'CARGO_PROFILE_TEST_DEBUG': '0',
                 'CARGO_TARGET_DIR': str(args.cargo_target.resolve()), 'WINEPREFIX': str(args.wine_prefix.resolve()),
                 'WINEDEBUG': '-all', 'TMPDIR': '/tmp/opencode'}
    env = dict(os.environ, **overrides)
    ledger = []
    def run(name, command, limit=90):
        return helper.run(command, name, limit, env, out, ledger)
    files = []
    for root in ['andromeda-adapter-ffxiv', 'andromeda-ffxiv-api', 'andromeda-common', 'andromeda-lib', 'andromeda-abi', 'andromeda-native', 'examples/plugins/ffxiv-events']:
        files += [p for p in (ROOT / root).rglob('*') if p.is_file() and p.suffix in ('.rs', '.c', '.h', '.toml', '.json')]
    files += [ROOT / 'Cargo.lock', ROOT / 'Cargo.toml', Path(__file__).resolve(), ROOT / 'scripts/ffxiv-api-fixtures/event_producer.c']
    before = {str(p.relative_to(ROOT)): helper.digest(p) for p in sorted(files)}
    (out / 'inputs-before.json').write_text(json.dumps(before, indent=2) + '\n')
    run('native-fixture-build', ['x86_64-w64-mingw32-gcc','-std=c11','-O2','-Wall','-Wextra','-Werror','-shared','-static-libgcc',str(ROOT/'scripts/ffxiv-api-fixtures/event_producer.c'),'-o',str(out/'event-producer.dll')],30)
    run('example-build', ['x86_64-w64-mingw32-gcc','-std=c11','-O2','-Wall','-Wextra','-Werror','-shared','-static-libgcc','-I'+str(ROOT/'andromeda-abi/include'),'-I'+str(ROOT/'andromeda-ffxiv-api/include'),str(ROOT/'examples/plugins/ffxiv-events/plugin.c'),'-o',str(out/'andromeda_ffxiv_events.dll')],30)
    env['ANDROMEDA_EVENT_PRODUCER_DLL'] = run('native-path',['winepath','-w',str(out/'event-producer.dll')],30).strip()
    env['ANDROMEDA_FFXIV_EVENTS_PLUGIN'] = run('example-path',['winepath','-w',str(out/'andromeda_ffxiv_events.dll')],30).strip()
    (out / 'environment.json').write_text(json.dumps({**overrides, **{k:env[k] for k in ('ANDROMEDA_EVENT_PRODUCER_DLL','ANDROMEDA_FFXIV_EVENTS_PLUGIN')}},indent=2)+'\n')
    built=run('gnu-build',['cargo','test','-p','andromeda-ffxiv-api','-p','andromeda-adapter-ffxiv','-p','andromeda-lib','--features','andromeda-lib/ffxiv','--lib','--no-run','--offline','--locked','--target','x86_64-pc-windows-gnu','--message-format=json'],450)
    artifacts=[json.loads(line) for line in built.splitlines() if line.startswith('{')]
    binaries={a['target']['name']:a['executable'] for a in artifacts if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test')}
    cases=[('rust-abi','andromeda_ffxiv_api','client_state::tests::windows_x64_client_state_layout','FFXIV_CLIENT_STATE_ABI_BODY_DONE',False),
           ('typed-service','andromeda_adapter_ffxiv','events::delivery::tests::','FFXIV_DELIVERY_FIFO_BODY_DONE',False),
           ('real-example','andromeda_adapter_ffxiv','events::integration_tests::real_hooks_acquire_receivers_on_tick_and_queue_copied_events','FFXIV_DELIVERY_EXAMPLE_BODY_DONE',True),
           ('host-manager','andromeda','plugins::loader::tests::event_tests::adapter_events_share_budget_and_close_before_stop_and_quarantine','ADAPTER_EVENT_HOST_BODY_DONE',False),
           ('shared-budget','andromeda','plugins::loader::event_budget::tests::shared_budget_alternates_sources_and_empty_lane_yields','test result: ok. 1 passed;',False)]
    for name,package,test,marker,ignored in cases:
        command=['wine',binaries[package],test,'--nocapture','--test-threads=1']
        if not test.endswith('::'): command.append('--exact')
        if ignored: command.append('--ignored')
        text=run(name,command)
        helper.require(marker in text and '0 failed;' in text and 'running 0 tests' not in text, name+' body not established')
    for name,package in [('adapter-full','andromeda_adapter_ffxiv'),('host-full','andromeda')]:
        text=run(name,['wine',binaries[package],'--nocapture','--test-threads=1'])
        # Existing host tests deliberately execute a zero-test child as a
        # negative control. Judge the final parent summary, not child text.
        summaries = re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed;', text, re.M)
        helper.require(bool(summaries) and int(summaries[-1][0]) > 0 and summaries[-1][1] == '0', name+' parent tests failed')
    text=run('zero-test',['wine',binaries['andromeda_adapter_ffxiv'],'absent_delivery_test','--exact','--nocapture'])
    helper.require('running 0 tests' in text and 'FFXIV_DELIVERY_EXAMPLE_BODY_DONE' not in text,'zero-test control failed')
    after={str(p.relative_to(ROOT)):helper.digest(p) for p in sorted(files)}
    (out/'inputs-after.json').write_text(json.dumps(after,indent=2)+'\n')
    helper.require(before==after,'Inputs changed during proof')
    result={'status':'PASS','realExampleBody':True,'installedNativeHooks':True,'hostManagerBody':True,'zeroTestRejected':True,'inputsUnchanged':True,
            'binaryHashes':{name:helper.digest(Path(path)) for name,path in binaries.items()},'exampleSha256':helper.digest(out/'andromeda_ffxiv_events.dll'),
            'limits':['Controlled Wine execution, not live FFXIV/native Windows','No deployment or DLL unloading claim']}
    (out/'result.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))


if __name__=='__main__':
    main()
