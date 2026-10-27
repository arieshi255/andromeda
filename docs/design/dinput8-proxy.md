# DInput8 proxy — implementation and verification gate

The user approved implementing a dinput8.dll alternative and designing the
generic startup-participant contract. The already verified ReShade handoff repair
is uncommitted and must remain intact. No game/launcher installation changes or
live-game execution are authorized by this work.

## Scope and activation

Use the existing andromeda-entry crate with an optional, off-by-default
`proxy-dinput8` feature. Stage its cdylib as `dinput8.dll`; add no Rust project.
Reject combining this profile with the timing-sensitive `ffxiv` bootstrap plan.
The normal bootstrap/controller ABI and DllMain bookkeeping remain unchanged.

First DirectInput8Create claims one asynchronous scheduling attempt. Pin the
entry module before publishing its worker address; create one worker, close its
handle without waiting, and invoke AndromedaInitialize(NULL) from that worker.
Never initialize inline, wait for startup in an export, retry accepted failures,
or change DirectInput results because Andromeda failed. Publish scheduling state
before CreateThread because its body may execute before CreateThread returns.
Report scheduling failure separately from initialization: Idle is not Ready.

This is delayed, best-effort discovery, not initialization before executable
entry or guaranteed capture of already-created devices. Loading the proxy alone
does not activate it. Arbitrary first DirectInput use inside another DllMain is
not a supported forwarding scenario; no unreliable loader-lock detection is used.
The controlled host calls DirectInput from ordinary application code and waits
for initialization before creating its D3D11 rendering target.

## Forwarding

Forward the six named exports with ordinals 1 through 6 respectively:
DirectInput8Create, DllCanUnloadNow, DllGetClassObject, DllRegisterServer,
DllUnregisterServer, GetdfDIJoystick. Resolve only the absolute system-directory
DLL, reject self-resolution, retain its reference, and cache each symbol safely.
Do not reuse the existing erroneous cross-symbol global address cache.
No panics may cross proxy FFI boundaries. Preserve arguments and return values;
after pinning, DllCanUnloadNow must report S_FALSE as a documented exception.
Missing functions return explicit ABI-appropriate failure, not success.

Wine's inspected dinput8 lacks GetdfDIJoystick, as does its dinput DLL. Do not
invent a fallback or fabricate a data-format structure. Forward genuine exports
where present; missing GetdfDIJoystick yields null plus a diagnostic error code
and is an explicit platform limitation. Native ordinal equivalence requires PE
export inspection; do not claim native Windows execution from Wine tests.

## Ownership and evidence

The implementation specialist owns entry forwarding/startup, export/link
configuration and deterministic/native ABI regressions. A separate design writer
owns docs/design/startup-participant.md only. Parent owns reconciliation and
controlled runtime validation. No writer changes andromeda-lib graphics code.

Require GNU checks, format/architecture guards, negative incompatible-feature
checks and named/ordinal export-table inspection. Run focused Windows tests for
per-symbol caching, concurrent/reentrant one-shot scheduling, pin/spawn failures,
no wait/no retry behavior and unload retention. Compare ordinary DirectInput
forwarding to the selected real backend. Do not call registration exports merely
to test them: they can mutate the registry.

Use an owned prefix and new staging directory for one controlled proxy host:
module load alone stays Idle; a normal DirectInput call activates the actual
payload once; initialization completes and a subsequent real D3D11 runner yields
a C-plugin frame callback. Removing the activation behavior must fail the
positive check. Preserve source hashes and existing evidence. Allow one bounded
correction only after diagnosing a failed run; then stop and report.

Do not install native DirectInput dependencies or replace system/game DLLs to
hide failures. Missing Wine exports are limitations, not permission to weaken
the actual payload/frame assertions. Pause with changes uncommitted for review.

## Usage

```sh
cargo build -p andromeda-entry --no-default-features --features proxy-dinput8
cargo build -p andromeda-lib --no-default-features
```

Copy `target/x86_64-pc-windows-gnu/debug/andromeda_entry.dll` into a controlled
application directory as `dinput8.dll`. Do not overwrite an existing proxy.
Deploy the real `andromeda.dll` to the selected prefix/user's configured payload
directory, normally `%APPDATA%/Andromeda/loader/dev/andromeda.dll`.
The application must actually load this DLL and call DirectInput8Create. Under
Wine, select the native proxy with `dinput8=n,b` in WINEDLLOVERRIDES; merge that
selection with existing graphics/runtime overrides rather than discard them.
Do not invoke the early loader as a second startup owner merely to activate this
profile. No automatic launcher, prefix or game-install configuration is provided.

```sh
bash scripts/check-dinput8-proxy.sh --prepare-only \
  --prepared "$ABS_OWNED_RUN_ROOT" --wine "$ABS_WINE_BINARY"
# Use the printed absolute workdir for the explicitly authorized runtime run.
```

The complete runtime check uses `--run`; `--check-positive` is read-only evidence
validation, and `--run-negative` runs only the activation-disabled control after
validating the recorded positive. These are controlled fixture tools, not
production launcher integration commands.

## Verification and review pause

The actual proxy host in `target/dinput8-proxy/run.tKgQOp/` passed:
- Module import alone reported Idle. Ordinary DirectInput calls triggered
  asynchronous initialization and reached Ready without explicit Initialize.
- Valid, invalid-version and unsupported-IID results matched the real system
  DirectInput DLL. DllGetClassObject forwarding matched; DllCanUnloadNow reported
  S_FALSE after pinning, and the module remained callable after dropping an extra
  LoadLibrary reference. Registration exports were inspected, not invoked.
- The real payload dispatched one logged C-plugin frame-1 callback and completed
  120 checked D3D11 Presents under the existing owned Wine/DXVK configuration.
- The same host with the activation-disabled DLL still forwarded DirectInput
  successfully, stayed Idle and loaded no payload. The shared positive readiness,
  callback and rendering predicates reject this control.

The first runtime fixture lacked a live DirectInput import and therefore never
loaded the proxy; it is preserved as a fixture failure. The corrected positive
run succeeded, but its initial checker searched the wrong log for activation.
Offline checker correction validated the captured evidence without repeating the
positive run. The negative control ran separately; prior evidence is preserved.

Parent evidence is under `target/dinput8-proxy/parent/`. All 22 entry unit tests
passed under Wine; two existing preload integration tests remained explicitly
ignored because they require their dedicated harness. GNU builds, MSVC type
checking, formatting, architecture, isolation and diff checks passed. A full MSVC
link/export inspection was attempted but blocked by missing `link.exe`; only the
GNU binary's ordinal table is verified. The optional profile
rejects combination with the early FFXIV feature in the composition boundary.
This is controlled Wine evidence, not native Windows or live-game execution.

The generic startup-participant contract is a separate draft at
`docs/design/startup-participant.md`; no external owner protocol or XLCore patch
was implemented. All changes remain uncommitted for review.

## Reported live-game regression — diagnosis pending

The user reports FFXIV's Fatal DirectX error after deploying this entry as
`dinput8.dll` with native Wine selection. No cause is established. The controlled
host preloads the genuine DirectInput backend and waits for Ready before D3D11,
so its pass does not establish ordinary game startup or a cold proxy-first load.
First identify the deployed binary and exact effective overrides: preparation
builds the non-activating baseline last into Cargo's usual output filename.
Do not launch the game or alter installation/settings during diagnosis. Compare
existing sanitized logs before changing activation or compatibility policy.

The user subsequently confirmed an explicit `proxy-dinput8` build and effective
`dinput8=n,b` plus `dxgi=n,b` for ReShade. Do not continue treating native-only
selection or an accidental post-fixture baseline copy as the leading diagnosis.
The actual failing startup phase remains unknown pending existing game-prefix
logs; no live-game rerun or compatibility-policy change is authorized yet.

The user supplied prefix `~/Games/final-fantasy-xiv-online`. Its existing entry
log reports payload load failure `0x8007007E` at
`C:\users\steamuser\AppData\Roaming\Andromeda\loader\dev\andromeda.dll`.
Read-only metadata inspection confirms that directory and DLL are absent;
`steamuser` links to the prefix's `mimi` user directory. No payload/DX11 startup
log exists for this attempt, so payload hook races are not its established cause.
This is a confirmed deployment failure, not yet an explanation of the game's
Fatal DirectX dialog: forwarding must remain independent of worker failure.
The cold proxy-first forwarding path remains unverified because the accepted
positive fixture explicitly preloads the genuine backend. Do not suggest that
installing the payload alone proves the fatal error fixed, or run the game to
test that assumption without approval.

## Approved cold-start regression follow-up

The user authorized adding the cold proxy-first regression, including controlled
diagnosis of the missing-payload case. First assert the real system DirectInput
backend is not preloaded, call the proxy before any genuine-backend control, and
require successful DirectInput forwarding. Test both actual Ready/frame success
and forwarding despite terminal payload-load failure; retain the activation-off
control and reject deliberate genuine-backend preload as a cold-test mutation.
Use new owned fixture staging, preserve previous evidence, and do not modify the
live prefix merely to manufacture a missing-payload control.

Parent owns controlled runtime validation: one bounded run per distinct case,
with one correction only after a precise diagnosis. The user additionally permits
launching the game through Lutris ID `final-fantasy-xiv-online` if isolated tests
leave a game-specific issue unresolved; auto-login means this is a live launch.
Do not invoke it automatically, read/log authentication arguments, install a new
live payload/proxy, change launcher settings, or interact with gameplay under
that conditional launch permission. Record evidence and the necessity decision
before any live launch. Pause for review with changes uncommitted.

The new regression matrix passed in `target/dinput8-proxy/run.NjfiQ0/`: genuine
System32 DirectInput was absent before the first proxy call; cold forwarding
succeeded; actual payload readiness and a C-plugin frame callback followed.
With the owned fixture payload temporarily absent, startup correctly became
FailedResident/PayloadLoad while DirectInput and 120 checked native D3D11
Presents still succeeded. The payload was restored with matching hashes. The
activation-disabled control stayed Idle, and deliberately preloading the genuine
backend failed the cold precondition with exit 41 before activation. An extra
checker-only preload log requirement was removed after the actual presence/exit
evidence proved the intended failure; no case was rerun to alter its outcome.

The real-game Fatal DirectX error remains unexplained by these controlled
outcomes. Parent therefore invoked the user's explicitly authorized Lutris URI
`lutris:rungame/final-fantasy-xiv-online` once, without debug logging or captured
launcher arguments. No live DLL/payload deployment or settings change was made.
Await the observed game result and existing diagnostic logs before any further
launch or production change.

The user reported no dialog from that Lutris launch and requested
`/usr/bin/xivlauncher-rb` for future launches (also auto-login). The fresh Lutris
entry log still stopped at payload-load error 0x8007007E. Subsequent read-only
inspection found the payload had now been deployed by the user after that launch
(ctime 2026-10-27 06:02:55 local), with SHA-256
`27780c425ec269bb31e8cd39ac79657336f5828c8e0ad58d00e9046e410ff898`, matching the
local GNU debug build. This supersedes the earlier absent-file observation;
the prior failure log cannot establish whether the newly deployed file loads.
No `Test panic` literal exists in current Rust sources.

Parent invoked the newly specified launcher once for the changed deployment,
without modifying it or capturing launcher output/authentication arguments.
Await fresh diagnostics/user observation; do not repeat launches or diagnose
the old missing-file log as a dependency failure of the newly present binary.

The user observed normal game UI. Read-only inspection of that running process
showed a different prefix:
`~/.local/share/dev.goats.xivlauncher/protonprefix/pfx/`, not the Lutris prefix.
Its mapped entry DLL was the default Cargo output, whose hash exactly matched
the fixture's activation-disabled baseline. It therefore did not establish
live proxy activation. The only entry log in this actual prefix was the old
September 2025 `Test panic` report, not a new-build failure.

The fixture build script now uses the existing isolated integration Cargo cache
and verifies the normal Cargo DLL remains unchanged before/after preparation.
This prevents its baseline build from silently changing a user deployment that
references the normal build output. The new staged positive artifact in
`target/dinput8-proxy/run.iP1WoH/` passed the cold-positive runtime check; the
activation-off artifact is separately labeled. Do not deploy the latter.
No live proxy or payload has been replaced by the assistant. A backed-up,
explicit deployment to the actual launcher's prefix needs separate approval
before any further live validation. No additional live launch is queued.

The user approved backed-up deployment of the verified proxy/payload, followed
by one validation launch. Backups and before/after identities are under
`target/dinput8-proxy/live-deployment.6cf3Wz/`. The old proxy symlink was replaced
by the verified regular file without changing its Cargo-output target; ReShade
and launcher settings were unchanged. The matching payload was staged into the
actual XIVLauncher prefix, not the separate Lutris prefix.

The user observed normal game UI but F12 did not display Andromeda. Fresh actual
prefix logs now prove payload initialization and five export hooks armed, with
no error or panic. They record no factory/swapchain interception or frame capture.
F12 is the default shortcut. The code installs Present hooks only after observing
creation; it has no recovery for an already-existing swapchain. Late proxy
initialization is the leading explanation, not directly traced timing proof.
This live result is initialized, not frame-ready; do not claim working overlay or
live rendering coexistence. The validation launch ended; no further launch is
queued. A late-capture feature and a pre-created-swapchain regression need new
approval before changing graphics discovery or the live deployment again.
