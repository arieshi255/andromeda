# Plugin lifecycle events

Status: **Phase 2 host integration is implemented and committed; Phase 3 game
producers are not implemented.** This document is
the tracked specification and production handoff. Local review records live in
`.slim/deepwork/plugin-lifecycle-events/`; those ignored audit artifacts are not
required to consume the public header or understand this contract.

## Shipping boundary

The lifecycle interface is the optional `common.lifecycle` major 1, minor 0
interface. Its fixed wire declarations live in
[`andromeda-abi/include/andromeda_lifecycle.h`](../../andromeda-abi/include/andromeda_lifecycle.h)
and the matching Rust module
[`andromeda-abi/src/lifecycle.rs`](../../andromeda-abi/src/lifecycle.rs).
This document does not duplicate those declarations. The five operations are
`snapshot`, `subscribe`, `unsubscribe`, `quiescence`, and `release`; all five
table entries are mandatory. The accepted Windows x64 layouts are subscription
16/8, lifecycle state 56/8, subscription state 16/4, and table 56/8, with
table function offsets 16, 24, 32, 40, and 48.

Phase 1 used controlled fixture publication only. Phase 2 advertises
`common.lifecycle` through existing version/size-checked discovery, binds the
canonical session context before entry/start, publishes factual startup/render
milestones, and dispatches lifecycle callbacks through the selected render
owner. Its durable owner-replacement restart fence covers every pending
consumer, including optional entry-time consumers. Async activation, a
dependency scheduler, and an entry-thread change remain deferred.

## State, delivery, and ownership

The process has one resident lifecycle owner/publisher. A canonical host
`session_context` resolves to a retained session object, including after
revocation for cleanup; it is opaque and never dereferenced by the core. The
host's existing process-unique nonzero session generation is used in handles.
There is no global per-subscription token registry.

Lifecycle publication is a latest-state observation, not a lossless event log.
State changes advance `sequence`; no-op publications do not. Subscription
delivery may coalesce intermediate states, but the latest state is retained
independently of the delivery budget and delivery tracking advances only to
the sequence actually delivered. New subscriptions created during a callback
wait for a later pass.

Each host session has at most 128 outstanding subscriptions, including closed
but unreleased records. A selected render-owner pass has at most 64 actual
callback invocations, at most one per subscription, with rotating selection to
avoid starvation. A callback outcome carries owned session/subscription
identity, sequence, and status; it does not carry a callback pointer or a
borrowed payload. The host can therefore disable or quarantine the affected
plugin before taking another `step`.

`begin_pass` and `step` are the Rust-only handoff. The pass is deliberately
non-`Send`/non-`Sync` through its private `Rc`, validates the selected thread at
construction, and retains the owner-wide dispatch gate between steps. The host
must scope or drop the pass after completion or error: receiving `None` does
not itself destroy a still-live pass. Guard destruction releases the gate
without waiting or invoking plugin cleanup.

Phase 2 serializes callbacks non-reentrantly on the selected render owner, with
no host lock held and no UI/frame token or UI scope supplied. Snapshot,
registration, and cleanup are documented worker-context operations; callback
delivery requires a successful eligible render pass, so no `Present` means no
plugin lifecycle callback. Admission is acquired after host locks are released
and retained owners remain valid through callback return. A non-OK callback
closes that event session's admission and produces a bounded host failure
report; it does not implicitly quarantine unrelated sessions.

## ABI and cleanup rules

Capacities are byte capacities. Required output pointers, capacities, and the
nullable subscribe callback are checked before mutation; null/short arguments
return `INVALID_ARGUMENT`/`BUFFER_TOO_SMALL` without output or subscription
changes. For valid output storage, the complete output is zeroed before later
validation. Only `AN_OK` supplies a valid record or handle. Returned headers
state their actual v1 size and version, and reserved fields are zero; larger
trailing caller storage is untouched.

Unknown contexts are `REVOKED`; draining or revoked sessions cannot snapshot or
create subscriptions. Recognized-owner unsubscribe, quiescence, and release
remain available for cleanup after revocation, but cannot authorize delivery or
create a subscription. Invalid handles are `INVALID_ARGUMENT`, foreign-session
handles are `REVOKED`, and free-slot or generation mismatches are `STALE`.

Unsubscribe is idempotent until release. Quiescence observes only. Closed and
quiescent flags mean closed and zero admitted callbacks, respectively; physical
quiescence is published only after admitted callback return. Userdata becomes
reclaimable at that point. Release succeeds only then, clears registration,
and increments the slot generation before reuse. A slot at `UINT32_MAX` is
retired rather than wrapped, preventing ABA reuse. Self-unsubscribe returns
closed while its callback is active; self-release returns `NOT_READY`.

## Readiness and factual scope

`HOST_INIT_COMPLETE` is sticky within a runtime generation and means successful
payload startup after initialization decisions, not external bootstrap status.
`RENDER_AVAILABLE` is sticky and means the first successfully completed,
non-reentrant eligible UI pass. Neither bit claims game-world readiness,
displayed pixels, or a game update-thread observation. Unknown future bits are
ignored by clients. The Phase 2 registry publisher changes capability revision
only on actual availability changes; provider admission closes before downgrade
publication.

## FFXIV/Dalamud boundary (future Phase 3)

No FFXIV event behavior is implemented in this Phase 1/2 handoff, and no new
example is part of this deliverable. The source basis and qualifications are
recorded in
`.slim/deepwork/plugin-lifecycle-events/dalamud-ffxiv-events.md` and
`.slim/deepwork/plugin-lifecycle-events/research-qualification.md`; they are
not generic lifecycle evidence and do not authorize live-game execution.

The reviewed Dalamud source is pinned in the research record (commit
`805421f1ee2350e4e030b4f9c3a88f287e1a9b88`), with the read-only
FFXIVClientStructs source at `.slim/clonedeps/repos/aers__FFXIVClientStructs`
(`cbc865fb8a24b434db4437daa565e024e4285f7b`). Its semantics are precise:
Login is detected on a framework tick when any of the 112 condition flags is set,
a local player is present, and the login latch is armed. Login clears that latch;
native Logout rearms it. This is not a separate comparison against the preceding
tick's condition mask. Logout is a chained native observation carrying `Type`
and `Code`; the original native callback must be called. Installation timing
does not establish native caller affinity, so the event's delivery thread must
be documented from the eventual adapter rather than inferred. Login can miss a
fast login/logout between ticks, has no lossless claim, and a late subscriber
receives no synthetic Login.

Any future typed producer must use the reviewed exact-source/profile boundary,
avoid unverified offsets, and define bounded queue overflow and
resynchronization before claiming delivery semantics. It must not infer Login from Present,
time zero, or unverified polling. The optional `ffxiv_login`/`ffxiv_logout`
producer and its example remain Phase 3 work.

### Native receiver lifetime policy

Use the same native-caller lifetime assumptions as Dalamud, not a separate
object-lifetime tracking system. Framework observations and deferred setup run
synchronously on the native framework callback; use its original `this`
pointer and reacquire related objects when needed. Logout copies `Type`/`Code`
while its parameters are borrowed, then forwards the original receiver and
parameters to the original callback. Do not retain game-object pointers in the
queued plugin events, or retain a receiver for a later callback.

The pinned FFXIVClientStructs declarations are authoritative for the existing
version-specific API. No additional per-binding/layout/profile approval process
is introduced here; existing executable identity and session checks remain.
Those checks protect module/session validity, not arbitrary native-object
lifetime. Readability alone is not an object-ownership or thread-affinity proof.

`scripts/ffxiv-api-fixtures/run-event-native.py` executes the actual selected
generated wrappers against separately compiled Win64 C callees. It checks
original receiver addresses, the generated lobby Logout-base conversion at 48,
argument/result carriers, static-pointer reacquisition and null handling. Its
callback-owned object lifetimes are a controlled model, not live-game evidence
or proof that the unimplemented producer already obeys this policy.

## Phase 2 evidence and known limits

Phase 2 host evidence and bounded remediation are recorded in
`.slim/deepwork/plugin-lifecycle-events/gate2-final.md` and
`.slim/deepwork/plugin-lifecycle-events/phase2-final-remediation.md`.
The accepted parent artifact
`target/plugin-lifecycle/phase2/parent-child-proof/lib-full-with-fixture-corrected.log`
shows 111 configured tests passing, actual C-fixture execution, both required
child bodies running one test each, and rejection of the zero-test negative
control. The standard C fixture exercises entry, start-time lifecycle
discovery/subscription, lifecycle callbacks, render frames, UI denial during
callbacks, and stop cleanup through the real loader manager. No FFXIV/game
producer, native Windows execution, live-game execution, or safe DLL unload
claim is made.

## Evidence and known limits

Gate 1's accepted evidence is summarized by
`.slim/deepwork/plugin-lifecycle-events/gate1-final.md`: 19 focused
GNU/Wine construction and dispatch tests, 63 common-suite tests, one canonical
real-C-DLL header exercise, and the unchanged ABI suite's seven Rust tests plus
C layout probe. The parent phase-1 ABI evidence is in
`.slim/deepwork/plugin-lifecycle-events/phase1-abi.md`.

The accepted Gate 2 qualifications are intentionally bounded:

- Publication workers overlap within each operation kind, not across
  capability and milestone kinds; mixed-kind serialization is supported by the
  shared-mutex source proof, not directly demonstrated by a concurrent test.
- Repeated milestone no-op behavior is tested; registry query/no-op revision
  behavior is supported by call-site inspection, not a dedicated assertion.
- Completion tests exercise the production-shared typed decision, not native
  `UiHost` or DX11 execution.
- The stop test publishes after disable is requested but before stop executes.
  It demonstrates pending cancellation and continuing control delivery, not a
  fresh publication after completed stop or a raw stopped-entry reassertion.
  Close-before-stop source ordering and the retained `Disabled` assertion
  remain the supporting evidence.
- C ordering counters do not independently mark start-return completion, and
  thread comparisons are pairwise; host source establishes post-return
  activation and selected-owner serialization.
- Binding-failure evidence proves continued discovery/staging, not healthy
  activation of a later pending candidate.

The earlier zero-test child result was invalid; the corrected parent proof is
the accepted evidence. The focused Phase 2 commit must exclude mixed unrelated
cursor/settings hunks in `andromeda-lib/src/lib.rs` and preserve all unrelated
work. MSVC, native Windows execution, live FFXIV/DX11 execution, displayed
pixels, native-fault recovery, safe DLL unload, preemption, and game-event
behavior are not established.
