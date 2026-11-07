# Phase 2 acceptance — 2026-11-06

**Complete for the scoped capability/lifecycle gate.** Final implementation and
acceptance review were completed inline. Earlier NO-GO evidence gaps are closed
by the executed tests below, not by separate synthetic positive claims.

## Coordination and authority

- Registry `Published` records retain provider, adapter owner, and immutable
  `BuildIdentity`; lookup retains the complete record across withdrawal.
  Provider-owned session/generation checks remain authoritative for cached calls.
- The host `Session` owns optional data attachment and normal-stop coordination.
  `begin_service_drain` closes every service lane before checking close results;
  `session_quiescent` polls every lane before allowing Stop. Optional data is
  outside mandatory `EventDrainGroup` activation.
- Common/native ABI admission covers the final plugin-memory write. Host logging
  and querying retain admission, with only the topmost synchronous same-session
  Stop exception. Denied unadmitted queries leave outputs untouched.
- Route-local hook failures close dependent capability admission. Shared-authority
  and invariant failures still quarantine the adapter. Callback-reachable
  cancellation and installer rollback retain owners without backend teardown.
- `capability-fixture = ["ffxiv", "host-test-seam"]` explicitly enables the
  combined fixture. The concrete bridge is in `composition.rs`; production
  factory selection does not call Wine fixture admission. Default core isolation
  and opt-in production compilation both pass.

## Executed capability matrix

`same_host_session_keeps_independent_capabilities_through_local_failure` ran
with `--ignored --nocapture --test-threads=1`, rather than merely compiling.
Its single session exercised the real installed sheet provider, native C
transport with controlled endpoints, common memory, UI lookup, and ordinary
egui plugin frames:

| Stage | Observed result |
| --- | --- |
| Positive | `World` row 21 = `Ravana`; native results 17 and 27; memory copies four bytes; frame advances |
| Native alpha closes | Cached alpha returns stale without endpoint dispatch; real data, beta native, common memory, and frame continue |
| Wrong sheet generation | Generation 42 returns stale; generation 41 still reads `Ravana` |
| Data marker retires | Cached data returns not-ready; beta native, common memory, and frame continue |
| Native generation changes | Old context returns stale; newly opened context succeeds; foreign session returns revoked |
| Stop | Stop count is exactly one; cached data/native/common calls return revoked; denied common outputs stay unchanged; provider owner remains retained |

Additional gates cover failure propagation and callback lifetime:

| Test | Evidence |
| --- | --- |
| `production_chat_install_fault_closes_owner_but_keeps_native_and_common_alive` | Controlled no-change backend failure passes through the production adapter installation path; dependent command owner closes while independent services survive |
| `enable_failure_keeps_original_owner_and_blocks_replacement_without_backend_work` | Generic installer backend enable failure retains original returning 41 and its owner; create=1, enable=1, disable=0, remove=0; replacement blocked |
| `native_session_stays_admitted_after_dispatch_until_final_output_store` | After dispatch completes, closing admission remains nonquiescent until the final result store returns |
| `normal_stop_waits_for_native_output_tail_and_then_stops_once` | Held native operation defers Stop; output completes before Stop=1; peer owner retained |
| `contended_close_and_poll_return_without_waiting_and_poison_is_fault` | Contention returns pending, poison returns fault, quiescence polling does not wait |
| Actual host callback pointer tests | Worker logging admitted before close and denied afterward; unscoped query denied without output mutation; scoped Stop succeeds; nested scope cannot inherit exception |

The combined test retains a weak provider witness after local strong fixture
owners are dropped. The host/registry resident ownership keeps it alive after
Stop. Installer retention is independently observed after an actual controlled
enable error; uncertain creation is not treated as proof of a safe trampoline.

## Thread trace and ordinary frame continuity

`runtime.log` records:

- `NATIVE_THREAD_TRACE native=ThreadId(110) render=ThreadId(107)
  held-stop=0 drained-stop=1` from the host command test.
- `LIFECYCLE_THREAD_TRACE render_a=ThreadId(107) render_b=ThreadId(133)`;
  lifecycle delivery moves to owner B, adapter delivery follows the explicit
  handoff, stale UI draws remain zero, and Stop follows closure.
- Framework, interception, and object-lifecycle body markers confirm deferred
  Stop, original-call lifetime, and healthy peer progress.
- The combined test's positive and both local-failure stages each assert actual
  ordinary plugin frame-count advancement; its final body marker records
  `stop=1 retained=true render=ThreadId(2)`.

Thread IDs are run-local observations. No implicit Present-to-native dispatch
bridge was introduced.

## Final validation and reproducibility

Archive: `/tmp/opencode/phase2-completion/`.

| Gate | Result |
| --- | --- |
| `cargo check --workspace --offline --locked` | Pass, configured Windows GNU target |
| `cargo check -p andromeda-lib --features ffxiv --offline --locked` | Pass |
| Common Wine suite | 164 passed, 0 failed |
| Adapter Wine suite | 211 passed, 0 failed, 29 ignored |
| Runtime Wine suite | 252 passed, 0 failed, 1 ignored, 4 filtered |
| Explicit combined fixture | 1 passed, body markers observed |
| Explicit installed sheet-provider fixtures | 5 passed |
| Formatting, architecture, core isolation, diff check | Pass |

`commands.json` records exact commands, CWD, exits, durations, and raw-log hashes.
`environment.json`, `toolchain.log`, and `wine.log` record the environment,
read-only data marker hash, and tool versions. `source-sha256.json`,
`worktree.diff`, and `test-binaries-sha256.json` identify the tested sources and
four executed Windows test binaries. `run.py` is the reproducible command runner.
`completion-manifest.json` records final acceptance-document hashes and confirms
the tested source hashes still match after documentation updates.

All tests explicitly target `x86_64-pc-windows-gnu` and run serialized under the
configured Wine runner. Installed-data tests use the approved read-only root
`/home/mimi/.xlcore/ffxiv/game` (parent of the approved `sqpack/` directory).
The marker retirement is an in-memory override, not a game-file modification.
Zero-test child invocations in runtime output are not positive execution evidence;
the fresh-process preinit/publication cases have their own completed body markers.

### Exclusions and claim boundary

Four unstaged DLL tests remain excluded: Discordbridge chat, the Rust SDK native
command DLL, and two tests matching `real_publisher_and_consumer_dlls`. The
feature-dependent `real_normal_stop_retries_after_broker_state_lock_contention`
is also named in the skip list and is not claimed passing. Other ignored adapter
and runtime fixtures are not counted as passing; only the explicitly executed
combined and five sheet fixtures earn their separate results.

This proves controlled Windows/Wine capability isolation, lifecycle/drain,
retention, and real installed-data continuity. It does not authorize or prove
live FFXIV native dispatch, injection, or deployment. The generic C ABI and
game-neutral core remain preserved; selected-family evolution stays in Phase 3.
