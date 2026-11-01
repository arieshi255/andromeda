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
    parser.add_argument('--focused-host', action='store_true', help='Run affected plugin-loader tests, not unrelated Wine clipboard/UI fixtures')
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
    fixture_names = ['event_producer.c','framework_client.c','interception_client.c','object_lifecycle_client.c','agent_lifecycle_client.c','addon_lifecycle_producer.c','addon_lifecycle_client.c','addon_initialization_source.c','addon_initialization_client.c','condition_client.c']
    files += [ROOT / 'Cargo.lock', ROOT / 'Cargo.toml', Path(__file__).resolve(), *[ROOT/'scripts/ffxiv-api-fixtures'/name for name in fixture_names],ROOT/'scripts/ffxiv-api-fixtures/lifecycle_binding_fixture.c']
    before = {str(p.relative_to(ROOT)): helper.digest(p) for p in sorted(files)}
    (out / 'inputs-before.json').write_text(json.dumps(before, indent=2) + '\n')
    run('native-fixture-build', ['x86_64-w64-mingw32-gcc','-std=c11','-O2','-Wall','-Wextra','-Werror','-shared','-static-libgcc','-I'+str(ROOT/'andromeda-abi/include'),'-I'+str(ROOT/'andromeda-ffxiv-api/include'),*[str(ROOT/'scripts/ffxiv-api-fixtures'/name) for name in fixture_names],'-o',str(out/'event-producer.dll')],30)
    run('lifecycle-binding-build',['x86_64-w64-mingw32-gcc','-std=c11','-O2','-Wall','-Wextra','-Werror','-shared','-static-libgcc',str(ROOT/'scripts/ffxiv-api-fixtures/lifecycle_binding_fixture.c'),str(ROOT/'scripts/ffxiv-api-fixtures/addon_initialization_source.c'),'-o',str(out/'lifecycle-bindings.dll')],30)
    run('example-build', ['x86_64-w64-mingw32-gcc','-std=c11','-O2','-Wall','-Wextra','-Werror','-DANDROMEDA_EXAMPLE_FIXTURE','-shared','-static-libgcc','-I'+str(ROOT/'andromeda-abi/include'),'-I'+str(ROOT/'andromeda-ffxiv-api/include'),str(ROOT/'examples/plugins/ffxiv-events/plugin.c'),'-o',str(out/'andromeda_ffxiv_events.dll')],30)
    env['ANDROMEDA_EVENT_PRODUCER_DLL'] = run('native-path',['winepath','-w',str(out/'event-producer.dll')],30).strip()
    env['ANDROMEDA_FFXIV_EVENTS_PLUGIN'] = run('example-path',['winepath','-w',str(out/'andromeda_ffxiv_events.dll')],30).strip()
    env['ANDROMEDA_LIFECYCLE_BINDING_DLL'] = run('binding-path',['winepath','-w',str(out/'lifecycle-bindings.dll')],30).strip()
    (out / 'environment.json').write_text(json.dumps({**overrides, **{k:env[k] for k in ('ANDROMEDA_EVENT_PRODUCER_DLL','ANDROMEDA_FFXIV_EVENTS_PLUGIN','ANDROMEDA_LIFECYCLE_BINDING_DLL')}},indent=2)+'\n')
    built=run('gnu-build',['cargo','test','-p','andromeda-native','-p','andromeda-abi','-p','andromeda-common','-p','andromeda-ffxiv-api','-p','andromeda-adapter-ffxiv','-p','andromeda-lib','--features','andromeda-lib/ffxiv','--lib','--no-run','--offline','--locked','--target','x86_64-pc-windows-gnu','--message-format=json'],450)
    artifacts=[json.loads(line) for line in built.splitlines() if line.startswith('{')]
    binaries={a['target']['name']:a['executable'] for a in artifacts if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('profile',{}).get('test')}
    cases=[('rust-abi','andromeda_ffxiv_api','client_state::tests::windows_x64_client_state_layout','FFXIV_CLIENT_STATE_ABI_BODY_DONE',False),
           ('virtual-table','andromeda_common','services::virtual_tables::tests::','VIRTUAL_TABLE_NATIVE_BODY_DONE',False),
           ('lifecycle-binding-native','andromeda_adapter_ffxiv','events::lifecycle_binding_fixture::actual_selected_wrappers_and_enum_hook_types_call_c_originals','LIFECYCLE_BINDINGS_NATIVE_BODY_DONE',True),
           ('initialization-binding-native','andromeda_adapter_ffxiv','events::lifecycle_binding_fixture::selected_static_table_prepares_initialize_without_fabricated_receiver','ADDON_INITIALIZATION_BINDING_BODY_DONE',True),
           ('idle-native','andromeda_adapter_ffxiv','events::idle_fixture::no_subscribers_preserve_native_input_and_avoid_discovery_work','IDLE_LIFECYCLE_NO_SUBSCRIBER_BODY_DONE',True),
           ('framework-abi','andromeda_abi','framework::tests::windows_x64_framework_layout','FRAMEWORK_ABI_BODY_DONE',False),
           ('framework-service','andromeda_common','framework::tests::','FRAMEWORK_QUIESCENCE_BODY_DONE',False),
           ('interception-abi','andromeda_abi','interception::tests::windows_x64_interception_layout','INTERCEPTION_ABI_BODY_DONE',False),
           ('interception-service','andromeda_common','interception::tests::','INTERCEPTION_TRANSACTIONS_BODY_DONE',False),
           ('object-lifecycle-abi','andromeda_abi','object_lifecycle::tests::windows_x64_object_lifecycle_layout','OBJECT_LIFECYCLE_ABI_BODY_DONE',False),
           ('object-lifecycle-service','andromeda_common','object_lifecycle::tests::','OBJECT_LIFECYCLE_FILTER_BODY_DONE',False),
           ('typed-service','andromeda_adapter_ffxiv','events::delivery::tests::','FFXIV_DELIVERY_FIFO_BODY_DONE',False),
           ('real-example','andromeda_adapter_ffxiv','events::integration_tests::real_hooks_acquire_receivers_on_tick_and_queue_copied_events','FFXIV_DELIVERY_EXAMPLE_BODY_DONE',True),
           ('host-manager','andromeda','plugins::loader::tests::event_tests::adapter_events_share_budget_and_close_before_stop_and_quarantine','ADAPTER_EVENT_HOST_BODY_DONE',False),
           ('framework-host','andromeda','plugins::loader::tests::framework_tests::native_callbacks_defer_stop_without_blocking_render_and_fail_closed','FRAMEWORK_HOST_BODY_DONE',False),
           ('interception-host','andromeda','plugins::loader::tests::interception_tests::interception_uses_other_engine_registry_and_defers_stop_during_native_callback','INTERCEPTION_HOST_BODY_DONE',False),
           ('object-lifecycle-host','andromeda','plugins::loader::tests::object_lifecycle_tests::other_engine_lifecycle_holds_session_through_original_and_faults_peer_services','OBJECT_LIFECYCLE_HOST_BODY_DONE',False),
           ('shared-budget','andromeda','plugins::loader::event_budget::tests::shared_budget_alternates_sources_and_empty_lane_yields','test result: ok. 1 passed;',False)]
    for name,package,test,marker,ignored in cases:
        command=['wine',binaries[package],test,'--nocapture','--test-threads=1']
        if not test.endswith('::'): command.append('--exact')
        if ignored: command.append('--ignored')
        text=run(name,command)
        helper.require(marker in text and '0 failed;' in text and 'running 0 tests' not in text, name+' body not established')
        if name == 'real-example':
            helper.require('CONDITION_NATIVE_C_BODY_DONE' in text, 'Native condition C consumer body absent')
            helper.require('CONDITION_MISSING_SINGLETON_NATIVE_BODY_DONE' in text, 'Native missing-singleton condition body absent')
            helper.require('FRAMEWORK_NATIVE_BODY_DONE' in text and 'EVENT_STARTUP_WARM_BODY_DONE' in text and 'INTERCEPTION_NATIVE_BODY_DONE' in text, 'Native framework/startup/interception bodies absent')
            helper.require('OBJECT_LIFECYCLE_NATIVE_BODY_DONE' in text, 'Native object lifecycle body absent')
            helper.require('AGENT_LIFECYCLE_NATIVE_BODY_DONE' in text, 'Expanded agent lifecycle body absent')
            helper.require('ADDON_LIFECYCLE_NATIVE_BODY_DONE' in text, 'Expanded addon lifecycle body absent')
            helper.require(all(m in text for m in ['FFXIV_FRAMEWORK_EXAMPLE_BODY_DONE','FFXIV_FRAMEWORK_PENDING_STOP_BODY_DONE','FFXIV_FRAMEWORK_START_ROLLBACK_BODY_DONE']),'Actual example framework/cleanup bodies absent')
            helper.require(all(m in text for m in ['ADDON_FIRST_SETUP_EARLY_BODY_DONE','ADDON_FIRST_SETUP_BETWEEN_BODY_DONE','ADDON_FIRST_SETUP_NATIVE_BODY_DONE']),'First-Setup initialization bodies absent')
        if name == 'framework-service':
            helper.require('FRAMEWORK_CUTOFF_BODY_DONE' in text and 'FRAMEWORK_AFFINITY_BODY_DONE' in text, 'Framework cutoff/affinity bodies absent')
        if name == 'interception-service':
            helper.require(all(marker in text for marker in ['INTERCEPTION_ROLLBACK_BODY_DONE','INTERCEPTION_CUTOFF_BODY_DONE','INTERCEPTION_QUIESCENCE_BODY_DONE']), 'Interception rollback/cutoff/quiescence bodies absent')
        if name == 'object-lifecycle-service':
            helper.require(all(marker in text for marker in ['OBJECT_LIFECYCLE_CUTOFF_BODY_DONE','OBJECT_LIFECYCLE_QUIESCENCE_BODY_DONE']), 'Lifecycle cutoff/quiescence bodies absent')
            helper.require('OBJECT_LIFECYCLE_FINALIZE_BODY_DONE' in text,'PRE-only finalize body absent')
            helper.require('OBJECT_LIFECYCLE_INTEREST_BODY_DONE' in text and 'OBJECT_LIFECYCLE_INTEREST_RACE_BODY_DONE' in text,'Lifecycle idle-interest bodies absent')
    for name,package in [('native-full','andromeda_native'),('abi-full','andromeda_abi'),('common-full','andromeda_common'),('adapter-full','andromeda_adapter_ffxiv'),('host-full','andromeda')]:
        filters = ['plugins::loader::tests::'] if name == 'host-full' and args.focused_host else []
        if filters: name = 'host-loader'
        text=run(name,['wine',binaries[package],*filters,'--nocapture','--test-threads=1'])
        # Existing host tests deliberately execute a zero-test child as a
        # negative control. Judge the final parent summary, not child text.
        summaries = re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed;', text, re.M)
        helper.require(bool(summaries) and int(summaries[-1][0]) > 0 and summaries[-1][1] == '0', name+' parent tests failed')
    text=run('zero-test',['wine',binaries['andromeda_adapter_ffxiv'],'absent_delivery_test','--exact','--nocapture'])
    helper.require('running 0 tests' in text and 'FFXIV_DELIVERY_EXAMPLE_BODY_DONE' not in text,'zero-test control failed')
    after={str(p.relative_to(ROOT)):helper.digest(p) for p in sorted(files)}
    (out/'inputs-after.json').write_text(json.dumps(after,indent=2)+'\n')
    helper.require(before==after,'Inputs changed during proof')
    result={'status':'PASS','realExampleBody':True,'installedNativeHooks':True,'conditionMissingSingletonNativeBody':True,'hostManagerBody':True,'frameworkGenericService':True,'frameworkNativeConsumer':True,'interceptionNativeConsumer':True,'objectLifecycleNativeConsumer':True,'agentLifecyclePhases':16,'addonLifecyclePhases':31,'lifecycleBindingNativePreflight':True,'residentVirtualTables':True,'otherGameHost':True,'hostSuite':'loader-only' if args.focused_host else 'full','zeroTestRejected':True,'inputsUnchanged':True,
            'binaryHashes':{name:helper.digest(Path(path)) for name,path in binaries.items()},'exampleSha256':helper.digest(out/'andromeda_ffxiv_events.dll'),'nativeFixtureSha256':helper.digest(out/'event-producer.dll'),
            'limits':['Controlled Wine execution, not live FFXIV/native Windows','No deployment or DLL unloading claim']}
    result['firstSetupNativeInitialization'] = True
    result['idleLifecycleNativeBypass'] = True
    (out/'result.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))


if __name__=='__main__':
    main()
