# FFXIV build profile promotion

For the current developer workflow, see [adding game and version support](../game-support.md).
This page records the original reviewed build and subsequent historical evidence.
Adding another version must preserve older catalog records and independently
declare native binding and sheet-schema compatibility; these are not one shared
global version switch. Multiple executable versions can share reviewed sheet
structs without sharing executable authorization or observed data revision.

Current status: the user confirmed live-game execution working after the
Phase 2 lifecycle work (2026-11-06). The historical observations below retain
their original scope. Phase 3 carries exact identity/version selection through
one immutable family tuple; see the architecture plan and `profiles/families.rs`.

## Reviewed identity

The promoted profile is selected only for this exact installed-image identity:

- executable: `ffxiv_dx11.exe`
- architecture: AMD64 / PE32+
- version: `2026.10.16.0000.0000`
- SHA-256: `46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a`
- file size: `51,976,960`; PE image size: `58,847,232`
- PE timestamp: `0x6ad10bfd`

These are read-only candidate identity facts. Selection does not modify game
files or attach to a process. Any digest, executable-name, architecture, or
version mutation fails closed; there is no zero digest, wildcard, or pinned
profile fallback.

## Source and compiled profile authority

The ABI/layout authority is the matching pinned `FFXIVClientStructs` source at
commit `cbc865fb8a24b434db4437daa565e024e4285f7b`, with IR SHA-256
`f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f`.
The profile references the generated `PINNED_BINDING_PROFILE` directly: all
2,831 entries are retained (1,808 direct, 906 virtual, and 117 static), and
the existing seven callback exclusions remain unchanged. The generated chat
binding supplies its route and signature; the adapter does not duplicate
signatures or ABI declarations.

The binding/source identity may reuse the pinned profile ID because the source
version is exact. The executable digest remains a separate build identity and
must match independently. Signature uniqueness is established at initial
resolution and may be reused within the authorized runtime as described in the
approved in-memory caching policy below. Per-use route executability,
relative-resolution, schema, receiver, generation, and module checks remain
mandatory. The catalog is on-demand metadata; it does not mass-install hooks.

## Evidence and limits

Promotion evidence establishes the installed identity and source/profile match,
plus validation of the complete compiled catalog. It does **not** claim that
all 2,831 native functions have been executed or that every live ABI has been
independently exercised. Offline route auditing is informational, not a
partial runtime whitelist. The [offline route audit](../references/ffxiv-build-audit.md)
reported 1,921 unique direct/static resolutions, four ambiguous resolutions,
906 receiver-required virtual routes, and zero not-found results across the
2,831-entry catalog. Ambiguous, unresolved, or otherwise invalid routes remain
fail-closed at runtime; these counts do not authorize unresolved routes or
prove execution. Runtime calls still require exact profile authorization and
the normal per-call checks.

The FFXIV adapter feature remains optional and off by default. This promotion
does not claim live injection, process attachment, or game execution.

## Reported native-profile selection failure

The user enabled the payload's ffxiv feature, but the clock example reported no
native profile. Live diagnostics show catalog-selection status -7 (not ready),
not an absent feature. Read-only identification confirms the loaded executable's
disk SHA-256, size and version match the reviewed identity above.

The compiled REVIEWED_IMAGE_SHA256 byte array was incorrectly transcribed as
`46a52ab1dbe80be98ad6c4531bf66693904200c5135facacd053ef28a5de140a`.
It therefore rejected the already-reviewed identity. Correct this literal to the
existing reviewed digest, without new build promotion, wildcard selection or
weaker checks. Add an independent full-hex identity/profile-selection regression
and retain mutated-digest rejection. Stage a corrected feature-enabled payload;
do not overwrite the running game or treat profile selection as proof of every
native call. Any additional authorization failure remains a separate blocker.

The literal is corrected. Executed GNU/Wine regressions independently parse the
full reviewed hex identity, successfully select the complete 2,831-binding
catalog, and reject both a one-bit mutation and the previous mistranscription.
The feature-enabled candidate is staged at
`target/ffxiv-profile-digest-fix/staged/andromeda.dll`, SHA-256
`7b06f87ef34644e40124f16a737bf53d5c4f5638407f73c2e98efc25f5583778`.
Evidence and the independently observed executable PE metadata are under
`target/ffxiv-profile-digest-fix/`. This fixes the catalog-selection defect; live
clock/native endpoint execution is not yet verified. No live payload was changed
by the assistant, and the corrected feature-enabled candidate remains staged.

After separate user approval, only the payload was backed up and replaced with
the corrected candidate; proxy, ReShade and settings stayed unchanged. Evidence
is under `target/ffxiv-profile-digest-fix/live-deployment.HzC8C3/`. One authorized
xivlauncher-rb launch still displayed the plugin's umbrella no-profile message,
but fresh diagnostics now say **selected adapter hook installation failed:
status -7**. Catalog selection therefore advanced successfully; this is a new
hook-preparation/installation blocker, not failure of the digest correction.
Do not weaken identity checks or claim live clock success. Diagnose the verified
chat-hook path before further code/deployment/launch changes.

Read-only source tracing identified another concrete bridge defect: generated
typed signatures use 0xFF exact-byte masks, while CommonServices' public scan ABI
requires boolean 0/1 masks. NativeServicesProvider passed those masks unchanged,
causing rejection before verified hook installation. The typed bridge must
translate zero to wildcard 0 and every nonzero value to literal 1, matching
Signature's existing semantics. Do not loosen the public scan ABI, signatures,
uniqueness, module identity, generation, lifetime or budget checks.

An offline disk-only check of the canonical chat binding found one .text match
at RVA 0xDA2F2 with executable target RVA 0x7AEB40. This is not a live native-call
claim. The mask-bridge correction and redacted original hook-error diagnostics
are staged for verification; the running/live payload is not changed by this
additional source work. Any subsequent refusal must retain its original reason.

The typed-provider mask conversion is implemented without changing the public
scanner. An owned executable unit fixture (no OS-specific syscall bytes/RVA)
proves generated-style exact masks resolve and prepare/revalidate a hook target;
direct C-ABI use of the same 0xFF masks still fails, and literal-zero, wildcard,
mismatch and ambiguity controls remain enforced. Redacted hook diagnostics now
retain stage and original typed rejection reasons instead of only status -7.

The feature-enabled mask-fix candidate is staged at
`target/ffxiv-profile-hook-diagnostic/staged/andromeda.dll`, SHA-256
`a4ee7f25a74fdcbe18e2d0143c81c072ac5e2d1ded59828f64fcb2d045cc3c50`.
No live deployment or additional game launch has been performed for this
candidate. Live clock success remains unverified pending approval and testing.

The user subsequently approved deployment and one validation launch. The mask-fix
payload was installed with backups under
`target/ffxiv-profile-hook-diagnostic/live-deployment.7Wxm/`; protected proxy,
ReShade and settings were unchanged. Fresh logs reported `FFXIV time snapshot
ready`, but the user observed 00:00:00 and severe stalls (roughly one refresh
every 20 seconds). This is a failed live validation, not clock correctness or
acceptable performance. The launch has exited. Do not relaunch or claim success;
trace recurring clock/endpoint resolution and per-frame scanning costs offline
before proposing a fix. No rollback has yet been performed.

Source tracing confirms the clock invokes GetMacroTime on every frame, and each
static accessor preparation requests a fresh full-module signature scan through
NativeServicesProvider. This is a strong stall hypothesis, not a measured live
performance attribution. Revalidation itself does not rescan. Review resolution
reuse against the mandatory per-call uniqueness and other checks before changing
the contract: retaining a module does not establish immutable executable bytes.
Zero time remains separately unverified; do not conflate endpoint availability
with freshness or correct title-screen/game-state clock semantics.

Read-only architecture review recommends an offline owned-memory scan baseline
before optimization. Do not cache resolved addresses under the current contract:
PreparedData revalidation does not repeat uniqueness or relative-route resolution,
and module generation is not a memory-mutation epoch. Benchmark the current
58,847,232-byte domain with positive expected-address assertions and real
duplicate/destroy/restore mutations, then consider matcher/buffer improvements
that preserve whole-domain per-call checks. A provisional synchronous callback
budget of 2 ms is an evaluation target, not an established result or approved
policy change. No further deployment or launch is authorized by this review.

The offline GNU/Wine unoptimized scan-only baseline over 58,847,232 owned bytes
measured 4,881.916 ms median and 4,907.232 ms maximum across three scans. Positive
expected-address, duplicate rejection, destroyed-pattern rejection and restored
success controls passed. Evidence is under `target/native-scan-performance/`.
This confirms a multi-second cost in the tested scan path, not the exact live
frame attribution or resolve-once performance. Unreadable static-route mutation
was not covered by this scanner-only fixture. The user has requested comparison
with Dalamud caching; the pinned FFXIVClientStructs resolver and generated static
accessors resolve once and reuse Address.Value. Any equivalent cache in Andromeda
requires an explicit revision of per-call resolution/uniqueness policy while
retaining exact identity and per-use lifetime/generation/readability checks.

## Approved in-memory signature caching policy

The user approved following Dalamud's resolve-and-reuse model after review of
its startup resolver and generated accessor behavior. This supersedes the
historical per-call whole-image uniqueness requirement above: a successful
signature resolution may be reused only within its owning authorized profile,
retained module and session lifetime. No disk cache, version-only trust, public
ABI change or new executable promotion is authorized by this decision.

Exact executable/profile selection remains mandatory. Every use must still
pass current admission, lifetime, generation and readability checks, and cached
resolution must not bypass the existing typed route/receiver/schema checks.
Cache reuse does not promise detection of newly introduced duplicate signatures
elsewhere in the image after initial resolution; module generation is not a
memory-mutation epoch. Mutable pointer/slot contents must not become stale data
snapshots merely because their signature location is cached.

Implementation and tests must prove repeated positive reads with one resolution,
freshness of changing data, isolation across owners and fail-closed revocation
and invalidation. New unresolved/ambiguous routes remain fail-closed. Review the
implementation and evidence before any further live deployment or launch; live
clock correctness remains unverified.

The implementation scope is a provider-local cache of successful unique raw
signature locations for the selected immutable profile, not cached prepared
capabilities or data values. Normalize mask keys without including relative-follow
mode; relative following and pointer reads still run on each use. Bound the cache
to 4,096 entries, with unknown signatures and overflow using the uncached path.
Do not cache missing, ambiguous or failed resolutions.

Before reuse, obtain fresh admission and validate current session/module-handle
membership and generation. Verify the cached anchor's bounds, readability and
original signature bytes; changed or unreadable anchors fail without silently
rescanning. Provider-local synchronization must avoid duplicate concurrent cold
scans without holding the services-state lock during scanning. Another provider
starts empty, and close/revocation must make old entries inaccessible.

This is lazy resolution, not eager startup resolution of the complete catalog.
The first use still pays the existing cold-scan cost; eliminating recurring scans
does not promise zero startup/first-use stalls. Offline validation must measure
warm latency and count actual scanner entries, not infer performance from cache
presence. Implementation and feature-enabled candidates remain review-gated.

An initial provider-local implementation and feature-enabled candidate are staged
under `target/native-signature-cache/`. Initial owned-fixture measurements report
7 microseconds median / 17 microseconds maximum for three warm raw-signature
lookups, with one cold scanner entry. These are not complete clock-refresh
timings and are not directly comparable workloads to the 58 MB cold baseline.
The initial common Wine suite passed 37 tests. Parent review identified missing
positive changing-static-data and cache-boundary evidence; those regressions and
the lifetime/concurrency source review remain pending. Do not deploy this
candidate or infer semantic clock correctness from raw-cache timing.

The read-only lifetime/concurrency review found no cache-isolation, lifetime or
deadlock defect, but identified a cold/warm false-rejection discrepancy: the
initial cached-anchor readability check required a single memory-query region,
while cold scans can match across contiguous readable regions. Correct anchor
validation to retain module bounds and use the existing region-by-region exact
read, with boundary success / unreadable rejection / restoration regressions.
Do not relax the context's separate target protections. This correction and
freshness/boundary evidence are required before candidate acceptance.

The correction and owned-static-data regressions are implemented. The current
common Wine suite passes 38 tests. A focused fixture independently changes data,
redirects the relative slot, rejects unreadable target data, restores it, and
asserts new expected addresses/bytes while retaining one total scanner entry.
Cross-region cached anchors likewise succeed, reject a NOACCESS region and
recover after restoration. A separate provider performs its own cold scan.
The focused fixture measured 18 microseconds for one warm prepare-and-copy
operation (17 microseconds in the full suite); this is not an end-to-end plugin
frame or a live-game measurement. Poison and capacity-specific tests remain
unexecuted. Artifact provenance reconciliation and final repository checks are
pending; no deployment or launch has occurred for the cache candidate.

Artifact reconciliation and parent repository checks are complete. The reviewed
revision-2 feature-enabled payload is
`target/native-signature-cache/revision-2/staged/andromeda.dll`, SHA-256
`5e6ccc3cf9c8235cbf96d510b8ae0b515f5f4567e85147de52fa723eab90c34e`.
Its source hashes match the current implementation and tests; the current
manifest is `target/native-signature-cache/evidence-manifest.txt`. Parent
FFXIV-enabled workspace checking, formatting, architecture, core isolation and
diff checks passed. This candidate remains uncommitted and undeployed pending
user review. Poison/capacity-specific tests and live clock behavior remain
unverified; the initial cold-scan cost remains.

The user subsequently reported that the candidate works and that actual time
loads after logging into the game, then approved committing these fixes. This
supersedes the outstanding user-observable clock-correctness blocker: the
title-screen zero value alone was not proof of an incorrect endpoint. This is
user-reported live clock success, not assistant-driven gameplay, an instrumented
live performance measurement or validation of every native binding. No additional
assistant deployment or launch was performed. The approved commit scope is the
native-profile digest, hook diagnostics, typed mask bridge, session-scoped cache,
their tests/benchmark and this evidence document; earlier loader/graphics work
remains separate.
