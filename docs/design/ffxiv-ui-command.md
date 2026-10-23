# FFXIV UI command hook

Status: adapter-owned implementation complete (2026-10-23). The production
verified-build allowlist remains empty;
this document does not claim native Windows or live FFXIV activation.

The implementation is owned by `andromeda-adapter-ffxiv/src/chat.rs` and
`andromeda-adapter-ffxiv/src/registry.rs`; the generic runtime supplies only
the neutral UI request sink and adapter lifecycle boundary.

## Goal and gate

The adapter recognizes `/andromeda` in the FFXIV ShellCommands path and
atomically requests the existing main window. It does not enqueue work on the
chat thread, call egui or D3D, mutate the game string, echo text, or invoke
any additional game function. The original `TryInvokeDebugCommand` member
function is still called first and once through its immutable MinHook
trampoline as part of normal dispatch.

Installation is attempted only after MinHook and the game API have been
initialized. The game API must return a `VerifiedChatTarget` from a live
`GameRegistry` provider backed by the same leased module used for identity and
`.text` scanning. The production `VERIFIED_FFXIV_BUILDS` table remains empty;
unknown, version-only, fixture-only, or zero-digest identities cannot install
the hook. Native chat is therefore not active or live-tested until a user
supplies an exact verified game binary; this is not a latest-FFXIV support
claim. The retained registry owns the `ServicesReader` lease for the process
lifetime, so the target image cannot be hot-unloaded while the hook is active.

The target resolver parses a unique executable/readable `.text` range and
matches the pinned member-function pattern from the MIT FFXIVClientStructs
`ShellCommands.cs` source profile. It decodes the signed 32-bit displacement at
`E8 + 1`, checks the `match + 5 + displacement` result against that section,
and verifies executable/readable memory before publishing the opaque target.

## Dispatch behavior

The detour calls the immutable MinHook trampoline exactly once, first and with
the original `this`, message, and UI arguments. Custom handling is considered
only when the native result is `-1` (unknown command). Native result `0` means
executed and `-2` means plain text; those results, plus all nonmatching or
malformed input, are returned unchanged.

The message is inspected after the original call through a bounded
`ReadProcessMemory` copy of the pinned `Utf8String` header. `BufUsed`, which
includes the terminator, is authoritative; `StringLength` is not required to
match it. Only the bounded, valid UTF-8 bytes actually reported by
`BufUsed` are inspected. The payload must end in one NUL, contain no interior
NUL or CR/LF, and be either `/andromeda` or that token followed by a space or
tab. Matching is ASCII case-insensitive, arguments are ignored for matching,
and the original game arguments remain untouched for the trampoline. The
bounded path uses stack storage and never constructs a Rust representation of
the game string.

Successful handling calls the existing atomic, idempotent
`show_main_window()` and returns `0`. A TLS RAII re-entry guard still forwards
nested calls to the original exactly once but prevents nested custom handling.
Rust inspection/signal unwinding is contained; no native exception boundary
guarantee is made.

The parser deliberately uses an ASCII-case-insensitive command token and
accepts either a bare `/andromeda` or a following space/tab delimiter; newline,
malformed UTF-8, and other boundaries are rejected. This is an explicit host
behavior choice, not a copied command-parser implementation. The pinned
Dalamud reference is used only to compare behavior; its AGPL code is not
copied. It is case-sensitive and uses its own command pipeline:

`https://raw.githubusercontent.com/goatcorp/Dalamud/b4bc561275d30bcade7b172f21dc6a41c19f0d51/Dalamud/Game/Command/CommandManager.cs`

## Evidence and caveat

Wine fixtures cover unique PE/member-call resolution, outside and ambiguous
targets, verified identity gating, exact argument preservation, command
matching, malformed strings, prehandled results, and re-entry. They use
synthetic executable-memory layouts and do not claim a live FFXIV binary has
been exercised. The production allowlist remains intentionally empty pending
human verification of a real build. The pinned FFXIV source/profile reference
is commit `cbc865fb8a24b434db4437daa565e024e4285f7b`; it is a verified-source
profile gate, not a current-patch support claim.
