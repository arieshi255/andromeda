# Phase 5 acceptance

Protocol and compatibility policy: [startup handshake](../design/startup-handshake.md).
Phase 5 is complete for Windows GNU/Wine protocol and startup sequencing.

## Accepted evidence

`/tmp/opencode/phase5-handshake/accepted.json` records commands, CWD/environment,
exit codes, source hashes, binary hashes and raw-log hashes. The original command
wrapper records are also retained under `/tmp/opencode/phase4/phase5-*.{json,log}`.

- `phase5-build-fixed`: common, entry and payload Windows test binaries compile.
- `phase5-handshake`: 12 startup tests execute (seven new handshake tests and five
  existing string tests); 19 entry tests execute. Two ignored DLL tests are run
  separately by the preload gate below. The actual payload DLL exports both entry
  conventions; 11 fresh-process C probes reject invalid inputs at its boundary.
- `phase5-entry-matrix-accepted`: default and optional-FFXIV entry DLLs execute
  fresh-process idle, invalid argument, success/residency, missing payload,
  missing export, payload rejection, legacy-only payload and malformed-ack cases.
  A zero-status malformed acknowledgement fails resident; duplicate initialization
  cannot retry. The skip-initialize negative control fails with its expected marker.
- `phase5-preload-accepted`: four fresh-process tests prove successful early-plan
  installation is visible from fixture payload DllMain before export invocation,
  and prerequisite failure never reaches the real DLL loader, for both feature sets.
- `phase5-workspace`, `phase5-format`, `phase5-architecture`, `phase5-isolation`:
  Windows-target workspace check, formatting and generic-source/dependency guards pass.

The entry fixtures and raw entry logs are retained under
`target/entry-initialization/fixtures/run.ywRRsp/`; preload artifacts are under
`target/phase5-preload/run.u8femH/`. Real payload logs and its exact binary are
under `/tmp/opencode/phase5-handshake/`.

The first build used the library name instead of package name and was corrected.
Initial entry/preload runs filled the `/tmp` tmpfs, truncating their evidence;
they are not accepted. Their raw logs remain, and the failed preload directory
was preserved as `target/phase5-preload-tmp-full/`. Accepted reruns use fresh
on-disk Wine prefixes and have complete records.

## Coverage boundaries

Shared receiver tests cover old/truncated sizes, larger same-version prefixes,
output canaries, null/empty spans, both invalid UTF-8 fields, excessive lengths,
unsupported major/minor, owned string lifetime, exact gate results and malformed
acknowledgements. Successful initialization uses a controlled callback in receiver
tests and a C payload in entry fixtures. Actual payload export probes deliberately
stop at validation; they do not install DX11 hooks or prove a rendered frame.

The old by-value export keeps its calling convention and initialization body;
an old-style invalid-span call is exercised against the actual new DLL. New entry
DLLs reject legacy-only payloads rather than weakening acknowledgement requirements.
No live-game execution, native profile admission, deployment or MSVC claim is made.
