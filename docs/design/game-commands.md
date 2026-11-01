# Game commands

Status: generic ABI and host-side service are implemented.  The controlled
installed-hook C-consumer gate passes under Wine; this document makes no
live-game, native-Windows, or profile-acceptance claim.

## Generic contract

The game-neutral service is `game.commands` v1.0, defined by
`andromeda-abi/include/andromeda_commands.h` and
`andromeda-abi/src/commands.rs`, with its host implementation in
`andromeda-common/src/commands.rs` and `src/commands/ffi.rs`.  The table is
session-owned and synchronous:

- A token is one to 64 ASCII bytes from `[A-Za-z0-9_-]`, case-folded to ASCII
  lowercase before comparison and dispatch.  `andromeda` is reserved and
  cannot be registered.
- Names are process-wide unique, including registrations in pending starts.
  A closed registration that is still busy retains its name; replacement is
  possible only after callback quiescence (and the old handle can then be
  released).
- Dispatch runs on the native caller's thread.  It does not enqueue a task or
  move execution to a UI thread.  The callback's token and argument `AnStr`
  spans are borrowed until callback return; consumers must copy data they keep.
- A panic or any callback status other than `AN_OK` is a fault.  The owning
  session is closed and the dispatch is unhandled; a callback is not treated
  as consumed after a fault.
- Admission is taken before the callback, and the final commit check occurs
  after it.  A closed owner/session or invalidated session prevents commit.
  Session stop and handle release remain subject to callback drain/quiescence.

This ABI is not a UI API, chat-output API, or aliased command API.  The
reserved `andromeda` spelling is not a plugin registration; any FFXIV-specific
handling remains adapter-owned and uses the existing request boundary rather
than expanding this generic table.

## FFXIV original-first route

The intended adapter route is implemented around
`andromeda-adapter-ffxiv/src/chat.rs`, with target/profile verification in
`src/registry.rs` and composition from `src/game_api.rs`.  Installation is
allowed only for the exact verified target and retained module/runtime
generation.  If the original function or its retained trampoline is
unavailable, installation and handling hard-stop: no fabricated result and no
plugin dispatch.

At the native hook boundary:

1. Call the immutable original exactly once, first, with the untouched
   `this`, message, and UI arguments.
2. If the original result is anything other than `-1` (including prehandled
   results such as `0` or `-2`), return it unchanged.  Only `-1` may route to
   custom handling; original execution is never suppressed or repeated.
3. Recheck the handler and obtain fresh runtime/provider admission *after*
   the original returns.  Revoked, inactive, stale, or unavailable admission
   returns the original `-1` and does not invoke a plugin callback.
4. Copy only the bounded native `Utf8String` header and payload.  The current
   bound is `MAX_COMMAND_PAYLOAD` (4096) plus its terminator.  Validate the
   reported bounds, one final NUL, UTF-8, and forbidden interior NUL/CR/LF;
   retain owned token/argument bytes rather than game-string aliases.
5. Canonicalize the ASCII token and dispatch synchronously.  A consumed
   generic callback returns `0`; malformed, unmatched, failed, or uncommitted
   handling returns the original `-1`.  The game message remains untouched.

The hook has no chat-output side effect and does not expose an aliased FFXIV
command API.  Re-entry is forwarded to the original and cannot nest custom
handling.  The adapter's reserved route may request the existing main window;
that request is not part of the generic commands ABI.

## Evidence boundary

The generic command unit coverage and the other-engine host test pass.  The
host test is `andromeda-lib/src/plugins/loader/commands_tests.rs`; the ABI
layout and service tests are adjacent to the paths above.  The independent C
consumer `scripts/ffxiv-api-fixtures/commands_client.c` resolves the v1 table
through a test-host query shim and executes through the real installed hook in
`andromeda-adapter-ffxiv/src/chat/integration_tests.rs`.  The controlled gate
and raw logs are under `/tmp/opencode/andromeda-commands/installed-formatted/`;
disabling generic dispatch makes its positive assertion fail under
`/tmp/opencode/andromeda-commands/mutation-control/`.  The other-engine host
body is also reverified under `/tmp/opencode/andromeda-commands/parent-review/`.

These Windows-target/Wine fixtures do not prove native-Windows or live FFXIV
behavior, promote a profile, or constitute an acceptance/commit claim.
