# Generic late DX11 capture — approved implementation gate

The user approved generic late capture after the live dinput8 proxy initialized
but observed no swapchain creation or frames. F12 is the correct default; hook
arming is not frame readiness. Reference existing contracts in
`graphics-coexistence.md`, `dinput8-proxy.md` and `startup-participant.md`.
All existing changes remain uncommitted. Do not change the live deployment until
the new controlled fixture passes and the user approves another deployment.

## Required behavior and scope

Augment the existing DX11 path, without a new Cargo project, game identity,
FFXIV pointers, private ReShade peeling or alternate graphics backend. A hidden
disposable D3D11 probe discovers public Present/Present1 implementation addresses
through the normal application DLL chain. Candidate hooks observe actual chains;
probe addresses or successful startup alone are not frame evidence.

Use thread-affine nested suppression over probe creation, inspection and teardown.
Probe objects must never be registered or selected, nor install factory hooks.
Other threads remain observable. Do not present the probe, change foreground,
send input, capture the desktop or create a new display server. Release COM
objects before destroying the hidden HWND on its owning thread.

Retain implementation modules/trampolines. Prepare disabled hooks, publish typed
immutable continuations, then enable. Present1 has its own exact signature and
parameter forwarding. Never call a detoured slot to find an unknown-vtable
continuation; use the implementation-address map. Reject signature collisions.
Probe preflight failure may leave early capture usable; partial native hook
installation failure is retained failed-resident, not rollback/retry success.

Enter the Present reentrancy guard before lazy adoption. Resolve forwarding
first; only an outer, unsuppressed call may validate and register a real DX11
chain through public interfaces. Prepare COM metadata outside hook/registry
locks. Retain existing Release/ResizeBuffers generations and strict independent
chain ambiguity. Preserve the actual incoming identity and wrapper call chain.
Forward the adoption call unchanged; render on subsequent outer Presents.
Publish late-adoption eligibility only after payload hook setup/plugin staging
succeeds. Before that, callbacks forward without waiting.

## Lanes and validation ownership

Production specialist owns andromeda-lib DX11 discovery, continuations,
creation/factory/swapchain hooks, the readiness publication call site and focused
tests. Fixture specialist owns the existing C proxy host and proxy fixture script
only. They must not share write scopes or build concurrently into the same Cargo
cache. Parent owns reconciliation, source/artifact review and real runtime runs.

Require executable focused Windows tests for suppression/unwind cleanup,
unknown-vtable forwarding, Present1 nesting, resize/release generations,
independent-chain ambiguity and retained partial failure. Keep all source files
below the repository cap and the game-free graph unchanged.

The controlled host must create and present its real swapchain before activating
the proxy, then continue with 120 checked Presents after initialization. Require
an actual C-plugin frame callback and distinct probe/real identities. Run with
DXVK alone and copied ReShade/DXVK, preserving the accepted early-order positive.
A candidate-disabled controlled mutant must fail that same late-frame readiness
check despite successful bootstrap startup. No startup-only negative assertion
may substitute for successful frame dispatch.

Use new owned staging, the existing owned prefix and existing runtime/artifact
sources; no downloads, game modifications or runtime installation. Parent grants
one run per distinct case after deterministic checks, and one correction only
after a precise failure diagnosis. Preserve evidence and isolate Cargo builds
from the default build output referenced by user deployments.

Stop on unsupported candidate addresses, probe contamination, broken wrapper
forwarding, unsafe teardown or a second focused runtime failure. Report limits
rather than introduce private-pointer/game-specific fallbacks. Pause uncommitted
for review; no live launch or deployment is authorized by this implementation
gate alone.

## Review progress

The late-order fixture and immutable pre-late payload archive are prepared under
`target/dinput8-proxy/late-evidence.soGZEo/`. Production review held runtime
acceptance for Present1 forwarding/lock lifetime, partial-adoption retry and
candidate owner-retention ordering corrections. These are review findings, not
claims that a corrected live deployment has been tested.
`/tmp` is full; builds and controlled tests now use project-owned temporary
storage. No source, backup, runtime installation or prior evidence was deleted.

The first archived-baseline run reached Ready and matched DirectInput controls,
but stopped before completing frames because active error logging overwrote
GetdfDIJoystick's intended last-error 127 with 6. This is a real proxy forwarding
defect exposed by the new ordering, not a late-capture failure. Correct error
preservation after diagnostics, add its focused regression, and stage a new
proxy for all late cases before the single corrected baseline attempt. Keep the
pre-late payload unchanged as the negative control and preserve the failed log.
The live proxy/payload remain unchanged by these corrections.

The last-error regression executed successfully under Wine. With the corrected
proxy, the single corrected archived-baseline run in
`target/dinput8-proxy/late-evidence.qGEGGb/` completed the pre-activation real
Present, reached Ready, preserved DirectInput results and completed 120 checked
Presents. The same late-positive checker rejected it specifically for zero
C-plugin frame callbacks. This is the established pre-fix behavioral regression,
not a startup-failure substitute. Parent evidence is under
`target/dinput8-proxy/parent/late-capture/`.

## Controlled late-capture results

The payload candidate SHA-256 is
`86620e642f14fd533d662d5727d9507e9e0bc0776527555c870b9a909355f910`.
The corrected proxy used by the fixture is staged separately; neither candidate
has replaced the live deployment. Both plain DXVK and copied ReShade/DXVK late
cases completed a real Present before activation, then produced an actual
C-plugin frame callback and 120 checked post-ready Presents. Logged adopted
identities exactly matched the real pre-activation chains and differed from the
excluded probe identities. The archived old-payload control reached Ready and
completed graphics but failed that same callback requirement.

ReShade startup/runtime evidence is in the case's own ReShade.log, not stdout;
its checker was corrected offline without rerunning the successful runtime.
The validator rejects an escaped addon path in a separately labeled synthetic
negative case. This does not substitute for the actual runtime/callback proof.

All 37 DX11 tests executed successfully under Wine, as did all 23 entry tests
(two existing integration-only entry tests remain ignored). Workspace GNU and
payload MSVC type checks, formatting, architecture and game-isolation checks
passed. Full native-enable fault injection is not implemented: failure-retention
evidence is the state-transition/concurrent-reservation regression plus source
review, not an injected MinHook failure run. No native Windows execution or
universal implementation-address matching claim is made.

The new payload also passed the retained early-order case in
`target/dinput8-proxy/late-evidence.kN2yrL/early-positive/`: cold DirectInput
activation, Ready before real graphics creation, actual C-plugin callback and
120 checked Presents. An offline checker substring accidentally counted both
the initial and post-present Ready records; anchoring the initial record fixed
that classifier without repeating the successful runtime.

Final offline checks for early, late DXVK, late ReShade and archived-baseline
cases all passed. ReShade evidence was read from its actual log and confirms
runtime reconstruction/destruction; the probe remained excluded and the actual
existing chain was adopted. Candidate files remain staged under
`target/dinput8-proxy/parent/late-capture/`, not deployed live. The current live
proxy/payload still have the previously approved hashes. Another backed-up live
deployment and F12 validation require user approval. No commit was made.

## Authorized live validation

The user approved the backed-up candidate deployment and one xivlauncher-rb
launch. Evidence/backups are in
`target/dinput8-proxy/live-late-deployment.6ntbeY/`. The live proxy now has hash
`2711e31095cd02740dd6a336cf30e33d69ddf04e0e49c83bccd76483c69343ee`; its payload
has the candidate hash above. ReShade and launcher settings stayed unchanged.

Fresh game logs show the probe excluded at identity `0x14945470` and the actual
swapchain late-adopted at `0x656e1d0` on a different HWND. The user confirmed
**F12 opens Andromeda at the normal game UI**. Diagnostic snapshots are preserved
under the deployment evidence's `logs-after/`. This establishes the observed
title-screen UI path for this setup, not FFXIV adapter/native-API execution,
gameplay stability, all profiles or universal wrapper compatibility. No further
launch is queued; code remains uncommitted for review.
