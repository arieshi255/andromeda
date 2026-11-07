# UI subsystem design

Status: **MVP accepted 2026-10-23**. The host-owned egui overlay foundation,
truthful plugin inventory window, configured shortcut, and plugin ABI dispatch
are implemented and exercised by the Windows GNU/Wine integration suite.
Native Windows/game validation remains separate work.

## Goals and constraints

- DX11 is the first concrete backend. The egui core and Win32 input boundary must not
  depend on DX11 so Vulkan and DX9 can be added as separate adapters later.
- The host owns the egui `Context`, every frame, input collection, platform output,
  renderer, swapchain resources, and recovery. A plugin owns its application/value
  state and only borrows a frame-scoped UI facade.
- No egui types, Rust references, trait objects, `HWND`, COM interfaces, or Rust ABI
  cross a plugin DLL boundary. The Rust SDK may provide typed wrappers, but those
  wrappers compile down to the C ABI.
- The overlay is best effort for recoverable overlay errors. A plugin fault is
  quarantined where the ABI boundary can return; native access violations, memory
  corruption, process aborts, and hangs can still terminate or stall the game and
  must not be described as catch-and-continue cases.

The current implementation has the host-frame closure, token-only `AnUiV1` facade,
per-target DX11 ownership, bounded input/reset handling, Present/resize
continuations, and renderer-binding state guard described below. The designer's
latest targeted host run reached 58 Windows GNU/Wine tests, including real C and
Rust plugin callbacks, the `WH_GETMESSAGE`/HWND handshake, destroy-window/rebind
generations and release, WARP/DXVK destroy/recreate coverage, and interactive
control-window regressions. Parent confirmation of the latest captured host log
remains pending. These results do not establish native Windows/game behavior or
make the accepted contract optional.

## Ownership and frame lifecycle

The MVP has one `UiHost` for one selected presentation target, with a stable host
context and renderer lifetime. A target is selected explicitly (window/swapchain
identity and backend), not by silently using the first entry in `RENDER_TARGETS`.
Additional targets are suspended and receive no plugin dispatch. The host state is
owned by the render thread and is never moved into a plugin.

For each eligible Present on the render thread:

1. Resolve the target and verify its device, dimensions, format, and generation.
2. Drain input events collected by the Win32 thread into an egui `RawInput` owned by
   the host. Add time, screen rectangle, pixels-per-point, modifiers, pointer events,
   key events, text, and focus state; never synthesize a permanently empty input.
3. Call `Context::begin_pass` once. Invoke each enabled plugin synchronously through a
   host callback. The callback receives a frame-scoped facade backed by a checked
   uint64 scope token, not `&mut egui::Ui`.
4. End the pass once, apply platform output, tessellate, and render through the
   backend adapter. MVP sets `max_passes = 1`: draw exactly once for this eligible
   presentation. A repaint request or layout that would converge later is handled on
   a later presentation, never by replaying this pass.
5. Restore the host's captured DX11 state (at least render targets, viewport, scissor,
   blend/depth/rasterizer state, shaders, buffers, and relevant bindings), then call
   the per-hook original Present with the original arguments and preserve its HRESULT.

No mutex is held while entering plugin code. Plugin callbacks are serialized in the
single-target MVP. Ordinary callback re-entry is forbidden, but a deliberately
declared nested scope may call back from the host into the same plugin (for example,
the panel body); it receives a distinct child scope token and is bounded by host
depth limits. A different plugin, Present, or host rendering cannot be called from a
plugin callback. Rust SDK panics and returned ABI errors are contained at the SDK/ABI
boundary, the plugin is quarantined, and the frame is abandoned. There is no promise
that an SEH boundary catches access violations or corruption, and no attempt to
continue after aborts or hangs.

For a recoverable overlay error, skip overlay work and call the per-hook original
Present with its original arguments. The original function pointer is immutable after
hook installation, is mandatory for installation to succeed, and is never guessed
from the target registry. No mutex or registry lock may be held while calling it. The
fail-open rule is not a general exactly-once
guarantee across game Presents: the hook must avoid duplicate calls within its own
normal control flow, while process faults, re-entry, or an absent/invalid hook may
prevent a call. The not-found target path must use that hook's stored original rather
than returning a fabricated success HRESULT.

The host must guard re-entry (thread-local `in_overlay_frame`) and avoid overlay work
for recursion, teardown, unsupported Present flags, or a stale target. Each hook
invocation has one normal original-Present continuation, including early returns, and
returns its original HRESULT.

## Plugin interaction model

Plugin windows and widgets inherit Andromeda's charcoal/purple/blue theme and
Noto typography automatically through the shared host context. The theme and
bundled multilingual font fallbacks are installed when `UiFrameState` is created,
before the first plugin callback, and remain active when the main control window
is hidden. The overlay uses its dark palette independently of the OS theme.
The host control window restores the shared style after its temporary
resize-decoration overrides. This applies to both `panel` and `panel_ex`, including
nested windows; plugins require no theme configuration or ABI changes.

The primary API is a small C immediate-mode facade. The ABI is negotiated once through
the upcoming [plugin API](plugin-api.md), which is the authority for plugin loading
and ABI negotiation. Each plugin receives one function table with `major`, `minor`,
and `struct_size`; compatible additions are gated by that size/version. Widget calls
are table members, not individually exported functions and do not repeat a version
argument. Conceptually:

```c
/* AnHeader, AnStr, AnStatus, AN_CALL, and field rules are defined authoritatively by
   plugin-api.md; this is only a UI-table shape sketch, not a shipping header. */
typedef uint64_t AnUiScope; /* registry token, never a dereferenced pointer */
typedef struct AndromedaUiId { uint64_t value; } AndromedaUiId;

typedef AnStatus (AN_CALL *AnUiCallback)(AnUiScope scope, void *user);
typedef struct AnUiApi {
  AnHeader header; /* struct_size, major, minor; plugin-api.md is authoritative */
  AnStatus (AN_CALL *panel)(AnUiScope, AndromedaUiId, AnStr,
                            AnUiCallback, void *user);
  AnStatus (AN_CALL *label)(AnUiScope, AnStr);
  AnStatus (AN_CALL *button)(AnUiScope, AndromedaUiId, AnStr,
                             uint8_t *clicked);
  AnStatus (AN_CALL *checkbox)(AnUiScope, AndromedaUiId, AnStr,
                               uint8_t *value);
  AnStatus (AN_CALL *slider_f32)(AnUiScope, AndromedaUiId, AnStr,
                                  float *value, float min, float max);
  AnStatus (AN_CALL *input_text)(AnUiScope, AndromedaUiId, AnStr,
                                 uint8_t *bytes, uint32_t *len,
                                 uint32_t capacity, uint8_t *changed);
} AnUiApi;
```

The snippet is not a shipping header: names, packing, calling convention, UTF-8
semantics, and negotiation rules come from [plugin-api.md](plugin-api.md). The
important UI rules are:

- Table calls return `AnStatus` and use the negotiated `AN_CALL` function-pointer
  convention. Inputs and outputs are pointer-plus-length or fixed-width scalar types;
  null pointers, invalid UTF-8, range errors, and stale tokens are rejected without
  unwinding. `AnStr` follows the UTF-8 contract in plugin-api.md and is not
  NUL-terminated.
- `AnUiScope` is a uint64 generation token looked up in a host registry; it is
  never a pointer and is never dereferenced. Every call validates host identity,
  frame generation, scope kind, thread identity, and active callback membership. The
  frame token expires at callback return. A nested callback receives a distinct active
  child scope token, also invalidated on return; no token is retained by the plugin.
- Nested layout uses synchronous scoped callbacks (`panel(..., body, user)`), so the
  host controls egui's closure and stack. This is deliberate host-to-same-plugin
  re-entry only, not an invitation to store callbacks or call other plugins.
- Widget IDs are supplied by the plugin and must be stable across frames. v1 should
  document an ID scheme (for example, plugin namespace plus explicit path/hash),
  reject zero/reserved IDs, and warn on duplicates in one frame. IDs are not pointer
  addresses or labels.
- Value pointers are borrowed only for the call. The plugin owns values and applies
  mutations after a successful call; the host does not retain a pointer. This avoids
  a cross-DLL lifetime contract while still allowing immediate-mode controls.
- Strings are borrowed for the call. The bounded `input_text` control additionally
  uses plugin-owned UTF-8 storage and an in/out byte length; the host commits an
  edit only when it fits the supplied capacity and reports that commit explicitly
  through `changed`. Invalid UTF-8 and short output buffers do not partially write.
- Arbitrary painting, menus, tables, drag-and-drop, custom fonts, multi-viewport
  windows, and raw egui escape hatches are excluded from v1.

The Rust SDK is a convenience layer with `UiFrame<'frame>`, checked typed `Scope`, `Id`, `Text`, and
Rust closures that invoke the C functions. `#[repr(C)]` applies to its ABI
declarations only; SDK convenience wrappers need not themselves be ABI structs. The
SDK must use stable primitives in those declarations, must not expose egui in public
plugin-facing types, and must not rely on Rust allocator compatibility. It catches
panics only where SDK unwinding is enabled and the boundary can safely contain them.
A separately versioned Rust-in-process
API may be considered later, but is not this ABI.

## Host control window and shortcut

The host control window is game-agnostic and independent of plugin frame
callbacks. It starts closed. The configured `F12` shortcut opens and closes it
through an atomic, idempotent, thread-safe visibility control; it is not a
plugin callback and does not gate plugin drawing. The title-bar `X` closes the
window through the same control path. `F12` replaces the previous Insert-key
capture toggle, not the original main-window toggle. Configuration is read and
applied before hook installation, with no startup-ABI change and no live
reload.

The input path balances the activating key edges: modifier ownership is
preserved for the whole chord, repeated key events do not retrigger the
shortcut, and the shortcut's key/modifier messages are consumed until the
chord is released. Native game input outside that owned chord remains
forwarded. This behavior is shared by production and test paths; there is no
test-only conditional behavior fork.

The window snapshots the manager's truthful inventory into three selectable
tabs: Installed, Loaded, and Unloaded. Inventory entries include manifest
failures, duplicate IDs, incompatible entries, game-gated entries pending
verification, and resident modules. `Loaded` means active. `Unloaded` means
inactive; it does not hot-unload a DLL, and the UI states exactly: “DLL remains
resident until the game restarts.” No hot-load or unload action is presented.
The selected tab is stable across frames. Headless egui tests inject actual
pointer press/release events into the rendered tab response rectangles and
verify the filtered visible rows, empty state, resident copy, and title-bar
close behavior; these are view tests over fixture snapshots, not plugin-catalog
ownership tests.

The alternate FFXIV `/andromeda` command is documented separately in
[FFXIV UI command](ffxiv-ui-command.md). It requests the same host-owned
visibility control and does not make native FFXIV support active while the
verified-build gate is empty.

## egui execution and side effects

MVP fixes one `begin_pass`/`end_pass` pair and `max_passes = 1` per eligible
presentation. There is no automatic replay: layout may converge on the next
presentation. Plugin callbacks may update plugin-owned values, but side effects must
be driven by returned events or queued plugin state. A button's `clicked` output is
delivered at most once in that pass. Host APIs for file I/O, network, process control,
and device operations are not available from the UI facade.

The host owns `FullOutput`: copied platform output is applied after all plugins, with
cursor changes, clipboard requests, text/IME requests, and repaint requests mediated
by the host. Plugins cannot directly set the OS cursor, clipboard, focus, or repaint
rate. Repaint scheduling is coalesced per host target.

## Thread, input, focus, DPI, and IME contract

- The WndProc hook is the input thread. It records a bounded, timestamped event queue
  keyed by `HWND` and consults the host's cached capture policy. It consumes only the
  policy-selected messages while capture is active and otherwise forwards the
  original WndProc; it does not call egui or plugin code. Installation and removal
  must preserve the game's original procedure and handle subclass changes.
- The Present/render thread drains the queue and is the sole owner of egui context,
  plugin UI callbacks, renderer state, and platform-output application. It must not
  wait on the WndProc thread. On overflow, the queue emits an input-reset marker,
  clears pressed-key/button state, and reports diagnostics; it cannot promise to
  retain critical events indefinitely, which prevents stuck keys without blocking.
- Input is associated with the selected target window. On focus loss, synthesize an
  egui focus-loss/reset state and clear pressed keys/buttons. Hit-testing/capture is
  host policy, cached for WndProc use: when the overlay wants pointer or keyboard
  input, the hook consumes only selected messages; otherwise all messages pass
  through. The policy is observable/configurable and is separate from the F12
  visibility shortcut; it must never swallow unrelated game input accidentally.
- Convert client coordinates to logical egui points using the target's current DPI
  and framebuffer size. Handle `WM_DPICHANGED`, resize, and monitor changes without
  mixing old scale with new events. `WM_CHAR`/`WM_UNICHAR`, composition, candidate,
  and commit events are separate text/IME data; do not derive text only from keycodes.
   IME placement is a host-mediated platform output operation and is v1-scoped to the
   selected HWND, not a plugin-controlled HWND.
- Platform operations that require the HWND thread (for example, IME placement or
  clipboard/cursor work where the platform requires it) are marshaled through a
  non-blocking host queue for that thread. Unicode `CopyText` uses HWND-owned
  movable UTF-16 clipboard storage; Ctrl+C/X/Paste and Win32 IME preedit/commit
  events are translated on the HWND thread. Platform output is stamped with the
  originating HWND generation and posted to that HWND, so destroyed-window output
  cannot replay after rebinding. The Present thread neither waits for that queue
  nor assumes every HWND operation is safe from the render thread.
- If WndProc and Present observe different window generations, discard events for the
  stale generation. All queue and focus state is cleared during target destruction.

### Win32 platform ownership

The maintained Win32 boundary is `andromeda-lib/src/platform/win32/`. Its
`state.rs` owns the single bounded input queue, HWND-generation atomics,
generation-stamped interactive snapshot, and platform-output queue. `window.rs`
owns subclass installation, binding, `WM_NCDESTROY`, and the render-owner TLS
retirement callback. `input.rs` is the WndProc producer/Present consumer;
`capture.rs` owns the cached hit-test/keyboard policy; `shortcut.rs` owns only
configured shortcut edges; and `clipboard.rs`, `ime.rs`, and `output.rs` own
their respective native operations.

The queue mutex is never held while invoking egui, plugin code, or waiting for
the other thread. The actual lock nesting is operation-specific: `bind_target`
and DPI invalidation acquire the queue and then the interactive snapshot
(`QUEUE -> snapshot`); ordinary message reads acquire the snapshot before the
queue; and window teardown clears the snapshot before draining the queue and
output queue. Publication and every later read validate the HWND generation,
so a rebind cannot inherit old geometry or platform output.
The facade at `platform/win32/mod.rs` is the only runtime entry point; no
egui/plugin callback is reachable from the WndProc path.

## Backend and DX11 adapter boundary

The backend-neutral layer owns context, input, output, target selection, frame
ordering, and plugin dispatch. A `RenderBackend` adapter owns only GPU translation:
device/swapchain identity, target/view creation, texture upload, paint submission,
state backup/restore, resize, and device-loss recovery. Its interface must consume a
backend-neutral paint packet (or an internal egui packet) and return a recoverable
status; no DX11 interface leaks into the plugin ABI.

The DX11 adapter is the MVP. It uses the device/context/swapchain captured when the
target is registered, creates its own backbuffer RTV, and renders into that RTV while
preserving the game's pipeline. The device-scoped egui renderer is distinct from the
target-scoped backbuffer RTV; device resources may survive a target resize while the
RTV cannot. It must not use a global `RT_VIEW` for every target, nor assume the first
`RENDER_TARGETS` item is the game target.

The mechanical implementation is isolated under
`andromeda-lib/src/graphics/dx11/`: discovery and immutable continuations are
owned separately from factory/swapchain hooks, target generations, resize
leases, render resources, and the state guard. `UiHost` owns one
`Dx11RenderResources` value for the Present-thread device, context, renderer,
and frame-local RTV creation/reset boundary. `ui/mod.rs` remains responsible
for egui begin/end-pass ordering, plugin drawing, interactive/platform-output
publication, and invoking that graphics facade; it does not own individual
DX11 COM resources or state backup/restore.

MVP has one selected target. Adapter discovery proposes candidates matching the game
HWND; ambiguity disables overlay selection with a diagnostic rather than guessing.
Additional swapchains are registered but suspended with no plugin dispatch and no
concurrent callback. On resize, release every backbuffer reference (including the
RTV and any views held by the adapter) **before** calling the game's original
`ResizeBuffers`. Recreate target resources only after that call succeeds; on an error,
device removal, or invalid format, bypass overlay rendering and preserve the original
result until a later successful rebuild.

DX11 state preservation is an implementation-reviewed requirement, not supplied by
the current renderer: capture and restore every modified binding, including render
targets, viewport/scissor, blend/rasterizer, vertex/index/constant buffers, input
layout, shaders and shader resources, samplers, and disabling/restoring HS, DS, and
GS as well as depth-stencil state. The known `egui-directx11` renderer does not save
the host state, so the adapter must wrap it with explicit backup/restore or an
equivalent isolated submission strategy.

Vulkan and DX9 are later adapters, not thin aliases: command-buffer/synchronization
and queue ownership differ for Vulkan, while DX9 device/state/shader constraints and
egui renderer support differ for DX9. Each adapter needs its own target discovery,
state preservation, resize/loss rules, and acceptance tests before being enabled.

## Lifecycle and failure states

`Unregistered -> Registered -> Ready -> Rendering -> Suspended -> Rebuilding -> Ready`
is the host target state machine. `Destroyed` is terminal. Registration records
backend, swapchain/window identity, device generation, and the original Present
function. `Suspended` covers minimized/zero-size and unsupported modes; it must still
forward Present. `Rebuilding` owns no old views and cannot invoke plugins until
resources are valid.

Plugin lifecycle is `Loaded -> Enabled -> FrameCallback -> Disabled/Quarantined`.
Registration validates the negotiated table, descriptor size, unique plugin ID,
callback, and declared capabilities. There is no hot unload: the DLL is retained
until process exit, including after quarantine, so fault cleanup cannot execute
through unloaded code. A normal disable is cooperative only and takes effect after
active callbacks drain; its normal stop cleanup may then run. A fault skips plugin
cleanup and prevents future dispatch; cleanup is not attempted through a faulted
callback.
A callback timeout budget is diagnostic only in v1 (no thread killing); a hang can
still hang the host process.

## MVP acceptance checks

1. A plugin can render a panel with label, button, checkbox, and f32 slider using only
   the C facade; a Rust SDK test proves no egui type appears in its public API.
2. Nested panel callbacks work; each child scope has a distinct uint64 token, while
   retaining a token or using it on another thread returns a stale/invalid-handle
   status. Duplicate and unstable IDs are diagnosed.
3. WndProc events produce correct pointer, key, text, focus-loss, DPI, and IME input;
   cached capture consumes only selected messages, and overflow emits an input reset.
4. DX11 rendering preserves a known host pipeline, rejects ambiguous target
   selection, releases backbuffer references before `ResizeBuffers`, recreates only
   after success, and leaves no lock held across a plugin callback.
5. Recoverable failures (missing target, renderer error, plugin panic/invalid return,
   re-entry, minimized window) use the stored hook original with unchanged arguments
   and HRESULT. Tests also document that native faults/hangs are not catch-and-continue
   guarantees.
6. Additional targets remain suspended, plugin callbacks are serialized, and
   shutdown drains normal callbacks without hot-unloading quarantined DLLs.

## Deliberate exclusions and open decisions

MVP excludes multiple egui viewports/native plugin windows, plugin-defined custom
painting/textures, docking, accessibility bridges, gamepad input, remote UI, and
cross-process plugin calls. Open decisions requiring architecture review are the
candidate scoring rule when several swapchains match an HWND (ambiguity currently
disables), the precise DX11 state-backup implementation, and the platform-operation
marshaling queue for HWND-thread work. ABI naming, calling convention, UTF-8, and
struct layout are decided by plugin-api.md, not here. None should be resolved by
exposing egui or raw graphics handles to plugins.

## Source references

- egui 0.32.1 context/pass behavior: [context.rs](https://raw.githubusercontent.com/emilk/egui/0.32.1/crates/egui/src/context.rs)
- egui-directx11 0.10.0 renderer/output behavior: [lib.rs](https://raw.githubusercontent.com/NekomaruQwQ/egui-directx11/0.10.0/src/lib.rs)

## Foundation implementation gaps

The current foundation has a callable host-frame closure for the integrated plugin
manager, a host-owned token-only egui facade, per-target DX11 ownership, bounded
input/reset handling, Present/resize continuations, and a full renderer-binding
state-guard boundary. The facade provides the canonical `AnUiV1` table,
frame/session/thread-validated scopes, bounded UTF-8 strings, hierarchical
stable widget IDs, real label/button/checkbox/slider operations, nested panels,
panic cleanup, and stale-token rejection. Target replacement retires generations,
releases old resources, discards old-window outputs after `NCDESTROY`, and
supports same-owner recreation; a callback-owner change quarantines/revokes and
requires restart. The remaining gaps are:

The host control window is a separate visibility-controlled layer drawn once before
independent plugin frames. Its Installed, Loaded, and Unloaded tabs render the
truthful plugin-manager status snapshot without unsupported load/unload actions;
resident but inactive native modules are explicitly shown as resident with the
copy “DLL remains resident until the game restarts.” The shortcut comes from
canonical `UiShortcut` configuration, defaults to F12, and consumes the complete
owned modifier chord through key-up without affecting ordinary game input.

- complete Win32 parity: key-repeat policy and full-cursor variants are not broad
  platform claims; the
  selected target now requests a non-blocking `WH_GETMESSAGE` handshake, which
  installs and chains the WndProc on the HWND thread. Installation is idempotent,
  lifecycle messages are forwarded, and capture-off input is not delivered to egui;
  focus-loss and queue-overflow paths synthesize releases for held keys/buttons;
- complete platform-output execution on the HWND thread: the hook drains queued
  output, maps basic cursor icons, writes Unicode clipboard text, and applies basic
  IME composition placement; IME candidate-window behavior and native
  IME-provider composition/candidate are not tested end-to-end here, and broader
  text translation remains platform-dependent. Native clipboard, malformed payload, HWND lifecycle,
  generation-staleness, and IME lifecycle fixtures are covered, but delayed
  clipboard render/reentrant behavior remains untested;
- full device-replacement recovery remains under investigation;
- native Windows/game smoke validation. Wine cannot establish FFXIV behavior;
  WARP render-result, lease-before-original, and destroy/recreate coverage are
  fixture evidence only;
- Vulkan and DX9 adapters, which have no implementation. Native egui Rust access
  remains deferred; the C ABI contract is unchanged.
