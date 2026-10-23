# Bootstrap and startup policy

Status: Phase 4 implementation complete and Oracle-accepted (2026-10-23). This
document records the accepted startup ownership and the
evidence limits; it does not claim native Windows or live-game validation.

## Ownership and order

The bootstrap DLL is generic. It observes the current process name, loads the
payload DLL, and passes the existing borrowed UTF-8 `StartupConfig` spans. It
does not identify a game, read a game version file, apply game patches, or
depend on the payload as a Rust library. The version span remains ABI-compatible
and is currently an empty diagnostic hint.

The payload composition root owns optional builtin registration. The FFXIV
adapter is disabled by default and is probed only after generic runtime
services are available:

```text
generic bootstrap loads payload
-> runtime initializes generic services
-> composition probes an adapter on the control worker
-> runtime initializes generic native-hook infrastructure
-> selected adapter installs verified hooks; failures quarantine only the adapter
-> generic graphics interception and plugin staging continue
```

The adapter reads `ffxivgame.ver` only after its executable identity gate. Its
reviewed source profile, fingerprint policy, native signatures, player table,
and chat hook are adapter-owned. The production verified-build allowlist is
empty, so no production FFXIV activation is implied.

## Removed legacy patches

The former bootstrap process/symbol interception was removed rather than
generalized. Both `OpenProcess` interception variants and the `SymFromAddr`
path were legacy pre-payload actions whose ownership and required timing were
not established. The audit found no evidence of a required pre-payload game
action, so unknown processes must not receive those patches. This is an
intentional activation-policy change, not a claim that equivalent hooks are
implemented elsewhere.

No replacement patch hook is documented as implemented here. A future
pre-payload requirement remains an unresolved stop-and-review item only if a new
case is demonstrated: it must identify the owner, timing, exact activation
condition, and a fresh-process evidence case before any shim or early adapter is
introduced. This is not a current Phase 4 blocker.

## Evidence and limits

The Phase 4 evidence is recorded in:

- `/tmp/opencode/andromeda-migration/phase4-check-all.log` and
  `phase4-check-core.log` for workspace/core checks;
- `phase4-core-wine.log` and `phase4-optin-wine.log` for default and opt-in
  runtime/common/entry behavior: current parent runs report 21 common-service,
  0 entry, and 56 runtime tests in each mode;
- `phase4-adapter-wine.log` for 17 adapter tests;
- `phase4-portable.log` for 18 portable tests: ABI 4, generic SDK 8, game API 1,
  and game SDK 5;
- `phase4-isolation.log` for the default game-free and opt-in adapter/API,
  no-SDK dependency trees; and
- `phase4-guard-tests.log` and `phase4-guard.log` for the 14 guard tests and
  source/size boundary; the guard scans 87 maintained code files in 10
  workspace members with zero production source/edge allowances.

The old compiled C/Rust plugin manager evidence is retained separately in
`phase4-old-plugin-manager.log`, with the old Rust plugin build in
`phase4-old-rust-build.log`. Those artifacts establish compatibility evidence
for the pre-extraction ABI/SDK sources; they are not native Windows or live
FFXIV evidence. Wine and fixture tests do not establish a deployed hook, exact
game-build behavior, or native Windows loader behavior.

The current source guard has zero production source and dependency allowances.
There is no remaining source handoff blocker. Full workspace formatting passes
after the SDK import-order fix; no old common-formatting gap remains.
Miri is unavailable, and no native Windows or live-game evidence is
claimed.

## Review gates

Phase 4 is **complete and Oracle-accepted**. Its startup-order decision, empty
default allowlist, optional off-by-default feature, unchanged startup spans and
plugin wire layout, and absence of game actions for unknown processes were
reviewed. Phase 5.1 is the next planned subsystem split. No live-game/native
claim is made until a separately selected exact executable and native Windows
evidence exist.
