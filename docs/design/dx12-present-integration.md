# Experimental DX12 Present integration contract

## Current status: controlled Present and resize pass

The host now derives expected queue type/node mask from `queue.GetDesc()`;
strict payload identity checks are unchanged. The parent-controlled hardware
Wine/Proton fixture passed 10 overlay/readback/Present callback pairs across
both buffers and ordinary resize, with alternating exact red/green marker
pixels, preserved native background, zero errors, and no suspension.
A fresh queue-B `ResizeBuffers1` case also passed: overlay remained permanently
suspended while two subsequent native Presents succeeded after ordinary resize.
Commands, hashes, raw logs and exits: `/tmp/opencode/andromeda-dx12-present/queue-metadata-fix/`.
Formatting passed. Native Windows/game compatibility and the remaining broader
gate matrix are not established by these controlled tests.

## Historical blockers and diagnosis

The bounded repair pass addressed the previously listed source defects: the
generated `IDXGISwapChain3_Vtbl::ResizeBuffers1` slot is used (slot 39),
permanent suspension and native Present accounting are separated, uncertain
owners are retained, the production offscreen `COPY_SOURCE -> RENDER_TARGET`
handoff is present, and swapchain QI/vtable discovery precedes the shared
install lock.  Focused checks and the existing offscreen hardware test pass.

The earlier parent-controlled prepared-host budget was exhausted before this
bookkeeping repair.  Those two attempts remain archived; this checkpoint does
not launch a host, and any single rerun is separately parent-controlled:

1. `host/run.VIQfFn`: payload initialized, but host window creation failed with
   an invalid window handle before DX12 setup.
2. `host/run.9Oa29z`: corrected window setup launched successfully and captured
   the DX12 queue/swapchain, but creation handoff failed to enable the shared
   Present1 hook.  The first native Present returned `S_OK` and advanced the
   buffer index from 0 to 1; no before/after observer pair or overlay/resize
   pass was established.  Wine then aborted while formatting a
   `RoOriginateErrorW` failure.

The raw final integration log is
`/tmp/opencode/andromeda-dx12-present/host/run.9Oa29z/dx12-present-positive.log`.
The diagnosed Present1 bookkeeping repair is implemented and the parent rerun
`host/run.ydIuVH` confirms probe and DX12 share address `0x6ffffe450dc0` and
original `0x6ffffe3b0e18`: probe reports `created=true`, DX12 `created=false`,
both with `enabled_registry=true`. The hook-enable blocker is resolved.
Native Present returned `S_OK`, advanced index 0 to 1, and reached the
after-original observer. Fixture validation then aborted through Wine's
unimplemented `combase!RoOriginateErrorW`; no positive pixel/resize pass was
established. Raw log: `/tmp/opencode/andromeda-dx12-present/host/run.ydIuVH/dx12-present-positive.log`.
The subsequent user-authorized abort investigation replaced host rich-message
`Error::new` calls with stderr diagnostics plus HRESULT-only `Error::from_hresult`.
Cached `windows-result 0.3.4` confirms the former invokes `RoOriginateErrorW`.
The diagnostic self-test and one controlled rerun completed without that abort.
The rerun exposed `E_FAIL`: "Present did not produce exactly one before/after
observer pair" after native Present succeeded and the after-observer ran.
Raw evidence: `/tmp/opencode/andromeda-dx12-present/rooriginate-diagnosis/prepared/run.YTclUt/dx12-present-positive.log`.
The likely upstream branch is `notify_before` rejecting registration identity;
the host hardcodes expected node mask 0 while the payload uses `GetDesc()`.
Runtime normalization to 1 is a hypothesis, not established by current logs.
The subsequent user-authorized identity diagnosis confirms a fixture metadata
defect: queue A `GetDesc().NodeMask` is 1, but the host's expected metadata
hardcodes 0. Canonical queue/device pointers, adapter LUID, and queue type all
match. `notify_before` rejects exactly `node_mask`; counters become before=0,
after=1, fixture_errors=1, suspended=1, last_error=`0x80070057`.
Raw evidence: `/tmp/opencode/andromeda-dx12-present/identity-diagnosis/prepared/run.SAaJtX/dx12-present-positive.log`.
The narrow next repair is to derive host expected queue metadata from the
actual queue descriptor, preserving strict comparison rather than weakening
the payload check. No behavioral repair was made during this diagnosis.
Default DX11 remains supported; no positive integration/pixel/resize claim is made.

### Present1 bookkeeping repair and focused evidence

`dx11/late_capture.rs` now routes probe and shared DX12 Present1 installation
through one registry-aware helper.  A successful native enable publishes the
same implementation address in `ENABLED_PRESENT1_SLOTS`.  An absent enabled
entry is never inferred from an immutable original: every native enable error,
including `HookError::Enabled`, retains a failed-resident marker and is not
retried.  `hooks/mod.rs` preserves MinHook debug/numeric status and target/slot
details, and the DX12 wrapper includes the implementation address and ABI slot
in propagated errors.

Focused regression evidence covers the production helper path: probe arming
creates/enables once, DX12 reuse observes the same immutable original without
another create/enable, while ambiguous enabled state fails resident without a
retry.  The later Wine `RoOriginateErrorW` abort is
secondary to the missing-observer diagnostic, not evidence against this source
repair.  The final focused suite ran three tests successfully under the cached
Proton prefix; a reversible mutant removing the successful-enable publication
failed the probe-to-DX12 reuse regression as intended.  Commands, raw logs,
mutant results, and source hashes are archived under
`/tmp/opencode/andromeda-dx12-present/present1-fix/`.

The positive offscreen bridge evidence is separate: its native test counters
and pixels pass under the cached hardware prefix, but it is not Present-hook
observer, overlay, resize, or payload proof.  Its latest raw log is
`/tmp/opencode/andromeda-dx12-present/defect-repair/runtime/hardware-offscreen-followup2.log`.

This document defines the **next**, fixture-only gate after
[`dx12-support.md`](dx12-support.md).  It freezes the host/payload protocol
before any swap-chain hook, loader dispatch, or runtime implementation is
written.  This is a contract review artifact, not evidence of DX12 game or
overlay support.

## Scope and feature boundary

The integration is opt-in under an `andromeda-lib/dx12-fixture` feature that
implies `dx12`.  It is not enabled by default and is not a shipping/default
feature.  The protocol declarations live in
`andromeda-lib/tests/dx12-fixture/protocol.rs`; they are fixture-only and do
not add production initialization, Present hooks, a renderer, or a host.

The fixture host must never call the bridge or payload initialization directly.
It starts through the existing early loader, resolves the payload exports, and
uses only the frozen register/query ABI.  A future implementation must share
one hook registry and selection policy across DX11 and DX12 rather than
installing a second independent selection path.

## Frozen ABI

All protocol structures are `#[repr(C)]`, begin with an eight-byte
`{ size: u32, version: u32 }` header, and use version `1`.  Registration and
status buffers are rejected with `E_INVALIDARG` unless their size exactly
matches the compiled structure and their version is `1`.  All counters,
dimensions, indices, flags, and HRESULTs use fixed-width fields; native COM
objects are represented only by borrowed `c_void` pointers.

The only payload exports are:

```text
AndromedaDx12FixtureRegister(const AndromedaDx12FixtureRegistration*) -> HRESULT
AndromedaDx12FixtureQuery(AndromedaDx12FixtureStatus*) -> HRESULT
```

Their Rust function-pointer aliases and NUL-terminated lookup names are frozen
in `protocol.rs`.  Registration supplies one observer callback, opaque user
data, and queue-A identity metadata.  The observer receives a borrowed
`ID3D12Resource*`, borrowed `ID3D12CommandQueue*`, width, height, swap-chain
buffer index, monotonically increasing frame sequence, Present stage/flags,
the exact original-Present HRESULT when available, and canonical queue/device
identity metadata.  It must not retain or release any borrowed pointer.

The status structure exposes at least:

- successful overlay-frame count;
- original-Present return count;
- fixture-error count;
- permanently suspended flag;
- last original-Present HRESULT; and
- last fixture-error HRESULT.

The after-original observer stage carries the exact HRESULT returned by the
original Present.  The same value is also retained in the status counters, so
reporting remains available if an observer callback fails.

## Supported runtime contract

The first fixture host is deliberately narrow:

- an early-created HWND swap chain;
- flip-discard effect;
- exactly two buffers;
- `R8G8B8A8_UNORM`, single-sample, single-node resources;
- one `DIRECT` queue and normal `Present` flags equal to zero;
- `Present1` is forward-only and is not rendered through by this gate;
- no late adapter/queue guessing, HDR, composition, protected content, or
  game-specific behavior.

The host creates queue A and an unused queue B from the same device.  It
records canonical `IUnknown` identity metadata for both and requires the
selected Present queue identity to equal A.  B is a negative-control lineage
fixture, not a fallback.  A mismatch is a fixture error and cannot pass by
silently choosing B.

## Present ordering and resource ownership

For each frame, the hook creates a frame-local wrapper for the current
back-buffer resource.  Overlay rendering uses exactly this state sequence:

```text
PRESENT -> RENDER_TARGET -> D3D11On12 wrapper(In RENDER_TARGET, Out PRESENT)
         -> release/Flush -> PRESENT
```

An observer readback is a separate, explicit ownership scope and is limited to
this sequence:

```text
PRESENT -> COPY_SOURCE -> readback -> PRESENT
```

The observer may inspect or read back only while the resource is in the
corresponding acquired state.  It must restore the resource to `PRESENT`
before returning.  Release, D3D11
flush, a bounded queue-fence wait, wrapper/RTV cleanup, and the CPU-side lease
drop all occur before the original Present is called.  No submitted resource
or owner may be freed while GPU work is uncertain.

After the original Present returns, the hook sends the exact HRESULT to the
after-original observer and updates the status counters.  The original call
is not replaced, retried, or normalized by the fixture.

The normal egui/plugin pass continues to execute.  The fixture-only host may
hide normal windows when needed to preserve an uncontaminated sample at
`[width - 8, height - 8]`; hiding is a host presentation aid and must not
skip the normal UI/plugin pass.

The fixture's deterministic overlay marker is a foreground rectangle covering
pixel coordinates `[16,16]` through `[48,48]` (with the test's documented
inclusive/exclusive convention).  Odd frame sequences use
`[230,40,60,255]`; even frame sequences use `[30,210,70,255]`.  The host
checks both the marker and the preserved background sample.

## Resize, device loss, and suppression rules

Normal `ResizeBuffers` is supported and must be followed by post-resize pixel
assertions.  An external `ResizeBuffers1` is permanently forward-only.  A
narrow internal DXVK path may delegate `ResizeBuffers` to
`ResizeBuffers1(null, null)` while preserving every argument and the exact
HRESULT; it must not invent a new descriptor or adapter selection.

Graphics-object creation suppression is internal and depth-counted.  Nested
creation scopes restore the previous state only when the matching outermost
scope exits.  It must not suppress unrelated application creation.

If a fence wait times out, device removal is observed, or resource state cannot
be proven, GPU state is uncertain: retain all owners and submitted resources
for process lifetime, permanently disable the overlay, set `suspended`, and
never retry or unload those owners.  The original Present path remains the
forwarded path.  This is a fail-closed safety rule, not a recovery claim.

## Evidence status

The parent validation lane exhausted its controlled-host budget after the two
attempts recorded above.  Therefore the following remain unestablished for
this checkpoint: a positive overlay/observer pair, resize behavior, the
draw-disabled mutant, and fresh-process queue-B rejection.  Offline default,
`dx12`, and `dx12-fixture` checks, focused policy tests, owned-source
formatting, architecture, and isolation evidence are separate claims and do
not promote this integration to accepted status.

No runtime implementation, host, hook, loader change, execution, deployment,
or live-game claim is part of this dependency step.
