# Expanded native agent lifecycle

The optional `game.object_lifecycle` service now delivers **eight agent operations,
16 PRE/POST phases**, across the current AgentModule entries and their concrete
overrides. The generic dispatch/filter/stop contract in
[object-lifecycle.md](object-lifecycle.md) is unchanged. This is observation with
normal borrowed native API access, not complete Dalamud interception parity.

## Operations and schemas

| Operation | Native virtual slot | Payload bytes |
| --- | --- | --- |
| AGENT_RECEIVE_EVENT | 0, inherited AtkEventInterface.ReceiveEvent | 40: borrowed return/value pointers, count, event kind, actual POST result pointer |
| AGENT_RECEIVE_EVENT_WITH_RESULT | 1, inherited ReceiveEventWithResult | Same 40-byte schema |
| AGENT_SHOW | 3 | None |
| AGENT_HIDE | 5 | None |
| AGENT_UPDATE | 7 | 4: frame count |
| AGENT_LEVEL_CHANGE | 11 | 4: class/job byte, reserved byte, level u16 |
| AGENT_CLASS_JOB_CHANGE | 12 | 1: class/job byte |
| AGENT_GAME_EVENT | 10 | 4: signed AgentGameEvent enum value |

IDs and Rust/C schemas are in `andromeda-ffxiv-api/src/object_lifecycle.rs` and
`include/andromeda_ffxiv_object_lifecycle.h`. Existing Show and addon refresh IDs
remain stable. Payloads are aligned for their schemas; bytes/argument fields are
read-only views, while borrowed native pointees remain usable under their normal
thread/count/type/lifetime requirements. Original arguments and return values
are preserved; lifecycle does not offer argument mutation or suppression.

OnGameEvent uses a narrow generated supplement, not a change to the frozen
catalog. The exact two-ID lifecycle selection also supplies inherited addon
ReceiveEvent; see [addon-lifecycle.md](addon-lifecycle.md). Generated metadata,
actual wrappers and typed hooks pass separate semantic and compiled C execution
gates. Existing exact-build/profile/domain/admission checks are not bypassed.

## Generic resident virtual-table routing

`andromeda-common/src/services/virtual_tables.rs` owns reusable routing:

1. Resolve each selected virtual entry through its existing generated HookBinding
   and exact provider/profile/module context. Reject nonvirtual/subobject-adjusted
   routes in this initial API; there is no caller-supplied slot/ABI override.
2. Read a caller-authorized full table extent and make retained original/routed
   copies. Replace only selected slots. Original code/tables are not modified.
3. Publish the complete table, originals, owner, policy gate and retained module
   before atomically exchanging the current native receiver's vptr. A conflicting
   exchange fails without overwriting an intervening pointer.
4. Route calls by the current table pointer. Release the short registry lock before
   invoking plugins or originals. Retain the table/module/owner through the call.
5. On cancellation/revocation, use the retained original entry only. Never revisit
   native receiver addresses during shutdown or free tables which native objects
   may still reference.

Tables are cached by source address/content, replacement entries, owner and
provider/module generation—not by native object ownership or lifetime tokens.
The resident registry allows up to 4,096 tables, each up to 256 entries. Equal
tables can be reused by multiple objects/recreations. It stores no live receiver
address to dereference on cleanup. This deliberately does not implement table
unloading/restoration or make game objects safe to retain after their normal
lifetime ends.

Per-slot routing matters: Show and Hide may share one native code address. A
code hook cannot identify which virtual slot was invoked; separate routed slots
can. Distinct derived tables likewise retain their actual original functions.

### Generated native calls and authorization

`NativeProvider::original_virtual_table` defaults to identity for unaffected
providers. Common's selected native provider recognizes only its own retained
table under the same provider identity and module generation, and resolves it
to the retained original entry copy. Ordinary executable-domain, profile,
generation and admission checks remain mandatory; a foreign/stale table does
not acquire execution authorization.

**Generated native wrappers intentionally use this original-entry path.** They
remain callable on routed receivers but do not themselves publish vptr lifecycle
events. Calls through the native object's routed virtual slots do publish them.
This distinction is explicit; generated-call compatibility is not a claim of
identical Dalamud managed-call/interception behavior.

## FFXIV discovery and native scopes

`andromeda-adapter-ffxiv/src/events/agent_routes.rs` supplies concrete frozen /
selected supplemental bindings, native payloads and current agent identity. The existing framework
setup passes its acquired AgentModule; subsequent real framework ticks reacquire
the current UI/AgentModule and discover non-null entries in its 509-agent array
while agent lifecycle registrations are open. No registrations means no agent
discovery or new vptr replacement; pending start registrations may prepare sources
but still cannot receive callbacks until successful activation.
Already-owned tables are reused. Late/recreated entries remain original-only
until the next discovery tick; no worker invokes game getters.

The adapter uses the same **60-entry agent table extent assumption** as the
pinned Dalamud AgentVirtualTable implementation. All entries are copied, not
only the 13 base slots; an untouched derived slot40 is positively exercised.
This is not a new whole-layout witness or a proof for arbitrary tables exceeding
that extent. Original native caller/thread/lifetime assumptions remain in force.

On native entry, the routed table supplies its original and retained owner, then
an unsubscribed operation immediately chains its original without identity reads
or a registry snapshot. Interested calls check owner/runtime/provider admission.
Identity is resolved against
the current caller's UI/AgentModule array, never a cached receiver-to-ID map.
Unknown/unregistered identity gets original-only execution. Borrowed receivers
and payload pointers are synchronous, never queued.

Arbitrary foreign vptr replacement/concurrent vptr mutation is **not** a proven
coexistence path. The current-table lookup relies on the native caller maintaining
the published table while invoking it; corrupting/replacing that table outside
these rules is not recoverable native-fault handling. Tables/modules remain
resident after policy close, so ordinary revoked calls still have originals.

Addon refresh retains the manager MinHook route and also covers routed virtual
OnRefresh without duplicate nested delivery. The broader31-phase addon inventory
and its new pre-Setup native initialization enrollment are documented in
[addon-lifecycle.md](addon-lifecycle.md). Agent discovery timing remains unchanged.

## Evidence and limits

The initial seven-operation milestone's
`/tmp/opencode/andromeda-agent-lifecycle/{preflight-corrected,native-controls-fixed,reviewed,final}/`
contains raw commands/CWD/environment, exits, diagnostics, source/input and binary
hashes. Earlier failed compile/control attempts remain alongside it; the initial
correction-count budget was exceeded and that deviation is recorded, not hidden.
Individual command deadlines were retained.

Those initial positive executed bodies establish:
- Generic resident publication, cache/idempotence, untouched slots, original-call
  compatibility, foreign-provider rejection, closed-table rejection, conflicting
  pointer exchange and shutdown after caller memory is freed.
- Independent C subscriptions/callbacks and actual receiver-vptr native calls for
  every phase. All seven originals run once with exact arguments/results; Receive
  POST observes the actual returned pointer/value. Shared Show/Hide originals
  remain phase-specific; another table's distinct override executes.
- Late and recreated agents are original-only before discovery, then all 14
  phases run after a genuine native framework tick. Slot40 still returns its
  independently compiled native sentinel.
- Generated Show on a routed receiver executes the original under ordinary
  checks, without manufacturing an extra lifecycle event.
- Released main consumers remain quiet while healthy C controls advance for all
  14 phases. Provider-only and runtime revocation independently bypass those
  active controls, with originals still executing and owned cleanup available.
- Existing framework, interception, addon refresh, copied-event/example and
  nonblocking host-stop regression bodies remain passing.

Reviewed GNU/Wine suites: 19 native, 10 ABI, 89 common, 52 adapter (4 ignored),
31 opt-in loader; the intended native integration body is separately executed.
Final default-feature loader suite (31 tests) plus workspace/focused-format/architecture/
isolation/diff checks pass. No unrelated clipboard/UI full-suite pass is claimed.
Frozen FFXIV native metadata/layouts/profiles and protected user edits are
unchanged. No new dependency/toolchain, commit, deployment, live-game launch,
native Windows/MSVC, arbitrary foreign-vtable coexistence or safe-unload claim.

The later `/tmp/opencode/andromeda-addon-lifecycle/` evidence additionally executes
OnGameEvent PRE/POST with signed32-bit enum arguments, bringing the same current /
late/recreated-agent controls to **eight operations / 16 phases**. All16 healthy
control phases continue after main cleanup, then become original-only immediately
on provider/runtime revocation. This supersedes the old missing-binding limit,
not the stated discovery, native lifetime or generated-original-call constraints.
