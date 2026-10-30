# Native addon lifecycle

The optional `game.object_lifecycle` service exposes **16 addon operations / 31
phases** for routed addons. Finalization is PRE-only. Together with the eight
[agent operations](agent-lifecycle.md), this covers the pinned phase inventory,
not complete Dalamud lifecycle/interception parity. Native initialization now
enrolls new addons before their first Setup, without waiting for discovery ticks.
The generic filtering, native callback scopes and nonblocking stop contract is
in [object-lifecycle.md](object-lifecycle.md).

## Operations

| Operation | AtkUnitBase virtual slot | Payload bytes / contents |
| --- | --- | --- |
| ADDON_SETUP | 49, OnSetup | 16: values/count, zero result; same schema as refresh |
| ADDON_UPDATE | 43, Update | 4: float delta |
| ADDON_DRAW | 44, Draw | None |
| ADDON_FINALIZE | 42, Finalize | None; PRE only |
| ADDON_REQUESTED_UPDATE | 52, OnRequestedUpdate | 16: borrowed number/string array pointers |
| ADDON_REFRESH | 51, OnRefresh; also manager RefreshAddon slot10 | 16: borrowed values/count, actual POST bool result |
| ADDON_RECEIVE_EVENT | 2, inherited AtkEventListener.ReceiveEvent | 24: borrowed event/data pointers, signed parameter, byte event type |
| ADDON_OPEN | 3, Open | 8: depth layer, actual POST bool result |
| ADDON_CLOSE | 4, Close | 4: fire-callback flag, actual POST bool result |
| ADDON_SHOW | 5, Show | 8: flags, disable-show-transition byte (`silence`) |
| ADDON_HIDE | 6, Hide | 8: flags, disable-hide-transition / close-callback bytes (`unknown` / `call_hide_callback`) |
| ADDON_MOVE | 20, OnMove | None |
| ADDON_MOUSE_OVER | 62, OnMouseOver | None |
| ADDON_MOUSE_OUT | 63, OnMouseOut | None |
| ADDON_FOCUS | 37, Focus | None |
| ADDON_FOCUS_CHANGED | 59, OnFocusChange | 1: focus bool |

Rust/C operation IDs and payloads live in `andromeda-ffxiv-api/src/object_lifecycle.rs`
and `include/andromeda_ffxiv_object_lifecycle.h`. Schema bytes/arguments are
read-only callback views. Pointees and normal native APIs remain usable under
their existing thread, type, count and lifetime rules. Argument replacement,
suppression and rollback of native side effects are not provided by lifecycle.

`FINALIZE` advertises generic `PRE_ONLY | RECEIVER_PRE`. POST subscription returns
`AN_STATUS_UNSUPPORTED`; the generic driver never constructs/delivers its POST
event. It retains session participation through the original, but does not read
the receiver afterward. This differs from merely omitting RECEIVER_POST, which
would still permit a POST event with a null receiver.

The manager and direct virtual refresh paths share the existing operation ID.
One outer PRE/original/POST invocation covers a manager→OnRefresh chain: generic
same-object/operation recursion makes the inner route original-only. A direct
OnRefresh call on a routed addon still publishes its own pair. Manager and
virtual results/arguments are preserved.

## Discovery, residency and explicit gaps

`andromeda-adapter-ffxiv/src/events/addon_routes.rs` supplies the concrete bindings
and payloads. `events/addon_initialization.rs` hooks the shared native
AtkUnitBase.Initialize entry, matching the pinned Dalamud initialization path.
The bootstrap worker resolves/installs this hook using only selected table data
and code, before enabling Tick; it invokes no game getter or constructed receiver.
On the actual native initialization call, it enrolls the constructed receiver
before the original can dispatch OnSetup **when addon registrations are open**.
With no addon subscribers it calls the original without shadowing the receiver.
This also covers recreated addons
between ticks. Native name/ID are read only when a lifecycle operation runs.

Framework ticks still reacquire UI/AtkModule/manager, inspect the
current AllLoadedUnitsList (up to 256 entries) and enroll its non-null receivers
only while addon registrations are open.
The manager refresh entry also enrolls its current receiver before delivery.
No worker calls game getters and no native object/ID lifetime cache is added.

Generic `services::virtual_tables` publishes complete resident original/routed
tables before exchanging the receiver vptr. Addons copy **200 entries**, the same
extent assumption used by the pinned Dalamud addon table. Per-slot replacement
preserves aliased code addresses, concrete overrides and untouched derived slots.
Every selected target uses its generated HookBinding and normal profile/domain
checks. Name (up to32 bytes) and numeric ID are copied before PRE.

**The first-Setup discovery gap is closed for the shared native initialization
path while addon registrations are open and the service is active.** Neither a framework tick nor manager refresh
is needed between construction and Setup. Later discovery is idempotent and does
not replay Setup. Existing objects first seen after Setup cannot receive past
events. An arbitrary override that bypasses the shared Initialize entry, foreign
vptr replacement, or failed profile/enrollment still is not a lossless-delivery
guarantee; failed enrollment preserves the original once and logs the failure.

Generated Rust virtual wrappers deliberately resolve recognized same-provider /
generation tables to retained originals, bypassing table events for the directly
requested method. Native subcalls can still traverse hooked code/routed slots
(including Initialize→Setup). Arbitrary foreign shadow replacement / concurrent
vptr mutation is not an established coexistence path. Native caller lifetime and
table-extent assumptions remain in force; no native-fault recovery is implied.

Closing runtime/provider/service admission chains originals without plugins.
Tables, owners and modules remain resident; shutdown never revisits receivers or
restores/frees their tables, even after Finalize. This does not establish unload
safety or confer ownership of game objects.

### Idle performance and input-forwarding regression

No lifecycle registrations now means no per-tick addon/agent discovery and no
new receiver vptr replacement. Already resident tables remain published, but
unsubscribed operations chain their exact original before identity reads or
registration snapshots. Closing an unreleased handle removes its source interest
immediately. A plugin using only `game.framework` does not enable lifecycle
observation or object shadowing.

Controlled GNU/Wine evidence under
`/tmp/opencode/andromeda-idle-lifecycle-regression/` observed10,000 native calls
with zero subscribers: before the fix77.009ms,5,000 identity-getter calls and
unnecessary vptr replacement; after the fix0.031ms,zero identity getters and
unchanged fresh vptrs. Existing resident routes after close took3.607ms for the
same10,000 calls, with no callbacks or identity lookups. These are controlled
workload timings, not a measured live FPS recovery or universal performance bound.

Independent C mouse-down/up/click originals execute unchanged. The idle resident
input path also succeeds with name/ID memory on an inaccessible owned page,
proving those reads are skipped. The reported live title-screen mouse failure
was **not reproduced** by those controlled tests (the baseline forwarded too),
so this evidence does not establish its cause or claim a live input fix. Win32 /
cursor/configuration source is unchanged. Previously published native tables
remain resident: removing a plugin or hot-swapping a DLL is not restoration.

In a subsequent live retest, the user confirmed that this fix resolved both the
FPS loss and the title-screen mouse failure. This is user-reported recovery,
separate from the controlled evidence above; no live profiler trace or independent
mouse-failure reproduction was collected by the agent.

## Narrow binding supplement

The frozen 2,831-entry namespace/profile and C table are unchanged. Two missing
enum-bearing methods are generated separately under `native::lifecycle_bindings`:
AgentInterface.OnGameEvent and AtkEventListener.ReceiveEvent. The adapter's
internal execution profile appends only these two entries alongside the previous
event supplement. It still requires the existing exact-build selection and
per-call runtime/provider/domain checks; no arbitrary slot or policy bypass.

`scripts/ffxiv-api-coverage/lifecycle-selection.v1.json` selects the exact pair.
The candidate emitter's explicit `lifecycle-events-v1` purpose and the independent
Python validator reject other IDs/purposes/carriers/routes. Generation reuses the
verified retained source IR and cached toolchain; cloned FFXIVClientStructs is
read-only and was not built or vendored. Emission, semantic equality, compiled
ABI/C execution and executable authorization remain separate claims.

Initialization additionally uses the exact one-ID selection
`scripts/ffxiv-api-coverage/addon-initialization-selection.v1.json`, purpose
`addon-initialization-v1`. It derives static-table data from the authoritative
VirtualTable attribute and retained measured74-pointer table (592 bytes). It does
not pretend the unsupported generated convenience-property body was a callable:
coverage remains unchanged, and the new entry is `static-data-emitted` only.
The existing frozen Initialize binding b1b8f47102d5 supplies slot41/ABI; no new
callable is emitted. Generic `NativeExecutionContext::prepare_table_hook<B,D>`
requires both selected contracts, bounds the slot by the data span, validates its
executable domain and retains admission. It accepts no fabricated receiver,
arbitrary slot, function address or ABI. One bootstrap data-signature lookup is
added; there is no extra per-tick scan or source-clone build.

## Evidence

`/tmp/opencode/andromeda-addon-lifecycle/` retains commands/CWD/environment,
deadlines/exits, raw diagnostics, source/input and native artifact hashes:

- `metadata-gate/` and `metadata-regressions/`: exact two-ID emission, independent
  source/IR/contract validation, deterministic repeat, four new negative controls
  and the unchanged legacy691 numeric-contract mutations.
- `binding-preflight/`: before addon expansion, both actual generated wrappers
  and raw typed hooks execute independent C originals; negative enum bit patterns,
  pointer arguments, actual receivers, mismatched-carrier rejection and revocation
  are observed. Maintained metadata equals emitted records; wrapper bodies differ
  only in metadata namespace and nonsemantic formatting/comments.
- `native-corrected/` and the final reviewed delivery run: independent C consumers
  observe all31 addon/16 agent phases on actual receiver-vptr calls; one original,
  exact payload alignment/arguments/results, filtering, aliases/overrides, untouched
  addon slot150, direct/nested refresh, native pointee writes, late/recreated
  discovery, cleanup with healthy controls and immediate revoked fallback.
- The C finalizer makes the receiver page inaccessible. PRE executes, no POST or
  later receiver read occurs, and unrelated controls continue. A second active
  control finalization repeats this after the main consumer is released.

Initial fixture failures (Windows VARIANT typedef collision and a synthetic ALL
consumer assuming unrelated legacy IDs belonged to its own buffers) are retained,
not relabeled passes. These establish controlled Windows GNU/Wine behavior only:
not live FFXIV, native Windows/MSVC, arbitrary foreign-vptr coexistence, deployment,
complete mutation/suppression parity or safe unload. The agent performed no live
launch; the user's later recovery report is recorded separately above.

The first-Setup closure supersedes the original discovery limitation, with its
own evidence under `/tmp/opencode/andromeda-addon-initialize/`:
- `metadata/`, `metadata-regressions/`: exact data emission, independent source /
  IR / Rust contract checks, deterministic repeat, five new negative controls,
  two-ID regression and unchanged legacy691 mutation controls.
- `preflight-corrected/`: actual emitted static data resolves the C-owned table;
  the existing typed Initialize calls its real C receiver and invokes Setup once.
  Wrong routes, short table spans and new preparation after revocation reject.
- `integration/`, `reviewed/`: an active independent C consumer observes the first
  Setup before native Tick0 has advanced, and newly allocated/recreated objects
  initialize between ticks. PRE writes are seen by the original and POST sees
  native changes; later discovery does not duplicate/replay. Enrollment failure
  and provider/runtime revocation preserve original-only calls. Existing31/16
  phase, copied-event, interception and generic host tests still pass.
- `final/`: feature-off loader, workspace, format, architecture/isolation/diff and
  protected-work/frozen-data checks. The initial negative-control ownership error
  (ModuleNotRetained) is preserved separately; its fixture now retains its own
  owner-scoped module token. No product policy was relaxed to make it pass.
