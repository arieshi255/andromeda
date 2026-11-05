# Plugin API RFC

Status: accepted MVP decision (2026-10-24). This is the architecture and ABI
specification; the implementation and evidence status is recorded below. The
examples below are illustrative sketches; canonical declarations and prefix
helpers are in the dependency-free `andromeda-abi` crate and
`andromeda-abi/include/andromeda.h`.

The former FFXIV player C wire/header and SDK snapshot path are retired and
must not be restored. The active FFXIV surface is the generated Rust namespace,
mediated by adapter-owned opaque contexts and an exact-build adapter profile.
The bounded Phase 4 implementation accepted by Gate 4 attempt 2 on 2026-10-25
publishes `game.ffxiv.native` major 1, minor 0 through the generic transport
and generated C/C++ typed shims over the existing Rust API. FFXIV profile
selection requires exact executable identity and matching authoritative source
metadata; no plugin contract grants live FFXIV access through C.

## Decision summary

The MVP targets Windows x86-64 native plugins and uses a small, versioned C ABI.
The stable boundary is `extern C __cdecl`, fixed-width integers, and borrowed
pointer-plus-length values. No Rust ABI types, Rust references, Rust allocators,
CRT allocators, or unwinding cross the DLL boundary. A Rust SDK is a typed layer
over exactly this C ABI; it is not a second ABI.

The host owns loading, interface tables, session validity, egui, and game
adapters. A plugin owns its state and worker threads. Entry, lifecycle callbacks,
and frame callbacks are serialized on the selected render callback thread, while
loading and export resolution are controlled by a worker outside `DllMain`.
Normal stop is cooperative. The MVP keeps native plugins resident until process
termination rather than attempting unsafe unload.

## Implementation status (2026-10-25)

The canonical dependency-free ABI crate/header, prefix validators, ergonomic
Rust SDK, generated FFXIV Rust API facade, optional native adapter, generic C11
probes, Rust example plugin, native mock-host cross-language harness, and
bounded native manager are implemented. The manager performs deterministic
manifest validation, AMD64 PE checks, worker-only loading, render-thread
ownership, descriptor negotiation, cooperative disable, and resident module
handling. The actual C and Rust example DLLs have been loaded through the
manager, negotiated through real egui frames, and disabled/revoked in the
Windows GNU/Wine suite. Common memory/scan tables are host-wired. The FFXIV
native implementation is also wired through the generic transport and
adapter-owned opaque contexts, with profile selection gated by exact executable
identity and matching authoritative source metadata. Gate 4 attempt 2 accepted
this bounded Phase 4 implementation on 2026-10-25. It is not a deployed native
Windows/game smoke result and does not claim safe unload, full parity, or MSVC
execution.

Phase 4 evidence is recorded under `/tmp/opencode/andromeda-migration/phase4-*`:
workspace/core checks, default and opt-in Wine suites, 17 adapter tests,
portable ABI/API 4, generic SDK 8, game API 1, game SDK 2, plugin probes,
14 guard tests, the positive repository guard, core isolation, and formatting.
The old compiled plugin-manager compatibility evidence is recorded separately
in `phase4-old-plugin-manager.log` and `phase4-old-rust-build.log`. Remaining
gaps are native Windows/game deployment and live FFXIV execution.

Setup for the bounded loader uses the configured `Andromeda/plugins` directory
under the parent config directory. Each manifest is deterministic JSON with
`id`, an optional display `name`, a relative `binary`, `abi_major`, and
`required_interfaces` entries (`name`, `major`, `min_minor`, `min_size`). The
optional `games` array contains OR alternatives; each entry has optional `id`,
`version`, and `fingerprint` fields whose matching policy belongs to the selected
adapter. IDs are validated lowercase `GameId` namespaces; the current concrete
FFXIV ID is `game.ffxiv`, and its version selector is opaque to the loader but
exact-matched by the current adapter policy. Fields within one entry are ANDed.
The separate top-level `fingerprint` constraint is also ANDed with the selected
adapter match.

When `games` is absent or empty and no top-level fingerprint is present, the
plugin is unconstrained by adapter selection. A non-empty `games` array, including
an entry written as `{}`, requires a selected adapter. An invalid ID in any array
entry invalidates the whole constraint and makes the plugin inactive; the loader
does not silently accept another alternative. No generic allowlist activation is
implied by these fields. The parent payload startup stages this directory after
configuration is available. The game-SDK interface/version seam is implemented
separately from this generic manifest path; manifest fields remain untrusted
requirements rather than permission grants.
The current implementation exposes `common.runtime`, `common.memory`,
`common.scan`, `ui.immediate`, and the optional `ui.actions` service. The former FFXIV player interface is retired;
generated Rust native access and the accepted bounded `game.ffxiv.native` table
are profile-gated until the adapter admits an exact reviewed profile matching
the authoritative source metadata. No fake game fingerprint or API is supplied.
The accepted lifecycle-event boundary and Phase 1/2 status are documented in
the [plugin lifecycle events design](plugin-lifecycle-events.md).
Repository-managed deployment uses `Andromeda/plugins/<id>/<version>/plugin.json`
plus that version's DLLs/assets. The atomic `plugins/active.json` selection and
host-owned artifact receipts govern discovery; inactive/staging directories are
not recursively scanned. A single shared manifest schema adds semantic `version`
and a `dependencies` requirement map. See [repositories and versioned packages](../plugin-repositories.md).
Legacy flat manifests (`c.json`, `rust.json` and uniquely named DLLs directly in
`Andromeda/plugins`) remain a development/fixture compatibility path. They do not
override managed identities or satisfy version requirements without a version.

### Installed-plugin inventory

The host exposes a callback-free snapshot for the UI boundary:

```rust
pub struct PluginView {
    pub id: String,
    pub version: Option<String>,
    pub repository_url: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub logo: Option<std::sync::Arc<PluginLogo>>,
    pub game_support: String,
    pub state: PluginState,
    pub detail: Option<String>,
    pub resident: bool,
    pub has_main_ui: bool,
    pub has_config_ui: bool,
}

pub enum PluginState {
    Discovered,
    Loading,
    Loaded,
    Unloaded,
    Failed,
    Incompatible,
    Quarantined,
    RestartRequired,
}
```

`PluginState::is_loaded()` is true only for `Loaded`; a resident DLL is not
necessarily active. `installed_plugins()` clones metadata under the manager
mutex and returns a deterministic id/name-sorted vector. The returned values
contain no sessions, host contexts, module handles, or callback pointers, and
the snapshot does not hold the manager lock while the worker performs file
I/O, PE validation, `LoadLibrary`, or export resolution.

Selected managed manifests and legacy flat manifests contribute rows, including
invalid JSON, missing or policy-invalid binaries, wrong-architecture PE files,
missing entry exports, duplicate ids, failed starts, game-gated manifests, and
successfully loaded plugins. An optional manifest `name` is used for display;
when absent, the manifest id is used. Invalid manifests use a filename-derived
id, while duplicate ids use a deterministic filename-derived synthetic id so
the valid record is never overwritten. Details preserve the actual bounded
failure reason in simple text.

Rows begin as `Discovered`, become `Loading` while the worker/entry/start
pipeline is pending, and become `Loaded` only after lifecycle start succeeds.
Cooperative disable changes an active row to `Unloaded` while retaining
`resident: true`; modules are never hot-unloaded. Revocation from a failed
callback is `Quarantined`, and render-owner handoff is `RestartRequired`.
These states remain visible after the active record is removed from dispatch.

The Windows GNU/Wine ABI probe stages both example DLLs and runs the manager
integration test by setting `ANDROMEDA_TEST_PLUGIN_DIR` for
`staged_example_dlls_negotiate_through_real_egui_frames`. That gate exercises
the actual loaded C and Rust DLLs through the host UI table and real egui frame
boundaries, including button/checkbox behavior and disable/revocation. The
same current evidence exercises common memory/scan operations through both
actual DLLs; it remains separate from the native mock-host ABI harness.

For a local reproduction, build the Windows test artifact without running it,
then run the reported executable under Wine, or use Cargo's runner:

```text
cargo test --no-run -p andromeda-lib --lib --target x86_64-pc-windows-gnu
wine <reported-test-exe> --test-threads=1
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine cargo test -p andromeda-lib --lib --target x86_64-pc-windows-gnu
```

The one exported entry point is:

```c
int32_t __cdecl andromeda_plugin_entry(
    uint32_t requested_major,
    const AnHeader *host,
    void *out_plugin,
    uint32_t capacity);
```

The plugin returns an initialized `AnPluginV1` prefix in caller-owned storage.
The entry point negotiates only the ABI descriptor; interface discovery happens
through the host table. This keeps the export small and makes C and Rust probes
independently testable.

## Boundary rules

- The MVP calling convention is `extern "C" __cdecl` on Windows x86-64. The
  spelling is retained even where the platform ABI makes `cdecl` operationally
  indistinguishable. Every function pointer uses the same convention.
- Use `uint8_t`, `uint32_t`, `uint64_t`, `int32_t`, and other `<stdint.h>` types.
  Boolean values are `uint8_t` with documented `0`/non-zero meaning. Do not use
  `bool`, `size_t`, `wchar_t`, C++ classes, Rust enums, or platform handles in
  the contract.
- No Rust ABI, Rust references, trait objects, slices, `String`, `CString`,
  `Vec`, `Box`, Rust panic, or Rust allocator crosses the boundary. Neither side
  frees memory allocated by the other side. The ABI does not promise CRT
  compatibility.
- A callback must return a status, not unwind. The SDK may catch a Rust unwind
  internally where that feature is enabled, but native SEH recovery is not
  promised and trusted native DLLs can still crash the game.
- `AnStr` is a borrowed byte string. UTF-8 is required where an interface says
  so, but it is not NUL terminated. A null pointer is valid only with length
  zero; a non-zero length with a null pointer is invalid. This null-plus-zero
  convention applies to all pointer-plus-length arguments.
- Output buffers belong to the caller. A function reports the number of bytes
  actually produced through an output count and never retains an input or output
  pointer after returning. A short output buffer is an error (or a documented
  partial result for a specific bulk operation), never an implicit allocation.
- Unknown status values are errors. Callers must preserve the status and avoid
  using outputs unless the documented success/partial status permits them.
- ABI safety is not memory safety or sandboxing. A trusted native plugin can
  read, write, hang, or crash the process; there is no permissions sandbox in
  this design.

C layout uses each target's natural alignment. The ABI does not use packed
structs, compiler-specific bitfields, or implicit packing pragmas. Any reserved
padding fields are initialized to zero and ignored by consumers. GCC, Clang, and
MSVC layout/offset tests are required for the supported Windows ABI, with the
Rust `#[repr(C)]` layout tested against those results; a compiler that does not
match the published layout is unsupported rather than accommodated by packing.

## Versioned layout and descriptor negotiation

Every extensible struct starts with this header:

```c
typedef struct AnHeader {
    uint32_t struct_size; /* bytes initialized, including this header */
    uint32_t major;       /* breaking layout/meaning version */
    uint32_t minor;       /* additive version within major */
} AnHeader;

typedef struct AnStr {
    const uint8_t *ptr;
    uint64_t len;
} AnStr;

typedef int32_t AnStatus;
```

The following status values are the canonical stable numeric values in
`andromeda-abi`:

```c
enum {
    AN_OK = 0,
    AN_STATUS_INVALID_ARGUMENT = -1,
    AN_STATUS_UNSUPPORTED = -2,
    AN_STATUS_VERSION = -3,
    AN_STATUS_BUFFER_TOO_SMALL = -4,
    AN_STATUS_STALE = -5,
    AN_STATUS_REVOKED = -6,
    AN_STATUS_NOT_READY = -7,
    AN_STATUS_NOT_FOUND = -8,
    AN_STATUS_AMBIGUOUS = -9,
    AN_STATUS_PARTIAL = -10,
    AN_STATUS_FAULT = -11
};
```

`struct_size` is the number of bytes actually initialized, never merely the
compiler's `sizeof` when a shorter prefix was negotiated. A consumer may read a
field only when `offsetof(type, field) + sizeof(field) <= struct_size`; required
field ends must be checked before use. A larger minor version may add fields at
 the end. A different major is breaking. Unknown trailing bytes from an accepted
 same-major descriptor are ignored. Unknown status values are errors, never
 guessed at.

The `out_plugin` capacity is caller supplied. The plugin writes only a complete,
initialized prefix that fits, never a partial field and never beyond `capacity`.
If the minimum required descriptor does not fit, it returns
`AN_STATUS_BUFFER_TOO_SMALL`. A caller may retry with a larger buffer. The host
must validate the actual returned descriptor and all callback pointers rather
than trusting a manifest.

## Illustrative C ABI sketch

This is intentionally not a shipping header and omits numeric interface-specific
signatures. In particular, it does not invent game function signatures.

```c
#if defined(_WIN32)
#  define AN_CALL __cdecl
#  define AN_EXPORT __declspec(dllexport)
#else
#  define AN_CALL
#  define AN_EXPORT
#endif

typedef struct AnHostV1 AnHostV1;
typedef struct AnPluginV1 AnPluginV1;

typedef AnStatus (AN_CALL *AnLogFn)(
    void *session_context, uint32_t level, AnStr message);

typedef AnStatus (AN_CALL *AnQueryInterfaceFn)(
    void *session_context, AnStr name, uint32_t requested_major,
    uint32_t min_minor, uint32_t min_size,
    const void **out_table);

struct AnHostV1 {
    AnHeader header;
    void *session_context;       /* borrowed; valid for this host session */
    AnLogFn log;
    AnQueryInterfaceFn query_interface;
};

typedef AnStatus (AN_CALL *AnPluginStartFn)(
    void *plugin_context, const AnHostV1 *host);
typedef AnStatus (AN_CALL *AnPluginFrameFn)(
    void *plugin_context, uint64_t frame_token, uint64_t scope_token);
typedef AnStatus (AN_CALL *AnPluginStopFn)(
    void *plugin_context, uint32_t reason);

struct AnPluginV1 {
    AnHeader header;
    void *plugin_context;        /* plugin-owned; host passes it back */
    AnPluginStartFn start;
    AnPluginFrameFn frame;
    AnPluginStopFn stop;
};

AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(
    uint32_t requested_major, const AnHeader *host,
    void *out_plugin, uint32_t capacity);
```

The actual `AnHostV1` and `AnPluginV1` declarations in `andromeda-abi` are
`#[repr(C)]` mirrors with explicit offset/size tests. The host table is immutable
and host-resident for the session. Its `session_context` remains valid until host
shutdown, including while a plugin is disabled; every cached function still
checks session and revocation state, and a revoked session makes the call return
`AN_STATUS_REVOKED`. Tables do not grant ownership. Immutability does not exempt
the ABI header from `struct_size`, major, and minor validity checks.

The entry query may use logging, runtime metadata, and interface discovery,
including querying and caching the `ui.immediate` table. It may not invoke UI
outside a valid frame callback. The plugin's
`start`, `frame`, and normal `stop` callbacks are serialized on the selected
render callback thread. No callback occurs while a host lock is held. Entry
negotiation is scheduled on that same selected thread after the loader worker has
performed `LoadLibrary` and export resolution outside `DllMain`.

## Threading, ownership, and errors

The plugin context belongs to the plugin and is not inspected by the host. The
host owns the session context and all interface tables. Callback arguments,
frame/scope tokens, strings, and buffer pointers are borrowed for that call only;
there is no retain operation and no lifetime claim after return.

Frame callbacks must be bounded. Heavy work belongs on plugin-owned workers and
is exchanged through plugin-owned state or caller-provided buffers. Workers must
not call host functions while holding a plugin lock if that can re-enter the
plugin. Logging is reentrant-safe from documented host-call contexts and must not
be used as an unbounded synchronization channel.

The host never calls plugin code under host locks, and a plugin must not call
Present, host rendering, or another plugin synchronously. Stop requests workers
cooperatively; there is no guaranteed preemption. A timeout is a diagnostic,
not permission to kill a thread or free its code. If a plugin faults or violates
the callback contract, the host quarantines it, stops issuing callbacks, and
retains its DLL. Cleanup that could execute unknown plugin code is skipped.

Native lifecycle is:

```text
resident -> negotiated -> active -> draining -> disabled
                                  \-> quarantined -> disabled
```

`resident` begins after successful loading and remains through process exit.
Upgrades require a process restart in the MVP; the host never `FreeLibrary`s a
plugin during normal operation. `draining` rejects new frames, requests a
cooperative worker stop, and waits only for callbacks whose serialization is
already guaranteed. A quarantined plugin has no unsafe cleanup path.

## Interface discovery and namespaces

`query_interface` takes a byte-string namespace, requested major, minimum minor,
minimum table size, and an output table pointer. Names are exact UTF-8 identifiers
such as:

```text
common.runtime
common.memory
common.scan
ui.immediate
ui.actions
```

The returned table is immutable and host-resident. Interface major versions are
independent of the plugin ABI major, and game compatibility is a third identity
dimension. Discovery must check the returned table header and every required field
end before calling anything. `common.memory` and `common.scan` are part of the
eventual v1 design contract now, even though they are not permission grants and
do not require adding dependencies today.

### Runtime and UI

`common.runtime` is limited to session/runtime metadata, status, logging, and
bounded host services. It does not expose Rust or graphics objects.

The canonical `common.runtime` table is `AnRuntimeV1`: after its `AnHeader`,
`session_id` is a host-session identifier, `architecture` identifies the target
architecture, `reserved` is zero, and `game_fingerprint` and `human_version` are
host-resident `AnStr` values valid through host shutdown. The canonical
`ui.immediate` table is `AnUiV1`: after its `AnHeader`, its nullable function
fields are `panel`, `label`, `button`, `checkbox`, `slider_f32`, additive
minor-version `panel_ex`, and additive `input_text`. Their
arguments and synchronous status-returning callback are defined in
`andromeda-abi/include/andromeda.h`; absent optional fields are never called.

`ui.immediate` is a small host-egui facade. The plugin receives a `uint64_t`
frame token and synchronous scoped callbacks receive a `uint64_t` scope token.
The host validates each token through an opaque registry lookup for session,
generation, thread, and kind; stale, cross-thread, cross-session, or reused
tokens return an error. Nested layout is performed only through synchronous
callbacks controlled by the host. The host does not retain callbacks, values,
strings, or UI tokens, and there is no callback replay.

`ui.actions` is declared in `andromeda_ui_actions.h`. It registers nullable
main/config callbacks with plugin-owned userdata. Requests target one active
plugin, are coalesced, and dispatch on the render owner immediately before that
plugin's frame and outside manager locks. Admission closes before stop,
revocation, or quarantine, so no action callback is delivered afterward.
Action callbacks receive valid frame/scope tokens and may synchronously issue
ordinary immediate-UI calls; window state and identity remain plugin-owned.

There is at most one egui pass (`max_passes = 1`) and exactly one draw per
eligible presentation, not per game frame. UI calls outside the frame callback
are rejected. The UI facade and its detailed widget/input/rendering contract are
specified by the [UI subsystem design](ui-subsystem.md), which is authoritative
for UI specifics. A native egui Rust-DLL extension is deferred; unsafe lockstep
with the host's egui version is not promised.

`panel` uses the shared title-bar close control and retains state by the host
context, session, and full logical window path, so legacy callers do not
recreate an open window on every frame. `panel_ex` additionally accepts a
plugin-owned `is_open` byte and optional close callback: the host writes false
once per close transition, skips hidden bodies, and never stops or unloads the
plugin. Setting the byte true reopens the same logical window. The byte is
synchronized before the close callback is invoked, including when that
callback returns an error. The callback receives the restored parent/root
scope; it may synchronously perform parent/root panel operations, but must not
use the closed window's expired child UI scope. `AN_UI_WINDOW_NO_CLOSE_BUTTON`
and `AN_UI_WINDOW_NO_TITLE_BAR` opt out independently for deliberate HUD-style
decoration. The functions are appended to `AnUiV1`; old prefixes and the original
`panel` signature remain valid. A bounded host state registry fails closed with
`AN_STATUS_NOT_READY` for a new key rather than evicting an older window.

`input_text` accepts a caller-owned UTF-8 byte buffer, an in/out byte length,
and a caller-owned capacity. The host validates the frame/scope/id, label,
UTF-8 input, pointers, and a 64 KiB limit. It sets `changed` to one only after
committing a complete edited value that fits; a short buffer, invalid UTF-8,
or other error leaves the bytes, length, and changed flag untouched.

### Unsafe common memory and scan contracts

These interfaces are explicitly unsafe APIs, not a safety boundary. The future
tables must provide status and an actual byte count for reads and writes, with
caller buffers and no hidden allocation. They must specify overflow and partial
read/write behavior, reject invalid ranges, and make no atomicity or post-return
memory-lifetime claim. A readable-region query reports the actual readable byte
range observed by the host; that observation can become stale immediately.

The Rust SDK exposes these operations as `unsafe` methods, including scan results
that contain raw addresses whose lifetime is only the documented module/generation
scope. It provides no generic `transmute` or typed pointer fabrication.

Scanning is module-scoped and uses a byte pattern plus mask, expected match
count, and a bounded range. A mask bit of one compares the corresponding byte; a
zero mask bit is a wildcard. A literal expected byte `0x00` is distinct from a
wildcard. Malformed patterns, zero matches when a match is required, and multiple
matches where one is required are errors (`AN_STATUS_INVALID_ARGUMENT`,
`AN_STATUS_NOT_FOUND`, and `AN_STATUS_AMBIGUOUS` respectively). Range caps and
scan-result caps are mandatory. Cached matches are keyed by module fingerprint
and module generation and are invalidated when either changes.

### Game adapter

Game APIs expose normalized semantic snapshots and actions only when the host
has a proven adapter and thread affinity. `Present` is a render callback, not a
claim that the game update thread is available. A gameplay update adapter is used
only after its hook and affinity are proven; otherwise the API is unavailable.
Snapshots document freshness, generation, and thread semantics and must not
invent offsets or values.

The retired player placeholder is not a query-interface namespace and must not
be restored. FFXIV low-level access, if enabled after exact profile admission,
uses the generated Rust namespace through the adapter-owned opaque context and
the accepted bounded `game.ffxiv.native` major 1, minor 0 transport. The generated
header and C++ typed shims use the negotiated table and do not expose raw
resolver addresses or C++ aggregate layouts. The 2,831 descriptors comprise
2,824 lowerable rows and 7 explicitly unsupported callback registrations;
2,714 generated hook bindings are on-demand, while 117 entries are classified
as static data and are not C callback support. FFXIVClientStructs structural
and signature techniques are source evidence only. This RFC promises no live
game access or full parity.

Native addresses are explicitly unsafe in-process values. Context and session
checks authorize execution but do not establish object-pointer provenance,
object lifetime, exclusivity, or thread affinity. `copy_from_native` provides
bounded reads through `CommonServices`; it is not an object-capability or
lifetime guarantee. Trusted native code can still crash or corrupt the process.

## Identity and compatibility

The host records three separate identities:

1. plugin ABI major/minor;
2. each interface's major/minor and table size; and
3. the exact game executable identity: module hash/build identity, architecture,
   and a human-readable version for diagnostics.

The executable identity is not inferred from a friendly version string alone.
An unknown game fingerprint fails closed only for affected game interfaces.
`common.*` and `ui.immediate` may still operate. A plugin that requires an
unavailable game interface is negotiated but remains inactive with an explicit
diagnostic. Exact-build low-level schema names must fail closed on any mismatch.

Compatibility rules are summarized here:

| Situation | Result |
| --- | --- |
| Same major, larger trailing descriptor/table | Accept; ignore unknown trailing bytes. |
| Missing required prefix, required field, or requested major | Reject negotiation. |
| Optional interface or field absent | Degrade to the documented capability subset. |
| Unknown game fingerprint | Disable only affected game interfaces; common/UI may remain active. |
| Independent C compiler or supported Rust ABI probe | Accept only when published layout/offset tests agree. |

## Loader and manifest boundary

The deterministic manifest contains a plugin ID, binary path, required ABI and
interface versions/sizes, and optional adapter constraints. It is untrusted metadata:
the loader validates path policy and PE architecture before `LoadLibrary`, then
resolves the one export and validates the returned descriptor and callbacks.
Manifest claims never substitute for descriptor negotiation, adapter policy, or
fingerprint checks. Interface table major/minor negotiation remains independent
of the adapter requirement fields. Generic C table layouts are unchanged; the
retired FFXIV player table is not an active contract. Loading and export
resolution happen on a control worker outside
`DllMain`; the worker then schedules negotiation on the selected render callback
thread.

The design grants no permissions based on manifest fields. Native code remains
trusted process code and must be isolated operationally by review, version
constraints, quarantine, and process restart rather than by a false sandbox claim.

## Rust SDK and crate boundary

A small `andromeda-abi` crate is the dependency-light canonical source for
the C header and Rust `#[repr(C)]` declarations, fixed constants, layout tests,
and status values. It must not pull in egui, game bindings, or a runtime. The
Rust SDK builds typed wrappers (`Header`, `Str`, table views, status results,
frame-scoped UI and unsafe memory/scan methods) on those declarations. Every SDK
call remains a C ABI call and uses caller-owned buffers. Its ergonomic Rust API
may use references, lifetimes, and closures locally; those are converted to
borrowed pointers and synchronous C callbacks and never cross the DLL boundary.
No ABI-facing type leaks egui, allocator ownership, or a Rust ABI callback.

The generated Rust FFXIV namespace is packaged in `andromeda-ffxiv-api`; the
typed `andromeda-ffxiv-sdk` is a compatibility facade/reexport and adds no
player model or retired player table. The adapter owns exact-build profile
admission and constructs the versioned opaque context used by generated calls.
The generated FFXIV C header and C++ typed shims now form the accepted bounded
implementation over `andromeda-abi`'s `AnNativeApiV1` and the existing Rust
dispatch. The game SDK may depend on `andromeda-abi` for canonical generic
status/header/protocol values as a downward dependency; it does not reverse the
generic SDK/API direction or pull in host, runtime, native adapter, egui, or
rendering internals.

The current implementation follows the accepted lifecycle/input,
common-services, then FFXIV-adapter sequence. Common memory/scan and generated
Rust native layout behavior are fixture-verified; the game adapter remains
gated on reviewed identity and exact-build evidence. The default runtime
feature is off and the composition root is the only concrete adapter
registration site. Gate 4 attempt 2 accepted this bounded Phase 4 implementation
on 2026-10-25.

## Evidence plan and acceptance gates

The current evidence establishes portable ABI/SDK behavior, manager loading,
Wine-hosted Windows GNU integration, the accepted bounded native transport, and
scoped host/session behavior, but it is not a native Windows/game smoke test.
The reproducible evidence is staged as follows:

The native C/C++ lane passed four GNU/Wine cases: C11 and C++17 clients across
two profiles, using the real factory provider and generated direct, virtual,
and static rows. The actual host/session lane covered negotiation, context and
session isolation, revocation, stale contexts, re-entrant close/revoke, and
bounded dispatch. MSVC Rust checks are compile-only. C/C++ MSVC header
compilation is not available because the MSVC headers/runtime are missing, so
the evidence does not cover all toolchains. The seven callback registrations
remain describable but unsupported. FFXIV profile promotion is based on exact
executable identity plus matching authoritative `FFXIVClientStructs`
source/profile metadata; unchanged per-call ABI, route, receiver, generation,
module, and address checks remain required. The fixture evidence does not
claim live-game injection, execution of every compiled binding, safe unload,
full parity, or MSVC execution.

The initial parent matrix covered 227 Wine tests and 4/4 C11/C++17 client/profile
cases. Remediation reran 90 affected Wine tests and the 4 client/profile cases;
137 unchanged runtime/common/native/bootstrap tests were reused and were not
claimed as rerun. MSVC evidence is Rust test-graph compilation only, and the
MSVC C/C++ client-validation follow-up remains unchecked.

1. **ABI SDK implementer:** C and Rust schema tests agree on sizes, alignment,
   offsets, complete prefixes, required field-end checks, capacity bounds, and
   all status values.
2. **UI implementer:** The Wine suite loads independent C and Rust plugins,
   negotiates and renders through real egui frames, delivers button and checkbox
   behavior, completes the `WH_GETMESSAGE`/HWND handshake, and exercises WARP/
   DXVK destroy/recreate and lease-before-original coverage. This is fixture
   evidence, not native Windows/game smoke.
3. **Common implementer:** The common-service suite covers a supported pattern,
   changed-binary negatives, literal `00` versus wildcard masks, malformed
   patterns, multiple matches, bounded ranges, module file fingerprints,
   lease generation, and revoked operations.
4. **Game implementer:** An unknown game fingerprint leaves common and UI
   interfaces usable while a required game API remains inactive. FFXIV
   selection requires an exact executable identity and matching authoritative
   `FFXIVClientStructs` source/profile metadata; runtime calls retain the
   unchanged per-call checks. No live-game execution claim follows from this
   selection.
5. **Integration owner:** Reentrant logging, concurrent worker activity, draining,
   quarantine, and disable-with-no-further-callbacks are tested; the DLL remains
   resident and no unsafe cleanup is attempted. The Windows GNU/Wine manager
   evidence covers both checked-in example DLLs and actual frame dispatch.

The parent reconciles these results; no duplicate suite is needed when the same
evidence is already covered elsewhere.

The bootstrap panic, unsafe cross-DLL startup-string ownership, and payload
failure bookkeeping blockers described in earlier checkpoints have been fixed.
Common services are now in the host path and fixture-verified. Native
Windows/game deployment and live FFXIV execution remain outside this evidence
set; unknown game fingerprints therefore continue to fail closed for affected
game APIs.

## Decision matrix

| Choice | Decision | Reason |
| --- | --- | --- |
| Stable C facade | **Selected** | Small, versionable, callable from C/Rust and other native toolchains; explicit ownership and status rules. |
| Serialized message stream | Deferred | Useful for isolation or remote execution, but adds scheduling, schema, and latency costs not required for an in-process MVP. |
| Raw egui / Rust DLL ABI | Rejected for MVP | Couples versions, allocators, lifetimes, and unwinding; unsafe lockstep is not a plugin contract. |
| C ABI | **Selected** | `extern C __cdecl`, fixed-width values, and `repr(C)` permit independent probes and a stable facade. |
| Rust ABI | Rejected | Rust ABI and allocator/unwind compatibility are not stable across compiler or DLL builds. |

## Sources and reference material

These sources inform boundaries and terminology; they are not dependencies or
promises of compatibility:

- egui `Context` 0.32.1: https://docs.rs/egui/0.32.1/egui/struct.Context.html
- egui context source 0.32.1: https://docs.rs/egui/0.32.1/src/egui/context.rs.html
- DirectX 11 egui renderer 0.10.0 `src/lib.rs`:
  https://docs.rs/egui-directx11/0.10.0/src/egui_directx11/lib.rs.html
- DirectX 11 egui renderer 0.10.0 `Cargo.toml`:
  https://docs.rs/crate/egui-directx11/0.10.0/source/Cargo.toml
- FFXIVClientStructs repository: https://github.com/aers/FFXIVClientStructs
- Dalamud `SigScanner.cs` (mutable reference; inspect the pinned revision before
  relying on it):
  https://raw.githubusercontent.com/goatcorp/Dalamud/master/Dalamud/Game/SigScanner.cs
