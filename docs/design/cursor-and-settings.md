# Cursor ownership and host settings

## Accepted intent

Provide a generic OS-cursor handoff while interacting with Andromeda UI and a
broader settings layout, without game-specific code in the platform layer.
Keep plugin management intact. No deployment, live configuration mutation or
game launch is authorized by this implementation work.

## Reference mechanism

Dalamud reference commit: `805421f1ee2350e4e030b4f9c3a88f287e1a9b88`.
`Dalamud/Interface/Internal/InterfaceManager.cs` installs a main-executable IAT
hook for `user32!SetCursor`. Its `SetCursorDetour` suppresses competing host
cursor calls when its last UI capture state and cursor override are enabled;
backend cursor calls remain usable. This is not a system-wide hook. The backend
`Dalamud/Interface/ImGuiBackend/InputHandler/Win32InputHandler.cs` updates the OS
cursor and has a secondary WM_SETCURSOR path. Parent source verification covered
the detour and per-frame capture sampling in InterfaceManager.

The reference exposes runtime cursor properties, not a persisted settings-tab
option. Andromeda's proposed persisted option is therefore its own contract.
This mechanism does not promise suppression of a host-rendered software cursor.

## Implementation and evidence boundaries

Andromeda uses egui, not ImGui. Reuse its generation-stamped interactive regions
and window-thread cursor output, rather than copying ImGui capture flags.
Respect focus, outside-UI forwarding, configuration disablement and current
window generation. Fail without cursor takeover if safe import interception is
unavailable. Do not patch game cursor flags, add FFXIV-specific dependencies or
claim flicker elimination before controlled observable cursor validation.

Settings must expose only implemented controls or clearly read-only facts.
Preserve existing loader/plugin configuration and unknown JSON data when saving;
do not perform filesystem saves on the rendering path. Validate shortcut edits
with the existing parser. Malformed configuration must not be silently replaced.

Verification owners: platform/config implementation specialist for owned Win32
and temporary-config fixtures; designer for egui navigation/control frame tests;
parent for source/artifact review and final repository checks. No live-game
evidence is required or implied by those fixtures. Technical review established
the implementation scopes and shared settings API below for parallel writers.

## Frozen implementation boundary

Platform/config owner: common config files, new `andromeda-lib/src/settings.rs`,
payload initialization in `lib.rs`, and Win32 platform modules/tests. UI owner:
`ui/main_window.rs` and a private sibling `settings_view.rs` plus UI tests.
Preserve `ui/control.rs` and its three plugin-filter tabs. Parent owns this doc.
No new dependencies, updater controls, loader-path mutation or migrations.

The egui-independent `crate::settings` API is:

```rust,ignore
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SettingsDraft {
  pub ui_shortcut: String,
  pub override_host_cursor: bool
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SaveState { Ready, Saving, Saved, Error(String) }
pub(crate) struct SettingsSnapshot {
  pub applied: SettingsDraft,
  pub save_state: SaveState,
  pub config_path: Option<String>,
  pub build_info: String,
  pub cursor_status: String
}
pub(crate) fn snapshot() -> SettingsSnapshot;
pub(crate) fn defaults() -> SettingsDraft;
pub(crate) fn apply(draft: SettingsDraft) -> Result<(), String>;
```

Snapshot reads perform no filesystem/native probing. UI owns its draft; Reset
changes only that draft, Apply validates/enqueues without waiting for disk,
Saving disables editing/submission, failures preserve the draft and previous
runtime values, and success canonicalizes from the applied snapshot. One bounded
worker persists before updating runtime shortcut and cursor preference.

Persist only `uiShortcut` and serde-defaulted `overrideHostCursor` (true) into
the latest valid JSON object, preserving other/unknown nested data. Refuse
malformed input and detected intervening changes. Use same-directory exclusive
temporary creation, complete write/sync and atomic Windows replacement, never
delete-before-rename. Tests use owned temporary paths, not the live config.

Initialize the optional main-EXE cursor import hook once during payload startup,
not DllMain/render/widgets. Check AMD64 PE32+ bounds, import/thunk/name termination,
aligned unique slot and callable retained previous target. Publish forwarding
state/owners before CAS replacement, preserve protections and chain to the
observed previous import target. Missing/unsupported import disables interception
with diagnostics, never broadens patch scope. Partial publication failures are
failed-resident without automatic retry. Restoration CASes only our detour to
the saved pointer; retain callable state for in-flight/chained callers.

Cursor suppression requires enabled preference, installed hook, current HWND
generation, foreground focus and hover or an owned drag. Publish coherent claims
on the HWND thread only after applying our cursor through the DLL's own import.
Detour uses bounded atomic reads, no allocation/locking/logging/egui/filesystem.
Suppress by returning the current cursor; otherwise forward. Withdraw claims on
focus loss, disable, outside movement, drag release, snapshot clear and teardown;
request normal host selection on relinquish without guessing cursor shapes or
changing ShowCursor counts. Keep normal WM_SETCURSOR forwarding.

UI sections: General has build information and main-window usage; Input has
shortcut and OS-cursor preference; Advanced has read-only configuration/cursor
diagnostics. Keep installed/loaded/unloaded plugin views and interactive-region
reporting intact. Tests must assert actual rendered navigation and controls.

Acceptance requires owned Win32 EXE/DLL GetCursor identity evidence for host
competition versus DLL cursor updates, forwarding, focus/disable/outside/drag,
stale generations and CAS restoration; PE rejection/partial-failure tests; owned
config preservation/failure tests; egui interaction tests; final workspace,
formatting, architecture and isolation guards. Unsupported controlled scenarios
must be reported, not replaced by passing only negative/readiness assertions.

## Implementation checkpoint

The UI lane has produced Plugins/Settings workspace navigation, left-hand
General/Input/Advanced navigation, section cards, shortcut/cursor controls and
read-only diagnostics. Existing plugin filters and interactive-window region
reporting are preserved. Draft handling correlates accepted submissions with
saved canonical shortcuts, including completion between frames or while the view
is closed; errors retain edits and pending work disables submission.

Source-level egui regressions cover navigation/reset, saving/error behavior and
raw-to-canonical shortcut completion using a mock apply callback, never real
configuration writes. These tests are **not yet executed**: compilation awaits
the parallel settings backend. Cursor interception and persistence results are
also pending. No implementation acceptance, live flicker claim, deployment,
launch or commit has occurred.

## Blocking production review corrections

The first backend pass is not accepted. Replace loaded-image mutable slices
with bounded owned ReadProcessMemory reads; require AMD64 headers, original
name thunks and terminated tables. Retain callable forwarding-target and payload
owners before CAS, preserving page execution permissions. Failed publication or
protection restoration remains disabled and resident.

Present may publish interaction eligibility, not active cursor ownership. Only
successful HWND-thread cursor application may arm a coherent sequence-validated
claim. Input/lifecycle events withdraw it immediately; disabled, unfocused,
stale-generation or unstable claims forward. Return the actual OS cursor when
suppressing. Relinquishment requests normal host selection on the HWND thread.

Each save job must read the latest valid JSON object and detect changes within
that transaction, rather than permanently comparing against a startup stamp.
Missing configuration must be refused or created as a fully loader-readable
default document. Do not claim race-free coordination with uncooperative external
writers: a final fingerprint check is not atomic compare-and-replace. Handle
worker-start failure explicitly and avoid a second stale shortcut initialization.

Positive cursor fixtures must fail when interception is unavailable and must use
separate EXE and DLL imports to prove backend bypass while already claimed.
Production corrections require parent review before acceptance. Keep the frozen
settings API and UI writer scope unchanged.

The UI integration compile error (a response shadowing the apply callback) is
corrected. The UI lane reports 9 passing GNU/Wine frame tests, but its execution
output was not archived. Parent final validation must rerun and archive these
tests after backend writers reconcile; do not treat this report as full
integration acceptance. Cursor-safety and persistence corrections are still in
progress. User edits in the Rust example plugin and its editor swap file are
outside these implementation scopes and must remain untouched.

Persistence correction evidence is archived under
`target/cursor-settings/persistence-revision-2/`. Parent read the GNU/Wine log:
all 16 configuration tests passed, including latest-file adoption, loader-readable
missing-file creation, transaction-change refusal and injected write/sync/replace
failures preserving original bytes. The production worker now uses a shared
persist-then-apply helper, with owned-temp success/error tests added. Those helper
tests remain unexecuted because the in-flight cursor implementation currently
blocks lib compilation. Runtime busy/disconnected behavior and positive cursor
EXE/DLL evidence remain unverified; no final acceptance is implied.

After compilation unblocked, parent independently built the Windows GNU lib
test executable and archived runs under `target/cursor-settings/parent/`:
all 9 main-window/UI tests and both worker-helper tests passed. The latter assert
successful persistence before runtime callbacks and no runtime callback after
persistence errors. These runs use owned temporary data and do not initialize
the live settings runtime. Cursor production concurrency and the EXE/DLL
fixture's relationship to production interception remain under review.

Second cursor review rejected the current continuity and evidence claims.
Sequence-counter increments did not serialize multiple writers, ordinary messages
unconditionally withdrew ownership, egui Default incorrectly relinquished it,
and handback called DefWindowProc rather than the retained host procedure.
The C EXE/DLL run without a production payload proved only independent imports
and normal forwarding, not production suppression. Its passing result must not
be cited as production cursor ownership evidence.

Required correction: HWND processing alone writes eligibility/claim snapshots;
off-thread invalidation uses a monotonic epoch and refresh notification, with
epoch mismatch immediately forwarding in the detour. Preserve valid ownership
through ordinary input/output messages and DLL-owned cursor changes. Apply egui's
Default as its requested arrow, and relinquish only on genuine invalidation.
Handback must invoke the retained host procedure once per ownership transition,
on the correct thread without locks and only for a current active window.

The replacement fixture must execute the production Rust mechanism from a DLL
with a real HWND, prove host suppression and independent DLL cursor updates
during ownership, verify continuity and custom-host handback, and fail its
positive suppression assertion when interception is deliberately disabled.
Any fixture-only affordance must stay absent from the ordinary production ABI.
No acceptance or live flicker claim is warranted until this evidence exists.

After cancellation paused the cursor lane, the user explicitly chose
"Authorize and resume" in the parent decision prompt. This authorizes a private
compile-time-only fixture interface for the controlled DLL, excluded from normal
builds and the shipping API. Partial cursor changes remain subject to review;
there is no rollback or acceptance implied by cancellation/resumption. Verify
that normal-build exports contain no fixture interface. No live deployment,
game launch or commit is authorized by this fixture decision.

Parent final GNU/Wine payload suite passed all 101 tests. The FFXIV-enabled
workspace check, formatting for the changed common/payload crates, architecture,
core-isolation and diff checks passed; logs are under
`target/cursor-settings/parent-final/`. Workspace-wide formatting is blocked by
unrelated user edits (extra blank lines) in `examples/plugins/rust/src/lib.rs`;
those edits and the editor swap file were left untouched. Revision-3 fixture
claims still require final source-review reconciliation before acceptance.

Final source review accepted the corrected PE reads, serialized claim writers,
retained host handback and genuine production-DLL fixture. It found two remaining
epoch defects: stale queued refreshes could withdraw a newer valid claim, and
publication could stamp stale work with the latest epoch after invalidation.
Qualify/acknowledge refreshes against current claim provenance, and carry the
epoch observed before eligibility validation/application through publication,
rejecting any intervening change. Reenable must invalidate before enabling.
Add immediate post-acquisition message-pump continuity and deterministic
invalidation/publication interleaving tests; require negative-control exit 3.
Existing passing tests do not cover these interleavings. Acceptance remains held.

## Final controlled validation

Revision 4 corrects both epoch handoffs: refresh messages carry generation/epoch
tags and do not cancel current eligibility/claims; application/publication carry
the pre-validation epoch instead of adopting a newer token. Parent read the
production paths and the deterministic invalidation-before-publication test,
including successful fresh-work recovery.

`target/cursor-settings/revision-4/` archives four passing cursor tests and the
actual production-Rust-DLL fixture. The host pumps pending messages immediately
after first ownership, verifies competing EXE calls and repeated cursor messages
remain suppressed, permits independent DLL updates, verifies retained host
handback, and checks off-thread disable/recovery. Positive fixture exit is 0;
the deliberately absent-interception control exits exactly 3 on its cursor
suppression assertion. Source and fixture binary checksums verified successfully.

## Initial-attachment focus correction

The HWND-thread subclass path now seeds the queue's focus bit immediately after
installation by querying `user32!GetFocus` on the owned window thread. It does
not call `SetFocus` or inject a synthetic `WM_SETFOCUS`; a window already
focused before attachment therefore participates in the existing foreground,
generation, hover, and cursor-claim checks. Unfocused and stale-generation
fixture controls must continue to forward host cursor selection.

Parent independently rebuilt and ran all 102 payload GNU/Wine tests successfully
after these corrections. FFXIV-enabled workspace checking, changed-crate
formatting, architecture, core isolation and diff checks passed; evidence is in
`target/cursor-settings/parent-revision-4/`. The normal feature-enabled candidate
is `target/cursor-settings/candidate/andromeda.dll`, SHA-256
`028d3c40a8f0611c5fedb40128971152da4ce33969f4c4d8b0f3ca76ce74f456`.
Its PE inspection confirms fixture exports are absent. The worker/config and
UI evidence above remains valid; no live user configuration was modified.

Implementation is ready for user review, uncommitted and undeployed. Controlled
Wine results do not establish live-game flicker elimination, native-Windows or
ReShade coexistence, nor software-cursor suppression. Native protection-failure
injection and every external-hook interleaving are not exhaustively covered.
Workspace-wide formatting still reports unrelated Rust-example blank lines,
which were preserved along with the user's editor swap file.
