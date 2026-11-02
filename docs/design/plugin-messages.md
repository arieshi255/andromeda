# `plugin.messages` v1

`plugin.messages` is an Andromeda-native, host-owned, authenticated one-way
message route between independently loaded plugins.  It is not a Dalamud IPC
compatibility layer and does not require unchanged Dalamud callers.  The host
chooses the route and the receiver; neither endpoint chooses its peer.

This document freezes the service contract and the trust boundary.  It does
not add a public plugin grant or registration ABI, and it does not claim a
native DLL sandbox: loaded DLLs remain trusted in-process code.  Authentication
here means host session and installation authorization, not a cryptographic
signature or proof of file provenance.

## Scope and ownership

The neutral host publishes one `plugin.messages` namespace, major version 1.
The common service owns authorization, bounded storage, copying, cursor state,
and revocation.  A game adapter is not required to publish the service and
must not be inferred from this contract.  A future adapter or plugin may be a
publisher, but it can only use a host-authorized route.

The service provides two operations:

```text
send(context, avatar_url, message)
pull(context, out, out_cap, bytes, bytes_cap)
```

`avatar_url` and `message` are borrowed UTF-8 spans for the duration of the
call.  The service validates and copies them before returning; it never retains
caller pointers.  `out` is caller-owned record storage and `bytes` is
caller-owned storage for the copied UTF-8 spans.  `out_cap` is the capacity of
the output record allocation and `bytes_cap` is the byte capacity.  The caller
must provide suitably aligned, non-overlapping writable ranges.  A short pull
does not advance its cursor and does not pin the record for a later retry.

The v1 record contains host-assigned `publisher_id` and
`publisher_generation`, the receiver mailbox's `mailbox_generation`, a
monotonically allocated `inbox_sequence`, an exact `skipped` count for records
lost before this cursor position, and offset/length pairs for the copied
`avatar_url` and `message` in `bytes`.  There is no sender-selected target,
arbitrary metadata, callback, pointer, or allocation ownership crossing the
interface.  The avatar field is opaque copied UTF-8 text; the service performs
no networking, URL fetch, image validation, or Discord operation.

## Immutable session identity and host-only binder

The shared Rust contract is an immutable value in
`common::plugin_messages` (the actual crate path is
`andromeda_common::plugin_messages`):

```rust
pub struct SessionIdentity {
    pub session_id: u64,
    pub plugin_id: String,
    pub installation_key: InstallationKey,
    pub route_capabilities: RouteCapabilities,
    pub session_generation: u64,
}

pub struct InstallationKey {
    pub manifest_id: String,
    pub manifest_path: std::path::PathBuf,
    pub binary_path: std::path::PathBuf,
}

pub struct RouteCapabilities {
    pub publish: bool,
    pub receive: bool,
    pub selected_receiver: Option<ReceiverKey>,
}

pub struct ReceiverKey {
    pub plugin_id: String,
    pub installation_key: InstallationKey,
}

impl PluginMessagesService {
    pub fn new(access: std::sync::Arc<dyn SessionAccess>) -> std::sync::Arc<Self>;
    pub fn bind_session(
        &self,
        context: *mut std::ffi::c_void,
        identity: SessionIdentity,
    ) -> Result<(), AnStatus>;
}
```

The fields are copied into an immutable host-owned binding.  Both `PathBuf`
values must already be host-canonical, normalized manifest and binary paths;
they are not caller-provided display labels.  For a publisher with
`publish == true`, `selected_receiver` contains exactly one host-selected
`ReceiverKey`; an unauthorized publisher has `publish == false` and
`selected_receiver == None`.  The selected receiver must separately have
`receive == true`.  `RouteCapabilities` is host-issued data, not an elevation
mechanism: a plugin cannot construct a stronger identity, register itself as a
publisher, grant itself a receiver, or change an installation key after
binding.  The public shape above is a shared neutral Rust contract, not a
plugin-visible grant/registration ABI; the binder and its constructor are
host-side integration APIs.

The host retains one service and calls its `bind_session` method, which checks
`SessionAccess::validate(context)` before accepting a binding.  The validated session ID must equal
`identity.session_id`; a zero ID, zero generation, empty plugin ID, malformed
canonical key, or capability not issued by the host is rejected.  Every
subsequent `send`, `pull`, interface resolve, and cached-table call repeats
context/session validation and checks the immutable generation.  A cached
interface pointer is never an authentication token.

Anonymous sessions and test sessions have no route capabilities by default.
There is no self-grant and no fallback from a missing grant to a plugin label.
The host must fail closed when it cannot select one unambiguous trusted
configuration.  This design deliberately does not fabricate cryptographic
identity.  If policy requires a stronger trust decision than the approved
manifest-and-canonical-location key, implementation stops for a policy review
rather than silently treating a path or label as a signature.

## Installation and route authorization

The approved installation key is the tuple:

```text
(expected manifest ID, canonical manifest location, canonical binary location)
```

The expected manifest ID and both canonical locations are compared as a tuple.
Two installations with the same human-readable name or plugin label are not
the same installation, and authorization is never “first wins.”  The loader
must reject a duplicate or ambiguous tuple before a route is usable.

The host configuration names a publisher installation key and selects at most
one receiver installation key for that publisher.  The selected receiver must
also have an explicit receive permission.  A publisher must have explicit
publish permission.  Missing publisher permission, missing receiver
permission, an absent route, an ambiguous route, and a mismatched installation
key all default to deny.  `send` has no target parameter, and a sender cannot
choose another publisher, receiver, plugin ID, or generation.

The host allocates `publisher_id` and `publisher_generation`.  The publisher
ID is derived from the accepted host route, not from a caller string.  A new
binding/reload receives a new generation.  Records carry both values so a
consumer cannot confuse an old resident module with a newly authorized one.
Publisher revocation rejects new sends and invalidates cached calls, but
already accepted records stamped with that old publisher generation may remain
deliverable.  Receiver revocation discards that receiver's inbox and rejects
its cached pulls.  No old publisher generation is admitted by a later binding.

## Bounds and queue semantics

The service has fixed v1 limits:

* at most 128 simultaneously retained bound sessions;
* at most 128 records in each receiver's independent inbox;
* at most 16 KiB for the copied `avatar_url` plus `message` in one record;
* at most 2 MiB of message-record storage across all inboxes.

The limits include copied bytes owned by the service.  Length arithmetic is
checked before UTF-8 scanning and copying.  Oversized, invalid, overlapping,
misaligned, or otherwise malformed ranges fail without partial enqueue or
cursor movement.  Queue insertion is an owned, nonblocking enqueue only; it is
not delivery acknowledgement.  A full inbox or global budget does not cause
the caller to wait and does not invoke receiver code.  A global-cap rejection
does not allocate an `inbox_sequence`, does not change `skipped`, and returns
`AN_STATUS_NOT_READY` without enqueueing.

Each receiver has its own inbox and cursor.  Cursors are not shared between
receivers, publisher routes, or DLLs.  Activation starts a receiver cursor at
the current tail, so activation does not replay pre-activation records and
does not report those records as skipped.  Once active, an inbox at capacity
overwrites its oldest record when a new record is accepted.  The new record is
assigned the next `inbox_sequence`; the next pull for a cursor reports in
`skipped` the exact number of records removed between that cursor and the
selected record.  A global-cap rejection is different: no record is removed,
no sequence is assigned, and no skip is reported.  A short-buffer retry keeps
the cursor unchanged, but may observe a later overwrite and its exact loss.

## Status vocabulary

Normal v1 route outcomes use the existing ABI constants directly:

| Operation | Result | Meaning |
| --- | --- | --- |
| bind/resolve/send/pull | `AN_STATUS_UNSUPPORTED` | Namespace, capability, installation, or configured route is unsupported or denied. |
| send/pull | `AN_OK` | The enqueue or pull completed successfully. |
| send/pull | `AN_STATUS_NOT_READY` | The binding is valid but inactive or unable to proceed without waiting; a global-cap rejection also uses this non-enqueue result. |
| pull | `AN_STATUS_NOT_FOUND` | The active receiver inbox has no record available. |

Existing ABI validation statuses remain applicable: malformed pointers or
insufficient output storage use `AN_STATUS_INVALID_ARGUMENT` or
`AN_STATUS_BUFFER_TOO_SMALL`; a closed or revoked context uses
`AN_STATUS_REVOKED`.  A successful `pull` reports the record and copied byte
lengths.  `AN_STATUS_BUFFER_TOO_SMALL` reports the required capacities and
leaves the cursor unchanged; a later pull is a fresh observation and may see
overflow or `NOT_FOUND`.

## Activation, close, quiescence, and thread rules

Binding is an inactive host reservation.  Activation is a host lifecycle
operation that makes the route usable.  `send` from an active, authorized
publisher is allowed from any calling thread and never waits for the render
thread, joins a plugin, calls a receiver, or takes a blocking queue lock.
`pull` is render-owner-only: activation captures the receiver's render-owner
thread, and a pull from another thread returns `AN_STATUS_REVOKED` under the
existing session policy.  It must not be silently redirected to the render
thread.  An inactive send or pull returns `AN_STATUS_NOT_READY`; a closed
binding returns `AN_STATUS_REVOKED`.

`close_session(id)` acknowledges closure only after it has closed that
binding's admission gate; lock contention returns `AN_STATUS_NOT_READY` and
must be retried on a later draining pass.  A permanent fault fails resident.
An open binding with zero admitted calls is **not** quiescent.  Close does not
wait for admitted calls; quiescence and nonblocking FFI-route detachment are
observed separately before plugin stop or inbox retirement.  Revocation
invalidates cached calls, while code and hook owners remain resident.  Old
publisher generations are revoked before a replacement is published.

## Loader integration boundary

The loader's manifest and module identity are the source for the immutable
binding; a plugin-provided name is only display data.  Relevant existing
implementation seams are:

* `andromeda-lib/src/plugins/loader/model.rs` — manifest, module, session, and
  lifecycle state;
* `andromeda-lib/src/plugins/loader/session.rs` — `SessionAccess`, context
  validation, and session lifetime;
* `andromeda-lib/src/plugins/loader/discovery.rs` — manifest discovery,
  duplicate IDs, canonical binary resolution, and PE validation;
* `andromeda-lib/src/plugins/loader/dispatch.rs` — activation, frame-thread
  ownership, stop, draining, revocation, and resident modules;
* `andromeda-common/src/adapters/mod.rs` — the neutral session and interface
  publication contracts, including per-call validation of cached providers.

The service is a common host publication, not an FFXIV adapter publication.
It must not read a game executable or installation, launch a game, promote a
profile, or imply that a native producer has been authorized.  It also does
not fetch Discord data, avatars, credentials, or dependencies.

## Acceptance evidence (parent-owned)

The contract is accepted only after a fresh, independently loaded publisher
DLL and consumer DLL exercise the live host endpoints.  The positive fixture
must show: host-derived publisher ID and generation; explicit configured
publisher/receiver grant; copied Unicode spans; owned enqueue followed by an
observable consumer pull; independent receiver cursor state; activation,
close, and quiescence; and no target argument in the sender call.

The negative matrix must include a live endpoint with the grant missing
(default deny), a cached interface/table call after publisher or receiver
revocation, a separate missing-grant case (there are no hot authorization
changes), a wrong-thread pull, a short pull that succeeds on retry without
cursor advancement, old-generation behavior, per-inbox overwrite with exact
`skipped`, global-cap rejection with no sequence assignment, and a zero-test
control that proves the positive body actually ran.  It must record the
staged DLL and test-input hashes and distinguish emission, loading,
authorization, enqueue, and pull observations.  Existing fixture seams to
reuse are `docs/design/chat-events.md`,
`andromeda-common/src/chat/{ffi.rs,tests.rs}`,
`andromeda-abi/{src/chat.rs,include/andromeda_chat.h}`, and
`andromeda-lib/src/plugins/loader/chat_plugin_tests.rs` plus the related
loader lifecycle/adapter fixture tests.  Those chat fixtures are bounded
precedent, not evidence that `plugin.messages` or a game producer already
exists.

Validation owner: **PARENT**, document review only for this contract.  Any
fixture configuration is scratch-local and test-owned; this design does not
authorize writes to external/home configuration.  No implementation, test,
game/executable/installed-data read, launch, Discord or avatar operation,
dependency fetch, deployment, or commit is part of this documentation change.

For the separately approved stop-safety regression, an **off-by-default,
host-only** fixture-control seam may hold the broker state lock across an
actual loader `normal_stop` pass. It must expose no plugin ABI or default-runtime
operation, and it does not establish live-game parity.
