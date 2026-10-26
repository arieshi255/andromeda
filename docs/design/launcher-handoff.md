# Game-neutral launcher handoff — Step 4A

Status: native changes and Wine/Proton handoffs are implemented and parent
verified; UMU is blocked on lifecycle/exit semantics. Changes are uncommitted.
Do not treat the UMU command adapter as production-ready or claim Step 4A is a
uniform three-backend success.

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

## UMU blocker and proposed bounded follow-up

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
Until reviewed and verified, full UMU support remains blocked; no runtime patch,
download, fallback or new actual-game test is permitted.

## Review pause

The available Wine/Proton checks, deterministic tests and GNU/MSVC/guard matrix
passed. UMU remains blocked and the fresh-prefix rendering recheck timed out
during preparation. No further provider attempt, source-adapter expansion or
commit is authorized by those results. Review this record before choosing the
bounded official-verb UMU follow-up or a reduced Wine/Proton-only acceptance.
