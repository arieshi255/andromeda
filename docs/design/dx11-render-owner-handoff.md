# DX11 render-owner handoff

A game may move `Present` to another thread without replacing its swapchain.
The selected HWND, swapchain identity and generation must still match the
unique candidate before that thread can become the overlay owner.

`DX11Swapchain::from_present` acquires the target's exclusive `PresentLease`
before selection. The lease is neither Send nor Sync. It remains held through
owner selection, plugin notification, TLS host creation and overlay rendering;
overlapping callbacks fail acquisition and forward without overlay work. The
lease and frame-local COM references are released before native `Present`, as
required by the existing resize protocol. No wait on the former thread is
needed, and no host or plugin callback executes under the Interfaces lock.

An accepted thread change advances a render-owner epoch and publishes one
previous/replacement notification. The new thread constructs its own UI host.
An old thread's host remains dormant in its TLS until that thread returns or
exits. On return, the epoch mismatch drops the stale host on its own thread
before constructing a replacement. COM, renderer and egui state are never
transferred between threads. The UI context is recreated rather than migrated.

Plugin callbacks now follow the serialized replacement owner without entry/start
replay or owner-change quarantine. Session-scoped host authorization, exclusive
dispatch and service cursor preservation are specified in
`plugin-render-migration.md`. Plugins must not rely on permanent callback-thread
identity. DX12 target-selection policy is unchanged.

## Verification

`internal::interfaces::tests::dx11_handoff_waits_for_lease_and_rebuilds_returning_owner_on_its_thread`
exercises A-to-B-to-A ownership with real threads and the production lease,
selection and epoch invalidation. It checks overlap rejection, identity/window/
generation rejection, exactly-once notifications, stable-owner reuse, and
owner-thread destruction using a non-Send host stand-in. The existing resize
gate tests and plugin render-owner tests cover drainage and session migration.
These Windows-target tests can run under Wine; they do not establish rendering
in a live game. In-game confirmation should show `DX11 render owner handoff`
followed by accepted/completed frames on the replacement thread.
