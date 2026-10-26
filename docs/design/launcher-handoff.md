# Game-neutral launcher handoff — Step 4A

Status: baseline committed as `99b8f38`; the official-verb UMU follow-up passed
parent verification and is uncommitted, awaiting user review. Wine, Proton and
UMU have controlled fixture evidence for the recorded versions/configurations,
not universal game, runtime-version or coexistence certification.

## Approved scope

Step 3 is committed as `cc6b4a5`. The user selected **Generic first**: implement
launcher-neutral runtime/handoff support; keep XLCore source patches and actual
Dalamud coexistence pending. Injection mechanics must not assume a game name,
executable basename, game files, build profile or game-specific metadata.
Optional game policy remains separate. All Rust stays in `andromeda-entry`.

This step does not modify installed launchers, user prefixes, game files or
proxy DLLs, start a live game, install/download runtimes, or copy external code.
Supported native scope remains Windows x64 PE64, not every architecture or
mitigation configuration. Generic fixtures do not establish universal game,
ReShade or Dalamud compatibility.

## Runtime/controller boundary

```text
selected Wine / Proton / UMU runtime
  -> andromeda-loader.exe
    -> CreateProcessW(target, CREATE_SUSPENDED)
      -> existing explicit initialization handshake
      -> original executable entrypoint
```

The runtime launches our controller, not the final target. Our controller still
owns that child; no late attach, second entrypoint rewriter or new injection
strategy is required. Known foreign early-entry ownership must be rejected by
the handoff, never silently disabled. No automatic detection of other injectors
or stock XLCore handoff is claimed. Do not impersonate Dalamud's PID/handle JSON
protocol or blindly chain its different initialization ABI.

## Native changes

- Add explicit `--unix-paths` for bootstrap, target and optional cwd only.
  Conversion occurs inside the running Wine process and its namespace, before
  validation/child creation. Never rewrite target arguments.
- Use Wine's kernel32 `wine_get_dos_file_name`, C calling convention, and
  CP_UNIXCP **65010**, then copy into owned Windows strings and release its
  allocation with `HeapFree(GetProcessHeap(), 0, ptr)`. Missing API, failed or
  invalid conversion fails closed. Native Windows rejects the option when the
  Wine API is absent; no fabricated Z drive. Unmounted files remain unavailable.
- Quote Windows UTF-16 units directly without `to_string_lossy`, preserve
  unpaired surrogates, and supply an explicit `lpApplicationName`.
- Read only validated disk PE headers from one open file and preserve its
  metadata length. Remove the incidental 64 MiB whole-file restriction without
  weakening header/image/entry bounds. Keep all existing bootstrap/lifetime
  guarantees and the Step 1 C ABI unchanged.

Primary reference: Wine `programs/winepath/winepath.c` and `include/winnls.h`.
This is API research, not permission to copy implementation text.

## Explicit runtime adapters

Add a standard-library Python launcher under `andromeda-entry/scripts/` with
explicit backend/runtime selection. Preserve the committed direct-Wine wrapper
and its interface. New container-capable launches pass POSIX path operands to
the Windows controller with `--unix-paths`; do not predict another container's
paths with external winepath sessions.

- Wine: explicit Wine executable and existing prefix.
- Proton: explicit Proton script, existing compatibility-data directory/pfx,
  Steam client installation path and safe launch verb (`run` or
  `waitforexitandrun`). Preserve its `<compat-data>/pfx` convention; do not pass
  the script as `--wine` or bypass it via internal Wine binaries.
- UMU: explicit umu-run, existing prefix, installed absolute Proton directory,
  provisioned runtime/data location and opaque caller-supplied game ID/store.
  Never synthesize a game's identity. Require readiness markers and a matching
  supported runtime requirement before invocation; fail closed if unavailable.
  Use `runinprefix` only, on a compatible prefix already initialized by the
  selected Proton tool. Require nonempty regular `version`, `tracked_files` and
  `config_info` markers; inspect metadata only, without arbitrary size limits or
  claiming their contents independently prove cross-version compatibility.

Do not execute destructive verbs or select default downloadable Proton aliases.
Keep caller arguments opaque and diagnostics redacted. Preserve inherited
graphics/runtime variables except explicitly selected backend configuration.
Use argv plus exec, not a shell, credential parser or parallel supervisor.

Installed UMU source confirms that `UMU_RUNTIME_UPDATE=0` prevents updates only
after an HTTP metadata check; it is **not** a no-network flag. Require an existing
complete install marker, runtime entrypoint/platform and existing shim, explicit
Proton with toolmanifest and updates disabled so missing components are refused
before invocation. Do not promise zero network: UMU may make metadata requests.
If safe non-provisioning startup cannot be established for the selected runtime,
refuse it. Controlled tests use owned prefixes only; no installed runtime files
are patched. Runtime lock/coordination activity is not an installation update.

## Evidence lanes and limits

1. Native writer: entry loader CLI/process/PE/path conversion and native tests;
   actual Wine conversion, absent API failure, UTF-16 quoting, sparse large-file
   header regression, existing lifecycle/ordering tests.
2. Adapter writer: Python entrypoint/modules and mock runtime tests; exact
   argv/env/exec/exit, prefix conventions, readiness refusal, redaction, declared
   foreign-controller refusal and no game-specific inference.
3. Parent: reconcile artifacts and run generic real-runtime fixtures against
   already installed explicit tools, recording exact versions and positive
   ordering/exit evidence. Retain honest command-only/unverified labels for
   runtime branches that cannot execute on this host.

First run deterministic tests, then one direct-Wine fixture through in-runtime
conversion. Only provisioned explicit Proton/UMU installations may be tested;
after two focused failures for a capability, stop and report it. No substitution
with internal Wine, bypassed container or live-game workaround.

GNU/MSVC checks, unchanged direct-Wine regression checks, formatting,
architecture/isolation and diff checks remain gates. Actual XLCore monitoring,
shared control with Dalamud, and real ReShade coexistence need later explicit
integration and suitable artifacts. Pause for review after Step 4A; no commit
or launcher-specific implementation without user approval.

## Implemented surface and evidence

- `andromeda-entry/src/loader/`: `--unix-paths` role conversion inside Wine,
  native UTF-16 command construction, and bounded disk PE header reads. No game
  name or game metadata is used by these mechanics.
- `andromeda-entry/scripts/andromeda-launch.py`: explicit runtime adapters,
  prefix conventions, provisioned-runtime checks and declared foreign-owner
  refusal. Target arguments remain opaque; the old direct-Wine wrapper remains
  compatible.
- `scripts/check-launcher-handoff.sh`: generic controlled executable, explicit
  backend/tool selection, owned prefixes and public client-library fixtures.
  No installed launcher/game/prefix or account configuration is modified.

Parent logs are in `target/launcher-handoff/parent/`: 12 adapter tests, 14 legacy
wrapper tests, 32 native tests per feature mode (2 external tests ignored), real
Wine and Proton positives, legacy-wrapper real positive/mutation controls,
GNU/MSVC checks, formatting, architecture and isolation guards passed.
The controlled executable verifies payload count 1 before entry, Ready/error 0,
restored entry bytes/protection and propagated exit 23.

Proton execution used the installed Proton 10.0 runtime and an owned client
directory containing only the six public legacycompat assets. Initial failure
with an empty client-assets directory is retained; supplying those required
assets resolved it. No Steam account/userdata/config was copied. Runtime hashes
remained unchanged. This verifies the controlled loader fixture, not rendering
under Proton or compatibility with all Proton versions/games.

Native-Wine real-rendering revalidation did not reach the target: fresh-prefix
wineboot hit its bounded timeout. Evidence:
`target/launcher-handoff/parent/rendering-regression.log` and
`target/launcher-handoff/parent-rendering/run.wabs93/wineboot.log`. No rendering
regression pass is claimed for this attempt; prior Step 2 rendering evidence
remains historical, and the new native handoff has controlled executable proof.
Actual XLCore, Dalamud and real ReShade coexistence remain explicitly outside
this generic-first step; no source-adapter patch or installed launcher setting
was changed.

## Initial UMU blocker (historical)

The installed UMU 1.4.3 with UMU-Proton 9.0-4e/steamrt3 completed the bootstrap
and target proof (`target/launcher-handoff/integration/run.m7hOx8/umu.proof`),
but its frontend returned **0 instead of 23**, before the child had completed.
The first attempt timed out; the second exhausted the approved provider budget.
No further UMU execution was performed or authorized by this result.

Static review of that installed Proton script shows `run` and
`waitforexitandrun` launch a Unix executable through `start.exe /unix` without
`/wait`. Waiting for wineserver before launch does not make this a blocking
child-exit contract. The Python adapter correctly preserves the runtime's
status, but cannot manufacture the lost target result. Do not weaken the
positive exit assertion or add a competing supervisor to hide the mismatch.

A separately approved follow-up may test the official `runinprefix` verb through
the same UMU/Proton backend. That branch avoids the asynchronous start wrapper,
but skips normal prefix/drive setup and remains unverified. It would require an
explicit safe-verb allowlist/contract change, a compatible existing owned prefix,
and one newly authorized controlled launch. It is not an internal-Wine bypass.
At that review point full UMU support remained blocked; no runtime patch,
download, fallback or actual-game test was authorized.

## Initial review pause (historical)

The available Wine/Proton checks, deterministic tests and GNU/MSVC/guard matrix
passed. UMU remained blocked and the fresh-prefix rendering recheck timed out
during preparation. No further provider attempt, source-adapter expansion or
commit is authorized by those results. Review this record before choosing the
bounded official-verb UMU follow-up or a reduced Wine/Proton-only acceptance.

## Approved UMU follow-up

The user approved committing the baseline and continuing with the proposed
official-verb repair. No launcher-specific patch, game launch, runtime download,
new Rust project, or direct/internal-Wine substitution is authorized.

- Allow `runinprefix` for UMU only, requiring an already initialized Proton
  prefix. Keep Proton's existing `run`/`waitforexitandrun` behavior unchanged.
- Reject UMU's known asynchronous `run`/`waitforexitandrun` handoff rather than
  silently treating provider exit zero as target completion. Select/document
  the blocking UMU route explicitly; keep all readiness and ownership gates.
- Require existing Proton prefix metadata in addition to Wine markers. This
  does not independently prove arbitrary cross-version prefix compatibility;
  the caller must supply the prefix initialized for the selected tool.
- First run deterministic command/environment/refusal tests. Then authorize
  **one** controlled UMU launch through the same installed UMU/Proton backend
  and the existing compatible owned fixture prefix.
- Require the complete bootstrap/entry proof and target exit **23**, with a
  controlled target delay/completion marker demonstrating that the frontend
  does not finish before the target. Do not relax the lifecycle assertion.

Stop again on a failed controlled attempt. No second attempt, supervisor-based
exit-code recovery, provider patch, container bypass or backend substitution.
After verification, pause for user review before committing the follow-up.

## Verified UMU follow-up

The single authorized controlled launch passed through UMU 1.4.3,
UMU-Proton 9.0-4e and the provisioned steamrt3 runtime using `runinprefix`.
The frontend returned the target's **23** after **7,828 ms**. A proof snapshot
captured immediately at frontend return contains exactly, in order:

```text
payload-entry count=1
payload-ready-event=1
child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1
child-completed exit=23
```

The child deliberately waited 1,000 ms before its completion marker and exit.
This establishes blocking completion and exit-code propagation for this tested
route, not just a successful bootstrap or an asynchronous provider exit zero.
Selected installed runtime hashes were unchanged. No backend substitution,
internal-Wine launch, supervisor, runtime patch or download was used.

Evidence: `target/launcher-handoff/umu-followup/parent/` and
`target/launcher-handoff/umu-followup/run.m2wuua/`. Fifteen adapter tests and
fourteen legacy-wrapper tests passed, along with shell syntax, formatting,
architecture and diff checks. The post-run kill helper returned 1 without a
diagnostic; a separate scoped server wait returned 0. No new target was launched
by that wait. Runtime state-preservation/lifecycle evidence from the unchanged
native baseline remains valid; this follow-up changes Python policy and the
conditionally delayed C fixture, not Rust injection code or its ABI.

UMU now defaults exclusively to `runinprefix`; its known asynchronous `run` and
`waitforexitandrun` routes are rejected before execution. Proton retains its
previous verbs/default and the direct-Wine wrapper is unchanged. The generic
test harness refuses UMU without an explicitly reused, initialized owned prefix
rather than silently initializing one. Caller/runtime namespace and prefix
compatibility remain explicit requirements.

This follow-up is ready for review, not committed. Actual XLCore, Dalamud and
ReShade integration remain pending under the user's Generic first decision.
