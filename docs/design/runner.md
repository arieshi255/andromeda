# Rendering test consumer

Status: DX11 default and explicit native DX12 runner validated under cached
Wine/Proton hardware stack (2026-10-30); native Windows remains unverified.

## Contract

`andromeda-runner` is a visible, game-independent rendering host. Its default
`--backend dx11` path renders through the maintained Sokol Rust APIs; explicit
`--backend dx12` uses the runner's native D3D12 path. Both render the same
backend-neutral spinning cube scene. The DX12 path is an ordinary runner
backend, not the separate fixture host or its register/query ABI.

The bgfx-rs 0.20.0 spike failed because its native package hard-codes MSVC inputs
on Windows GNU. Official Sokol bindings at
`b7c2bb487ee250d90d3adcdf21665595b918fd1e` compile and initialize D3D11 with a
narrow build-script correction for target selection and Windows linking.

The supplier snapshot belongs at `third_party/sokol-rust`, excluded explicitly
from workspace membership, with license, upstream hashes, and the sole permitted
build-script patch verified separately. No blanket vendor exemption or weakened
first-party 2,000-line cap is allowed. Track the workspace lockfile for repeatable
application builds. The renderer dependency belongs only to the runner.

## Startup and CLI

- Default: load `andromeda.dll` beside the executable, resolve and synchronously
  call `inject_andromeda_entrypoint`, then enter the selected backend loop.
  Device creation follows framework initialization for both backends.
- `--framework PATH` selects an explicit payload. Missing DLL/export or false
  initialization is a failure, not silent standalone rendering.
- `--standalone` deliberately skips framework loading. It conflicts with
  `--framework`.
- `--backend dx11|dx12` selects the renderer; omission keeps DX11. For example:
  `andromeda-runner.exe --backend dx12 --standalone --frames 120`.
- `--frames N`, `--fixed-dt SECONDS`, `--width N`, `--height N`, and `--help`
  provide bounded, deterministic test runs and ordinary interactive operation.
- Keep the payload resident, including after failed initialization. This direct
  payload test path does not replace the separately tested injection bootstrap.
- The Sokol init callback verifies a valid graphics context and
  `Backend::D3d11`; the explicit native path does not enter Sokol. Neither path
  silently selects another backend. All Sokol FFI callbacks contain Rust
  unwinding; the native Win32 window procedure is non-panicking and has no
  Rust-owned callback state.
- Clean up SGL, then Sokol graphics for DX11; the native DX12 path waits its
  fence, releases swap-chain/depth resources, destroys its HWND, and returns
  normally. Do not force process success from cleanup to hide native teardown
  errors.
- Emit a concise final result identifying backend, actual rendered frame count,
  framework mode, and successful cleanup/return. Report failures with nonzero exit.

## Scene handoff

The designer owns `andromeda-runner/src/scene.rs` and the visual choices. Its
backend-neutral interface is:

```rust
pub struct Face { pub vertices: [[f32; 3]; 4], pub color: [f32; 3] }
pub const FACES: [Face; 6];
pub struct Pose {
  pub eye: [f32; 3], pub target: [f32; 3], pub up: [f32; 3],
  pub fov_degrees: f32, pub rotation_degrees: [f32; 2]
}
pub fn pose(elapsed_seconds: f64) -> Pose;
pub const CLEAR_COLOR: [f32; 4];
pub const WINDOW_TITLE: &str;
pub const DEFAULT_WIDTH: u32;
pub const DEFAULT_HEIGHT: u32;
```

The DX11 renderer consumes these through Sokol's portable immediate-mode layer
(`sokol::gl`, not an OpenGL backend), using its built-in shaders and matrices.
The native DX12 renderer consumes the same constants directly with its own
D3D12 vertex/index buffers, shaders, depth buffer, and projection matrix. Do
not route the ordinary path through the fixture protocol or copy generated
shader modules.

## Evidence path and ownership

- Dependency lane: verify the supplier snapshot, narrow patch, Windows GNU link,
  runtime D3D11 selection, and architectural isolation.
- App lane: CLI/error tests, normal shutdown, positive draw counts, and explicit
  dynamic framework loading without a Rust dependency on the payload crate.
- Parent verification: dedicated Wine runs on the existing Wayland session, time-separated cube
  images, F12 framework UI, actual example-plugin frame activity, resize and
  minimize/restore, missing-DLL failure, and process exit.
- Parent-controlled native DX12 acceptance now passes through the actual Cargo
  test harness: cube pixels changed (`10406` first frame, `12828` after resize),
  all six fences completed, and the minimize/restore resize path executed.
  The reversible draw-disabled mutant failed the substantial non-clear pixel
  assertion, confirming that the acceptance is not draw-count-only. This is
  evidence for the ordinary runner's native renderer path only; it does not
  establish payload hook, game, or deployment behavior.
- The ignored close-event regression is a separate native lifecycle gate. It
  submits one real frame, posts `WM_CLOSE` through the owned window, observes
  `WM_DESTROY`/`WM_QUIT`, verifies `IsWindow=false`, performs shutdown with a
  completed fence, and passes without a second `DestroyWindow`. Its reversible
  old-shutdown mutant fails with
  `shutdown.DestroyWindow failed HRESULT=0x80070005`, identifying the dead-HWND
  double-destroy path that produces `E_ACCESSDENIED`.
- A separate user runtime using a different Wine/DXVK/vkd3d-proton stack now
  confirms that framework mode (without `--standalone`) reaches the Andromeda
  UI and renders, while the remaining `E_ACCESSDENIED` occurs on exit. That
  user-runtime observation is separate from the cached-Proton regression
  evidence above; parent review must still confirm the same stage on the user
  runtime. No startup workaround is implied.
- Deliberately disabling cube submission or framework loading should invalidate
  the corresponding rendering or interoperability proof where practical.

Xvfb and new display servers are prohibited for current GUI acceptance. The
host's confirmed display is `WAYLAND_DISPLAY=wayland-1` with
`XDG_RUNTIME_DIR=/run/user/1000`; `wayland-0` is absent. Capture only the runner
window, never an unrelated active window or the full user desktop. Historical
Xvfb probes are not current visual acceptance evidence.

## Current runner verification

Latest ordinary-runner evidence: `/tmp/opencode/andromeda-runner-dx12/parent/`.
DX12 standalone, default DX11 standalone, and DX12 with a non-fixture
`andromeda.dll` each submitted five frames and returned zero with
`cleanup=true returned=true`. The payload case reports `framework_loaded=true`
and DX12 hook adoption, not independent overlay-pixel or plugin proof.
The actual native-renderer test verified pre-Present cube pixels, changed poses,
background preservation, window minimize/restore, resize, and completed fences.
Its draw-disabled mutant failed the positive pixel assertion. Workspace check,
formatting, architecture and isolation guards passed.

## MinHook relative-displacement regression

The framework-mode runner panic was traced to `min_hook_rs` 2.1.0's
overflow-checked addition after casting a negative RIP-relative `i32`
displacement to `u64` while creating the Present hook trampoline. All five
workspace consumers now require 2.2.1. The regression test
`andromeda-common/tests/minhook_relative.rs` places its data word before an
owned executable `mov eax, [rip + disp32]; ret` fixture and asserts the real
trampoline, enabled detour result/counter, and disabled original result. It
does not claim that every MinHook relocation path is proven; in particular,
the 2.2.1 `new_disp` cast is not a range check.

The old-version failure is separately established by the reproduced
`target/runner-panic-parent/` framework-mode log (the 2.1.0 trampoline panic),
and by `scripts/check-minhook-relative.sh`, whose isolated 2.1.0 harness fails
with that overflow while the 2.2.1 workspace fixture passes. After rebuilding
both payload and runner, standalone and framework-mode debug runs each rendered
five D3D11 frames and exited zero with `cleanup=true returned=true`; framework
mode also reported `framework_loaded=true`. Logs are under
`target/runner-panic-parent/`. No runner backend, graphics hook policy, or
failed-resident behavior is changed by this dependency-only fix.

Shared verification also passed 35 common, 16 bootstrap, and 9 runner Wine tests,
the two-profile native hook fixture and its expected-failing skip-enable mutant,
workspace/opt-in checks, formatting, and architecture guards. All five MinHook
consumers passed MSVC Rust test-graph checks. An additional MSVC runner cross-check
was blocked by the vendored Sokol C build's Linux-target selection and missing
D3D11 headers on this host; that toolchain limitation is separate from the
reproduced and fixed Windows GNU/Wine panic.

Wine/software-driver evidence is not native Windows/game validation. The
feasibility spike's forced exit from cleanup proved only context/frame activity;
normal application teardown is a required implementation gate.
