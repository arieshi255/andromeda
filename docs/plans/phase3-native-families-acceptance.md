# Phase 3 acceptance — 2026-11-06

**Complete: explicit native family selection.** Implementation and verification
were handled inline. The user's live-game confirmation applies to the preceding
Phase 2 state; this change has the controlled execution evidence below.

## Selection and consumers

- `profiles/families.rs` separates native API, native layout, binding manifest/
  profile, and sheet-schema identities. Sheet revision remains separate.
- `select_families` returns private-field `SelectedFamilies` after exact
  executable fingerprint and observed version consistency checks. Unknown,
  ambiguous, mismatched, and unsupported records fail closed.
- `GameRegistry` retains that tuple. The factory passes it to
  `FfxivNativeRuntime::authorize_selected`; production catalog membership is
  checked by record identity. A selected synthetic record cannot manufacture
  production authorization. Test catalog admission remains `cfg(test)` only.
- Runtime construction retains the tuple, module lease, and generation. Its
  provider receives the tuple's executable-owned routes, including the existing
  validated execution supplement. Prepared calls/data/hooks retain the unchanged
  generic per-use identity, generation, provider, layout, and admission checks.
- `NativeImplementation` exhaustively selects the generated descriptor, schema,
  count, argument validation/dispatch, and registry projection implementation.
  The existing complete family is the only compiled variant; adding another
  requires explicit consumer arms, rather than changing an existing hash.

## Executed two-image matrix

`factory_runtime_tests::external_fixture::two_fingerprints_execute_generated_bindings`
ran with `--ignored --exact --nocapture --test-threads=1` under Windows GNU/Wine.
The real adapter factory selected two independently built C/assembly DLL images
as controlled executable-identity fixtures. These are not two promoted game builds.

| Observation | Fixture 1 | Fixture 2 |
| --- | --- | --- |
| SHA-256 | `ce4eb1e06574eb8fa00e789495aec438906ebc51d139c84179bdecebd707604f` | `b1b7a19c02014660f0134997008e4de52ea08fbd68bc4f2e6d201d27f95f042e` |
| Route profile | `0xA11CE001` | `0xB22CE002` |
| Generated Rust direct result | 1001 | 2001 |
| Published native C result | 1002 | 2002 |
| Virtual route slot | 0 | 3 |
| Copied static record marker | 2103 | 2203 |
| Static route | Direct address | Pointer slot, including null/restore checks |

Both select the same native API/layout family. Their direct signatures, virtual
slots, and static indirection live in separate executable binding records.
`FAMILY_EXECUTION_BODY_DONE` records each observed result and selected identity.

`FAMILY_CACHE_BODY_DONE` follows assertions that fixture 1's prepared call,
prepared data, and prepared hook each return `StaleGeneration` against fixture 2's
context. Generated calls through cached contexts after deactivation are rejected
without incrementing native counters.

## Wrong-family and physical-layout negatives

- Unsupported API/layout family IDs cannot select `NativeImplementation::Pinned`.
  Inconsistent binding-family provenance and unknown digest/version combinations
  are rejected; catalog order never supplies a latest-profile fallback.
- The executed fixture compiles a `repr(C)` shifted receiver containing an
  eight-byte prefix followed by the actual generated `ShellCommands`. It is
  **48 bytes**, versus the generated receiver's **40 bytes**, with the original
  receiver at offset **8**. Its binding deliberately keeps the schema ID equal;
  the real physical layout mismatch is rejected before the native counter changes.
- Wrong ABI, wrong physical layout, and missing binding each report
  `FAMILY_NEGATIVE_BODY_DONE ... native-counter=0 ... rejected=true`.
- The alternate receiver is a negative fixture, not a second promoted generated
  API family. No additional complete family was needed or fabricated. The
  existing generated API/layout declarations and binding artifacts are preserved.
  Field-offset-sensitive C schema hashing and cross-language ABI CI remain Phase 4.

## Artifact identity and preservation

| Identity | SHA-256 |
| --- | --- |
| Native API family / pinned IR | `f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f` |
| Native layout family / generated source manifest | `cb49665956596a3a706a10ac12fee7ccea5df63fbe1f883c19ecb43c33065296` |
| Source manifest | `884405af626ccfe7f9749ed6dfdcfbb042ebef28024b86306729f4e61caa5581` |
| Canonical binding manifest | `2214d3296f0bc1aa9857c2b89e5d1d060e53d8a01e232575c2cda1d6a03106a6` |
| Sheet-schema family | `f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f` |

These are the existing reviewed identities, not newly generated hashes. The
completion manifest separately compares current `andromeda-ffxiv-api` source
hashes against the Phase 2 snapshot to establish preservation of that complete
compiled family. Source commit remains `cbc865fb8a24b434db4437daa565e024e4285f7b`.

## Final validation

Archive: `/tmp/opencode/phase3-completion/`.

| Gate | Result |
| --- | --- |
| Windows GNU workspace / opt-in `ffxiv` checks | Pass |
| Common Wine suite | 164 passed |
| Adapter Wine suite | 216 passed, 29 ignored |
| Explicit executed-family test | 1 passed, native result/counter markers observed |
| Runtime Wine suite | 252 passed, 1 ignored, 4 filtered |
| Real-data/native/common/frame same-session regression | 1 passed |
| Format, architecture, core isolation, diff checks | Pass |

`commands.json` contains exact commands, CWD, exits, and log hashes;
`environment.json`, `toolchain.log`, and `wine.log` identify execution inputs.
`source-sha256.json`, `worktree.diff`, and `test-binaries-sha256.json` identify
the tested source and binaries. `fixture-inputs.json` preserves the cached DLL
build commands, successful exits, and source/binary hashes, all rechecked before
reuse. `completion-manifest.json` binds the final acceptance documents and checks
tested-source stability and generated-family preservation.

Four unstaged runtime DLL tests remain filtered: Discordbridge, Rust SDK command,
and two real publisher/consumer DLL cases. The feature-dependent broker-lock
contention DLL case is also in the skip list. Ignored and zero-test invocations
are not positive evidence. The two explicitly executed ignored fixtures above
are reported separately. No Phase 3 live deployment or new build promotion is
claimed; user-reported Phase 2 live-game success is retained separately.
