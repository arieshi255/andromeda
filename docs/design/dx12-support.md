# Experimental D3D12 first gate

This gate is **off by default**. Enable the `andromeda-lib/dx12` feature to
compile the bounded D3D11On12 bridge. It does not change the existing DX11
hooks or `UiHost`, and it is not a claim of DX12 game support or full overlay
integration.

## Contract frozen by this gate

The caller supplies an explicit `ID3D12Device` and `DIRECT`
`ID3D12CommandQueue`. The bridge checks the queue type and canonical COM
`IUnknown` identity of the queue's device before creating D3D11On12. It owns a
private D3D11 device/context and the existing `egui_directx11::Renderer`.

The only accepted target is a bounded, single-sample, one-mip,
`R8G8B8A8_UNORM` 2D texture with `ALLOW_RENDER_TARGET`. The caller hands the
resource to `wrap_target` in `RENDER_TARGET`; the wrapper is created with
`InState: RENDER_TARGET` and `OutState: COPY_SOURCE`. Acquire records hazard ownership
and does **not** assume or insert a `PRESENT -> RENDER_TARGET` barrier. PRESENT
is deliberately outside this gate.

The acquire scope always calls `ReleaseWrappedResources` and `Flush`, including
when renderer code returns an error or unwinds. `Flush` is submission, not GPU
completion. The caller owns completion: retain the wrapped target, RTV, and
all D3D12 resources until a known queue fence completes. The native test drains
the queue before dropping/recreating a target; uncertain or timed-out waits are
errors and must not continue.

## Evidence and exact commands

Commands are run from the repository root with the checked-in nightly toolchain
and populated local Cargo cache; no dependency or lockfile changes are needed:

```text
cargo check -p andromeda-lib
cargo check -p andromeda-lib --features dx12
cargo test -p andromeda-lib --features dx12 --no-run
cargo fmt --all -- --check
```

The `cargo test --no-run` command builds the Windows GNU test executable but does not execute
it. The positive native test is:

```text
cargo test -p andromeda-lib --features dx12 \
  graphics::dx12::native_tests::warp_egui_wrapped_texture_readback -- --nocapture
```

The explicit hardware diagnostic uses the same bridge, egui output, repeated
color, resize/recreate, copy, and positive pixel assertions:

```text
cargo test -p andromeda-lib --features dx12 \
  graphics::dx12::native_tests::hardware_egui_wrapped_texture_readback -- --nocapture
```

It enumerates adapters, rejects software adapters, and selects one explicit
nonsoftware adapter. The log records its description, VendorId, DeviceId, and
LUID; there is no fallback or passing skip. Fallible bridge creation, wrapping,
clear, egui renderer creation/render, copy, map, and readback stages preserve
their HRESULT in the diagnostic.

The WARP test must run in a native Windows environment with a real D3D11On12/WARP
implementation. Do not run it under known Wine environments whose builtin
11on12 implementation is a stub; native execution remains a separate
acceptance gate. Its markers identify body entry/completion, adapter,
dimensions, fence values, and readback pixels. The rectangle assertions are
positive assertions: disabling the egui draw makes the test fail rather than
silently passing on the clear background.

An approved dedicated Wine-runtime attempt was performed on Linux using the
existing cached UMU-Proton-10.0-4 pair (DXVK `v2.5.1-1-gd96fa540` and
vkd3d-proton `vkd3d-1.1-4904-g21a49c97`) in scratch prefixes under
`/tmp/opencode/andromeda-dx12/`. The explicit hardware test selected
`AMD Radeon RX 9060 XT (RADV GFX1200)` (`VendorId=0x1002`,
`DeviceId=0x7590`, LUID `0x00000000000003F4`), created the
device/queue/bridge, wrapped and cleared the target, rendered egui, read back
both colors, and passed resize/recreate with positive pixels. This is runtime
evidence for the bounded bridge under the cached Wine graphics stack, not
native WARP evidence or a full DX12 overlay claim.

The WARP test now rejects Wine's fallback explicitly: its log records the
selected adapter without `DXGI_ADAPTER_FLAG_SOFTWARE`, then fails at the
`WARP software identity` stage instead of masquerading as a WARP pass. A
reversible draw-disabled mutant changed the rectangle to transparent and
failed the first positive pixel assertion, proving the test does not pass on
the clear background. Exact commands, distinct artifact/source hashes, exits,
and raw logs are under `/tmp/opencode/andromeda-dx12/`, including
`hardware-manifest.txt`.

Parent verification reran the restored final executable with the exact hardware
test filter and passed all three color readbacks and background preservation.
Commands, source/executable hashes, raw output, and exit status are archived in
`/tmp/opencode/andromeda-dx12/parent-hardware-final/`.

## Explicitly separate future gates

This first gate does not establish any of the following:

1. a controlled DX12 host,
2. shared DXGI queue-lineage dispatch,
3. resize or device-loss recovery, or
4. full overlay/runtime integration.

Those are separate gates and must preserve the resource lifetime and state
contract above. The state model follows Microsoft's D3D11On12 guidance:

- <https://learn.microsoft.com/en-us/windows/win32/direct3d12/d2d-using-d3d11on12>
- <https://learn.microsoft.com/en-us/windows/win32/direct3d12/direct3d-11-on-12>
