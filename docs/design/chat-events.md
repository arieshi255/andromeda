# `game.chat` event service

`game.chat` is a game-neutral, host-owned, pull-only service.  Its namespace
version is major `1`, minor `0`, independent of the base Andromeda ABI.  The
canonical declarations are `andromeda-abi/src/chat.rs` and
`andromeda-abi/include/andromeda_chat.h`.

## Ownership and payload

The host owns a bounded ring of 128 records.  A record contains four owned
UTF-8 byte strings: `source`, `channel`, `sender`, and `text`.  Their combined
length is at most 16 KiB.  A pull copies these bytes into the caller's buffer
and returns offset/length pairs in `AnChatEventV1`; no pointer or allocation
ownership crosses the ABI.  `service_generation` identifies the service
instance and `sequence` is strictly increasing.  Generation and sequence
allocation fail rather than wrap silently.

## Sessions and cursors

There are at most 128 simultaneously retained sessions.  Binding is a
host-owned reservation only: it requires a nonzero ID/context and establishes
the route, but does not require the authoritative session mapping yet.  The
mapping is checked on every interface resolve and pull, so an unregistered or
foreign context cannot use even a cached table.  Binding is inactive;
activation places that session's cursor at the current tail, so activation
never replays older records and captures the render thread as the session's
thread authority.  Binding from a loader/worker thread is therefore valid;
the first activation must occur on the render thread, and repeat activation
cannot move that authority.  Every session has an independent cursor.  When
ring overflow removes records before a session's cursor, the next event's
`skipped` field is the exact number removed for that cursor.  A short caller
buffer returns `AN_STATUS_BUFFER_TOO_SMALL`, reports the selected record's
required `buffer_len` and `skipped`, and does not advance the cursor.  A short
pull does not pin that record: ring overflow may replace it before a retry, so
the retry is a fresh pull and may report a different sequence, required
capacity, or skipped count (including the exact loss before the new cursor).

`AN_STATUS_NOT_FOUND` means the active cursor is empty.  `AN_STATUS_NOT_READY`
means the session is bound but inactive and has no thread authority yet.
`AN_STATUS_REVOKED` means the session was closed, its context failed
validation, or the call came from a different thread than the activation
thread.  `out_event` must be a suitably aligned writable allocation large
enough for the advertised output capacity.  A nonzero `buffer_capacity`
requires a writable buffer; a null buffer is valid when its capacity is zero.
The caller must retain exclusive access to both ranges and keep them disjoint.
The host checks nullness, alignment, checked address arithmetic, and overlap,
but cannot validate arbitrary pointer allocation or lifetime.  Null, misaligned,
short output, overlapping, and other invalid buffer arguments are malformed and
return `AN_STATUS_INVALID_ARGUMENT` or `AN_STATUS_BUFFER_TOO_SMALL` as
applicable.

## Publication and lifecycle

Publication checks the combined byte bound before scanning UTF-8 and before
copying input strings, then validates UTF-8 before taking the bounded queue
lock.  It uses a nonblocking lock attempt and returns
`AN_STATUS_NOT_READY` if publication contends; it never waits for a consumer
and never invokes plugin code.  Each such rejection increments the service's
monotonic `busy_publications` counter, which saturates at `u64::MAX` rather
than wrapping.  `close_session` revokes new pulls and closes
admission without synchronously waiting for an admitted operation.
Quiescence is observed separately through `AdapterEventDrain`.  The generic
`AdapterEventOutcome` remains lifecycle-only and carries no chat payload.
The host removes a session's FFI route at close when already quiet, or when
quiescence is later observed; a context cannot be rebound while an old session
is still admitted.

The Rust `ChatService` is an internal service instance.  Its interface
publication is suitable for a fixture adapter to expose later; this change
does not select a game adapter or claim live-game/native producer execution.
