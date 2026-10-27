# Generic ReShade coexistence — controlled review gate

The user approved the UMU follow-up, committed as `dc33428`, and continued.
The next remaining generic-first gate is ReShade coexistence in the existing
Sokol D3D11 runner. XLCore source patches, actual Dalamud coexistence and live
game injection remain pending; do not expand into them without approval.

## Scope

- Use existing Rust packages/targets only; add no Cargo project.
- Keep injection and graphics ownership game-neutral. No game basename,
  game-native device pointers, FFXIV layouts or game build metadata are used.
- Copy a caller-supplied ReShade binary into an owned fixture directory as
  `dxgi.dll`; never replace or edit the original proxy, game files, launcher
  settings, original ReShade INI, presets, shaders or addons.
- Run the generic runner through the approved loader with the real payload and
  C example plugin. Work inside an existing owned Wayland Wine fixture prefix;
  fresh-prefix preparation previously timed out. Do not change the user's
  default prefix, display/compositor settings, or start a new display server.
- No screenshots or global input are required. This is executable/log/dispatch
  evidence, not a visual-effects or pixel-correctness claim.

## Artifact and configuration

The inspected candidate is ReShade 6.6.1, observed version `6.6.1.2077`, AMD64,
5,221,888 bytes, SHA-256
`318ee0b7ae7028f5100cc08f7acb194a863c4a037dede4bee6656223518a2604`.
Branding/version observations are not signature verification. Supply its source
path explicitly to the fixture; no game-install path belongs in production
code. Copy the dereferenced file, not a symlink back into the installation.

Stage a new minimal INI and empty, fixture-local Shaders/Textures/Addons paths.
Confirm configuration keys/log signals against the matching ReShade source
version before execution. Do not copy user configurations or download assets.
Any release metadata check performed by ReShade must not be described as an
asset download or zero-network guarantee. Unexpected external addon loading is
a stop condition, not permission to disable user software globally.

## Positive evidence

The same controlled run must show:

1. ReShade loaded from the staged application-local proxy, with matching hash.
2. A ReShade D3D11 device/swapchain runtime initialized successfully—not just
   DLL branding or entry registration.
3. Andromeda's real export arming, swapchain interception and Present-driven
   C plugin frame callback.
4. The exact bounded D3D11 frame/cleanup/return summary and loader exit zero.
5. Source artifact hash unchanged and no original configuration writes.

Use normal application DLL resolution; the fixture's Wine override may select
the staged native DXGI proxy and builtin D3D11. This is an explicit test setting,
not a production wrapper override or backend substitution.

An isolated no-proxy control must fail the same positive ReShade evidence check
while retaining ordinary runner/plugin success. Do not accept a test that only
proves the DLL file exists or that startup failure was handled.

## Ownership and budget

The fixture specialist owns the new script/optional test helpers and preparation;
parent verifies source artifacts/configuration and authorizes the first actual
copied-DLL run. Reuse the established real-runner fixture at
`target/early-launch-loader/parent-integration-final/run.E49FoX/` after validating
its expected staged config/payload/plugin and prior success log. Build updated
artifacts in existing caches; no runtime installation or download.

No production hook changes until a concrete coexistence failure is reproduced.
If needed, delegate a bounded fix confined to existing DX11 ownership and its
call site; preserve publish-before-enable, retained failed-resident owners and
normal call chaining. Do not unwrap/bypass ReShade silently or copy upstream
implementation code.

One controlled capability attempt follows preparation/source review. If it
fails, diagnose the precise failure before one bounded correction; after two
focused failures stop and report. Never switch to a live game, replace an
installed proxy, remove user addons or weaken positive assertions. Pause for
review after this gate, with changes uncommitted.

## First attempt: failed; approved differential identifies a backend blocker

`target/graphics-coexistence/run.qoNLLi/` records the first actual run. The
runner completed 120 frames and returned zero, but neither coexistence readiness
nor an Andromeda plugin frame callback passed. ReShade reported `Failed to create
empty texture resource!` before runtime initialization completed. Andromeda
registered distinct intermediate/final swapchain pointers for the same window
and rejected them as ambiguous. These are separate observed failures; causation
between them is not established. Do not weaken either readiness assertion.

Source review suggests nested creation handoffs expose an underlying chain
before its wrapper is returned. A future correction must preserve true
multi-chain ambiguity and normal wrapper call chaining, not select the first
pointer or unwrap ReShade.

The user explicitly approved one additional ReShade-only diagnostic. It ran the
same standalone runner directly through Wine, without the Andromeda bootstrap,
payload or hooks, in a separate owned directory. It completed 120 frames and
returned zero, but reproduced the identical ReShade empty-texture failure.
The `+d3d11` trace reports `d3d11_device_CreateTexture2D1 ... stub!` immediately
before runtime initialization failed. Matching ReShade v6.6.1 source chooses
`CreateTexture2D1` after successful device3 QueryInterface for its 1x1 R16_FLOAT
shader resource. This establishes an independent backend obstacle; it does not
absolve the separate Andromeda swapchain-registration defect.

Evidence: `parent/reshade-only-diagnostic.log` and
`reshade-only/generic fixture path-雪/launcher.stdout.log` under the run directory
above. Source DLL and staged runner/proxy hashes stayed unchanged; generated
fixture INI/preset changes are preserved separately, not mislabeled immutable.
No production Rust changes were made. Stop here: do not patch ReShade/Wine,
switch graphics backends, install dependencies or spend the remaining corrected
coexistence attempt without a new decision. A compatible controlled D3D11 backend
is needed before that attempt can establish full coexistence.

## Approved DXVK installation

The user now explicitly authorized installing DXVK in the test prefix. This
supersedes the backend/install stop above, not the prohibition on game changes.
Use a coherent existing AMD64 DXVK pair, recording its provenance and hashes;
back up the owned prefix's system32 DXGI/D3D11 DLLs before replacing them.
Leave the staged application-local ReShade proxy and installed runtimes intact.
Use native D3D11/DXGI overrides only for the controlled fixture process tree.
First verify ReShade runtime initialization without Andromeda, then use the
remaining coexistence attempt if that backend check passes. Preserve previous
logs in separate evidence directories. Do not claim DXVK resolves the independent
swapchain registration issue unless the actual plugin-frame assertion passes.

DXVK was copied from the existing UMU-Proton-9.0-3.2 installation; its runtime
reports `v2.4-40-gd0ea5a4a87c9b4e`. Original system32 files and provenance are
preserved in `target/graphics-coexistence/dxvk-wUtOYi/`. The new evidence root is
`target/graphics-coexistence/run.ixSBOp/`. Its ReShade-only run completed 120
frames with exit zero and real DXVK D3D11 device initialization, followed by
ReShade runtime reconstruction and destruction. Thus the previous independent
texture-initialization blocker is resolved for this configuration. An initial
checker assumed a separate DXVK log file; offline rechecking the captured
stdout's actual version and device-init signals passed without rerunning it.

The remaining combined attempt also reached successful ReShade runtime
initialization/destruction under DXVK, but failed the unchanged positive
`C plugin frame 1 completed` assertion. Andromeda still registered two distinct
swapchain pointers for the same window and rejected selection as ambiguous.
Evidence: `target/graphics-coexistence/parent/dxvk-combined.log` and the new
run directory's `proxy/generic fixture path-雪/launcher.stdout.log`.
The two-attempt coexistence budget is now exhausted. DXVK installation and the
independent backend fix are verified; full coexistence is not. Pause for review
before a creation-handoff repair and renewed runtime validation. Do not weaken
the multi-chain safeguard, unwrap ReShade, or claim plugin rendering succeeded.

## Approved creation-handoff repair

The user approved implementing final-result capture after reviewing Dalamud's
approaches at commit `805421f1ee2350e4e030b4f9c3a88f287e1a9b88`. Its private-layout
unwrapper and FFXIV singleton targeting are references, not adopted mechanisms.

Track nested creation output ownership across the existing combined D3D11 and
factory hooks. Only demonstrated same-output-slot writer lineage or identical
retained pointers may coalesce observations; preserve unrelated nested results
and true independent-chain ambiguity. Capture surviving final pointers unchanged,
outside TLS borrows; preserve normal proxy forwarding and hook ownership rules.
No foreign-object peeling, first/latest-pointer heuristic, game-specific anchor,
new Rust package or addon-integration feature is authorized by this repair.

The implementation specialist owns production-path deterministic regressions,
including a positive frame callback and an eager-registration negative control.
Parent owns artifact review and final validation. Reuse the accepted DXVK and
ReShade-only evidence while inputs remain unchanged. Renew the controlled budget
for one corrected combined run and one no-proxy control after deterministic
checks pass; allow one bounded correction only after a precise failure diagnosis.
Preserve old evidence. Stop if actual lineage is unsupported rather than hiding
ambiguity. Changes remain uncommitted for user review after verification.

Verification adjustment before execution: the implemented focused Windows/Wine
suite exercises selection, independent-result retention, writer-ordering vetoes,
failure cleanup and fake-COM AddRef reentry (11 passing tests). It does not include
a full fake Present/plugin harness or an executed eager-registration mutation.
Use the archived failing DXVK combined baseline and the corrected real C-plugin
fixture as the positive behavior/regression evidence instead; do not describe
that comparison as mutation testing or exhaustive COM coverage. A no-proxy
control must retain ordinary plugin success and fail ReShade readiness checks.

## Verified creation-handoff outcome — uncommitted review pause

The corrected combined run passed on its first authorized attempt in
`target/graphics-coexistence/run.sMGYtU/`. The actual payload captured one final
swapchain, dispatched `C plugin frame 1 completed`, and completed the exact
120-frame D3D11 runner summary with loader exit zero. ReShade 6.6.1.2077 logged
successful runtime reconstruction and destruction under the recorded DXVK build.
The old DXVK combined baseline failed this same plugin-callback requirement.

The separately launched no-proxy control also dispatched the real C-plugin
callback, completed 120 frames and returned zero. The shared ReShade readiness
check rejected it for missing ReShade startup evidence, as required. Parent
logs are `target/graphics-coexistence/parent/handoff-{combined-1,control}.log`.
Selected source/staged binary and prefix-config integrity checks passed.

All 11 focused Windows/GNU tests executed under Wine; formatting, architecture,
core-isolation and diff checks passed. No private ReShade object peeling or
FFXIV-native targeting was added. This establishes controlled generic-runner
coexistence only, not visual-effects correctness, native Windows execution,
arbitrary wrapper support, or live ReShade/Dalamud/game coexistence. Pause for
review before committing or starting launcher-specific work.
