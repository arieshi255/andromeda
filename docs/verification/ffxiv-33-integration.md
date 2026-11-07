# Recovered 3.3 integration evidence

Target: `2016.07.05.0000.0001`, executable SHA-256
`d818584c782bbe3cacbc2b306391e6f3246bc3065c517a3324784e49d572ba12`.

## Verification budget

The implementing agent owns each gate. Archive exact commands, environment,
source/input/output hashes, exits and raw diagnostics beneath
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/evidence/`.

| Claim | Minimum evidence | Boundary |
| --- | --- | --- |
| Exact build selects matching layouts and routes | Cross-family selection/rejection tests | No inference from version alone |
| Chat preserves its signed ABI and shared command policy | Both typed families execute actual MinHook and independent C command consumer in fresh Wine processes; cancellation/reentry tests | Controlled native code, not live game dispatch |
| Framework preserves byte return and publishes copied observations | Independent C fixture through installed recovered hook, login/player/logout epochs and cancellation | Game addresses separately corroborated by read-only live observer |
| Physical sheets select independently | Actual captured EXH/EXDF rows through family validation/encoding; mutated kind/offset/family rejection | Six reviewed sheets and one explicit derived loading-image field |
| Richpresence consumes semantic metadata | Descriptor names/kinds/flags, joined fields, partial condition knownness and required loading images | Discord publication needs live confirmation |
| Repository integration is coherent | Windows workspace checks, plugin checks, formatting, architecture/isolation checks | GNU checks do not establish MSVC or live loading |

Production catalog registration follows the controlled adapter gates. Live
loader, slash-command and Discord observations remain a distinct final gate.

## Initial accepted results (historical)

Run names below are directories beneath the evidence root above. Each contains
`command.json`, `result.json`, `stdout.log` and `stderr.log`; unsuccessful earlier
attempts are retained alongside the accepted runs.

| Gate | Accepted run | Positive observation |
| --- | --- | --- |
| Final adapter build and suite | `recovered-33-adapter-tests-build-06`, `recovered-33-adapter-unit-wine-02` | Windows GNU build; 225 passed, 33 ignored. Includes registered 2016 identity and omitted-capability assertions. Opt-in skipped/ignored fixtures are not positive execution evidence. |
| Pinned installed chat | `recovered-33-pinned-chat-installed-wine-02` | `CHAT_COMMANDS_NATIVE_BODY_DONE`; actual MinHook, C consumer, signed results, exact argument tail/caller thread, reentry and cancellation. |
| Recovered installed chat | `recovered-33-recovered-chat-installed-wine-02` | Same body marker in a separate fresh process using the recovered generated function type. |
| Recovered installed Framework | `recovered-33-tick-installed-wine-01` | `RECOVERED_33_TICK_BODY_DONE`; seven original calls, byte results, nested ingress, login/player/logout epochs and cancellation. |
| Captured physical resources | `recovered-33-sheets-wine-01` | `RECOVERED_33_SHEET_BODY_DONE`; four sheets, six rows, two joins, 24 physical and six cross-family rejections. |
| Actual installed-data path | `recovered-33-installed-sheets-proton-01` | `RECOVERED_33_INSTALLED_DATA_BODY_DONE`; production handle metadata checks, retained-root marker admission, four supported sheet names, six rows/two joins, selected public schema, marker-change retirement. |
| Final richpresence plugin | `recovered-33-plugin-tests-build-04`, `recovered-33-plugin-wine-02` | 56 passed; recovered negotiation and worker activity body markers; unknown image remains unknown and renders as `li_1`. |
| Richpresence core | `recovered-33-core-wine-01` | 11 passed, including unknown cutscene state with hiding enabled/disabled. |
| Generated native replay | `recovered-33-staging-check-01` | Exact deterministic namespace transformation and accepted manifest/specification hashes. |
| Generated physical schema replay | `recovered-33-schema-check-01` | Four sheets, 86 descriptors, exact schema identity. |
| Workspace and boundaries | `recovered-33-workspace-check-01`, `recovered-33-isolation-check-01` | Windows GNU check and default/opt-in graph isolation pass. |
| Final formatting and architecture | `recovered-33-format-check-02`, `recovered-33-plugin-format-check-01`, `recovered-33-architecture-check-02` | Both formatting checks pass; architecture guard scans 8,695 maintained sources. |
| Feature-enabled deliverables | `recovered-33-runtime-build-01`, `recovered-33-plugin-build-01` | Payload `ffxiv`, entry `ffxiv,loader`, and richpresence Windows GNU debug builds pass. |
| Staging and hash ledger | `recovered-33-artifact-stage-01` | 9,241 source/recovery-input hashes and exact staged/installed artifact hashes. |

The installed-data test ran as a separate Windows test process inside the live
client's existing Proton container. It exercises `sheet_admission::open_selected_root`,
the same installed-data half called after native authorization in `admit_result`.
It uses no Wine identity exception and does not impersonate a game module.
Production native module selection, generation and profile-pointer checks remain
separate gates; this run does not establish live adapter composition.

The earlier 6,000-sample read-only observer capture and fresh New Gridania sample
are recorded in `live-read-only-acceptance.md` under the evidence root. They
corroborate routes, copied fields and lobby transitions, not installed Andromeda
hooks or Discord publication.

## Initial staged deliverables

Immutable staging directory:
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/staged/recovered-33-01/`.
Its `ledger.json` records source/recovery inputs and deployment destinations;
SHA-256: `dc022ca946d8ad044da87c7512cb07cc378d53c4dc6f1d5a085f6760b325bf20`.
Documentation updates after staging do not change the compiled artifacts.

| Artifact | SHA-256 |
| --- | --- |
| `andromeda.dll` | `58f7bf62e461b4652208e63ee7a515477c25a05167cdbf9681f328e2001650d4` |
| `andromeda_entry.dll` | `c8d5e8d9bc921e7b61542c30b7a391f106135669a2c1544ff09d1f751a1e5340` |
| `andromeda-loader.exe` | `929cf2834f45a190f123cdd682c17b640d80faabc52bd03325f10bed06e0150e` |
| `andromeda_richpresence.dll` | `3edb7ca70f1c9d5ef01bb87e5965591e8f37fdf01dbf10ca627687d89eda1e39` |

The initial payload was staged under the existing prefix's
`AppData/Roaming/Andromeda/loader/dev/`; richpresence and its manifest are in
the adjacent flat `plugins/` directory. The prior payload bytes are retained
as `previous-andromeda.dll` in the staging directory. No files are staged in
the game installation. Its executable digest was rechecked during staging.

## Historical readable-image scanner correction (superseded)

This intermediate implementation and its staged snapshot are retained as
historical evidence. The PE `.text` implementation below supersedes them.

The live launch at `2026-11-07 05:51:54 +01:00` selected the recovered profile
but failed at chat `prepare_hook` with `Context(Provider(ScanFailed))`. Generic
DX11 startup continued; Framework sampling stopped at zero ticks. The entry
log reached the post-bootstrap-gate payload path, but has no per-patch success
record. The staged entry has the FFXIV feature enabled; bootstrap selection is
basename/AMD64-based and also applies to 3.3.

`recovered-33-scan-repro-wine-01` reproduced the scan failure without running
the bootstrap or game entrypoint: the strict whole-image scan found one match
and then failed at the execute-only `text` region, RVA `0x1a9c000`, size `0x4000`,
protection `0x10`. The attempted per-build `.text` restriction was not accepted
and has been removed, including its profile fields and authorization API.

That intermediate native resolver enumerated committed readable spans over the entire
retained image. Adjacent spans are coalesced; unreadable gaps break overlap;
match counts remain global. Query failure or failure to read any selected span
rejects the result. The explicit-range public API remains strict, including its
argument-validation precedence. Module/session membership, full-image budget,
cache-byte/protection validation and revocation still apply.

| Claim | Accepted run | Positive observation |
| --- | --- | --- |
| Windows test build | `recovered-33-readable-scan-build-02` | Common and adapter Windows GNU binaries compiled. |
| Common scanner/provider behavior | `recovered-33-readable-common-wine-02` | 178 passed. Body markers cover execute-only/noaccess/guard/uncommitted gaps, global counts, adjacent-region/chunk overlap, clipped bounds, selected-read failure after a match, cache and revocation. |
| Adapter regression suite | `recovered-33-readable-adapter-wine-01` | 225 passed, 34 ignored. Reused after the final change limited to restoring explicit-range invalid-length error precedence; common tests and the exact-image gate reran after that change. |
| Exact installed image | `recovered-33-readable-image-wine-02` | Six signatures resolve through the production provider; typed chat preparation and four static routes pass. All six strict whole-image controls still fail with partial-read status. `RECOVERED_33_IMAGE_SCAN_BODY_DONE` reports zero native game calls. |
| Repository checks | `recovered-33-readable-workspace-check-01`, `recovered-33-readable-format-check-01`, `recovered-33-readable-architecture-check-01`, `recovered-33-readable-isolation-check-01` | Windows workspace, format, 8,698-source architecture and default/opt-in isolation checks pass. |
| Feature-enabled rebuild | `recovered-33-readable-runtime-build-01` | Payload `ffxiv` and entry `ffxiv,loader` built. |
| Refreshed staging | `recovered-33-readable-artifact-stage-02` | 9,244 source/input hashes, rebuilt artifacts, observed installation hashes and prior launch logs archived. |

The first restaging attempt stopped before writes because the installed payload
had become a symlink to Cargo's debug DLL, and the installed richpresence DLL
differs from the initial staged plugin. The successful run is **stage-only**;
it preserved that setup. The payload symlink then resolved to the rebuilt
readable-image scanner. The installed plugin hash is an observation, not acceptance of
that different binary.

Fresh immutable snapshot:
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/staged/recovered-33-02/`.
Ledger SHA-256:
`8225b07ae950a954ce62dfc1e45fcc03ff67c52a1fcba57ec707a1ac6e56ac6c`.

| Rebuilt artifact | SHA-256 |
| --- | --- |
| `andromeda.dll` | `520d83a0f80fffed1224289202213a50ba78930bd8ea6d531cb1fd7fc38a797f` |
| `andromeda_entry.dll` | `6d1ec3ba2174c01ecad25148c48c755447370e670d09c232fab75c1206dad770` |
| `andromeda-loader.exe` | `ceb3200ed5099a3c685f0e6afb62b7fd7392b408febbe02cc76061bc13376d0f` |

The research `live/launch_staged_33.py` selected this snapshot and checked
both staged artifacts and the observed installation. Generated/schema and
original richpresence fixture evidence are reused; their inputs did not change.

## PE `.text` instruction scanning

The user selected `.text` for all instruction signatures: hooks, callable
bindings and static-address instruction anchors. The implementation follows
the reviewed [Dalamud search-space definition](../references/dalamud-memory-permissions-and-scanning.md):
exact `.text` section name, `VirtualAddress`, and `VirtualSize` from the loaded
PE. For this executable those are RVA `0x1000`, length `0x11d3f9a`; the rounded
mapped extent `0x11d4000` is not the scan length.

Explicit module scans again cover the whole image without readable-region
filtering. Text scans also use strict reads; neither path changes protections.
Missing/duplicate/malformed `.text` metadata rejects instruction scanning with
no module fallback. Each retained module generation owns its parsed range;
text and module signature caches have separate scope keys. Relative static
routes may resolve data outside `.text` and retain their existing validation.

| Claim | Accepted run | Positive observation |
| --- | --- | --- |
| Windows test builds | `recovered-33-text-scan-build-01`, `recovered-33-text-adapter-build-02` | Common/native/adapter Windows GNU binaries compiled; final adapter fixture update compiled. |
| Common scanner/provider suite | `recovered-33-text-common-wine-01` | 174 passed, one isolated test ignored; PE exact-name/VirtualSize and malformed-header checks execute. |
| Isolated search-domain checks | `recovered-33-text-domains-wine-01` | `TEXT_SCAN_DOMAINS_BODY_DONE`; text excludes data duplicates, text duplicates remain ambiguous, cache scopes stay separate, strict reads and cached-anchor protection checks reject unreadable bytes, protections remain unchanged, revocation rejects access. |
| Exact installed image | `recovered-33-text-image-wine-01` | `RECOVERED_33_TEXT_SCAN_BODY_DONE`; six signatures, chat preparation and four static routes pass. Whole-module controls fail even after text-cache hits. Zero native game calls. |
| Adapter regression suite | `recovered-33-text-adapter-wine-02` | 225 passed, 34 ignored. Two former DOS-header anchors now use `.text`, preserving distinct kernel32/ntdll fingerprints and retained ownership checks. |
| Independent native fixture build | `recovered-33-text-fixture-build-01` | C fixture compiles with warnings as errors; scanned static-route markers reside in `.text`, referenced objects remain in data storage. |
| Both installed chat families | `recovered-33-text-pinned-chat-wine-01`, `recovered-33-text-recovered-chat-wine-01` | Each executes `CHAT_COMMANDS_NATIVE_BODY_DONE` in a fresh process with actual MinHook and the C command consumer. |
| Installed recovered Framework | `recovered-33-text-tick-wine-01` | `RECOVERED_33_TICK_BODY_DONE`; seven original calls, nesting, byte result, epochs and cancellation. |
| Repository checks | `recovered-33-text-workspace-check-01`, `recovered-33-text-format-check-01`, `recovered-33-text-architecture-check-01`, `recovered-33-text-isolation-check-01` | Windows GNU workspace, formatting, 8,698-source architecture guard and default/opt-in graph isolation pass. |
| Feature-enabled rebuild | `recovered-33-text-runtime-build-01` | Payload `ffxiv` and entry `ffxiv,loader` Windows GNU debug builds pass. |
| Stage-only snapshot | `recovered-33-text-artifact-stage-01` | 9,245 source/input hashes, rebuilt artifacts and observed installation hashes archived; the installed payload symlink resolves to the new DLL. |

The initial adapter run (`recovered-33-text-adapter-wine-01`) failed only the two
DOS-header fixture assumptions; its raw diagnostics remain archived. The exact
image and common evidence is reused after that test-only correction. Existing
generated/schema and richpresence evidence retains its unchanged input boundaries.

PE-scanner immutable snapshot:
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/staged/recovered-33-03/`.
Ledger SHA-256:
`54afcaeb9628940e910a85b8e8c129e679dacf49510548cea457e40f832fc4e7`.

| Rebuilt artifact | SHA-256 |
| --- | --- |
| `andromeda.dll` | `b382e69251525a6bcf1066cbb99e3003b2450039f531ebd5ab456cd4fae6f411` |
| `andromeda_entry.dll` | `412dc23c88895bc0a579ceaf99ad32f213123b461ff00544056499cf9b5c21f4` |
| `andromeda-loader.exe` | `57169a57d276cae6efb059ff7185670d81a99d6affe9cea1a8c2f0f15b0fafdc` |

At this gate the research launcher selected `recovered-33-03`. Stage-only operation preserved
the user-managed payload symlink and installed richpresence binary (observed
SHA-256 `48938e196824d76d00d3a08e2cd5e1018da4f94edb7129ac73089df9e56310ac`).
The staged plugin remains the previously accepted binary; its evidence does
not transfer to the differing installed plugin. This final documentation update
postdates the ledger and changes no compiled artifact.

## Proton profile alias and plugin discovery errors

The user confirmed the signature-scan error was gone on a subsequent live launch.
The plugin window then reported `symlink/reparse path is not allowed:
C:\users\steamuser` and displayed a synthetic "Managed plugin selection" card.
The store's ancestor walk incorrectly crossed its configured root into
Proton-managed profile paths. That failure also blocked the local Richpresence
manifest because the loader could not establish the managed selection.

Store validation now checks the configured root and each descendant component,
allowing host-managed links above that root. Archive paths, staging, selections,
receipts and nested binaries retain link/traversal checks. Discovery failures
are separate loader diagnostics rendered as a banner; they do not create plugin
rows. Malformed/unreadable selections still block ambiguous local discovery.

The implementing agent owns these gates; all runs use the evidence root above:

| Gate | Accepted run | Observation |
| --- | --- | --- |
| Windows test build | `proton-plugin-profile-build-03` | Feature-enabled runtime tests compile for Windows GNU. |
| Package/store behavior | `proton-plugin-profile-store-wine-01` | 19 passed; relative `steamuser -> host-user` fixture publishes, discovers and reuses packages. Store-root/staging/binary links remain rejected. `PROFILE_LINK_STORE_BODY_DONE`. |
| Loader behavior | `proton-plugin-profile-loader-wine-01` | 19 passed, one installed-profile test ignored; malformed/unreadable selections block native loading, create no synthetic plugin row, and retain an error diagnostic. |
| UI behavior | `proton-plugin-profile-ui-wine-01` | 10 passed; rendered discovery error remains visible with zero installed plugins and no plugin controls. |
| Repository integration | `proton-plugin-profile-repositories-wine-01` | Nine passed, including nested package install and stale-plan/failed-download behavior. |
| Actual installed profile | `proton-plugin-profile-installed-proton-02` | `PROTON_PROFILE_DISCOVERY_BODY_DONE`; production discovery through `C:\users\steamuser` in the existing prefix finds Richpresence, blocks no IDs, creates no synthetic entries, and loads no native DLL. |
| Repository checks | `proton-plugin-profile-workspace-01`, `proton-plugin-profile-format-02`, `proton-plugin-profile-architecture-01`, `proton-plugin-profile-isolation-01` | Windows workspace, formatting, architecture and default/opt-in graph checks. |
| Payload rebuild | `proton-plugin-profile-runtime-build-01` | Windows GNU `andromeda-lib/ffxiv` build passed. |

The actual-profile test uses Proton's existing `proton-cachyos-slr` Wine binary.
Its initial probes used Rust handle-based metadata, which describes the resolved
directory under Wine; those setup assertions failed before discovery. The final
test positively observes the reparse bit using the same path-based
`GetFileAttributesW` query responsible for the production rejection, then executes
discovery. Those failed probes are retained; the correction changes only that
test's observability. Package, loader and UI results are reused unchanged.

This establishes discovery and controlled rendering, not live Richpresence
initialization or Discord publication after restart.

`proton-plugin-profile-artifact-stage-01` created the stage-only snapshot
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/staged/recovered-33-04/`
and recorded 9,245 source/input hashes. Its ledger SHA-256 is
`43750106b1228f4d3a9c8decb52423649b67fe1a186f52e5817100d6a60ff9d3`.
The rebuilt payload SHA-256 is
`2ff58032c3ae73a5741f680dee803ebe4a11d9647ebcf2f5774a3068ecd1fd6b`;
the installed symlink resolves to that artifact. The research launcher selects
this snapshot. Bootstrap/loader and installed Richpresence hashes match the
previous gate. This final staging note postdates the ledger.

## User-confirmed live acceptance

Following the `recovered-33-04` payload rebuild, the user reported: "the plugin
loads, and I verified that the chat command handler and rich presence is
working." This establishes user-observed live operation in the existing setup.
The installed Richpresence DLL differs from the staged DLL as recorded above;
this report applies to the installed setup. Specific transition scenarios and
the missing optional presence fields were not individually verified by that
report. The next recovery gate addresses those missing fields and removal of
the plugin's version-specific accommodations.

## Full presence runtime integration

This gate integrates the recovered observations and removes the Richpresence
schema branch, optional-loading-image accommodation and unknown-cutscene policy
relaxation. Earlier live acceptance above applies to the previous installed setup;
live confirmation of the new work was pending when this controlled gate was
recorded. The subsequent user confirmation is recorded at the end of this section.

### Independent identities

The executable identity at the top of this record is unchanged. The current
generated capture is `ffxiv-3.3-native-layout/richpresence-full-01`: thirteen
selected declarations, 71 types, 386 members, 14 generated and 70 unsupported
members. Its eleven bindings comprise two direct, one virtual and eight static
routes. Unsupported capabilities remain omitted.

| Input/artifact | SHA-256 |
| --- | --- |
| Native IR | `0def465b6bfafe327cb81c767af439b1c87622db4a2edb4dd296f368c4231162` |
| Recovered source specification | `8e698406c16965b176ebb0aa75b9e311e88e515d1358079b2607356298f71515` |
| Binding manifest | `636ac77af15759050b31c5a00741a94eed594f22ecfb8d53223c2ac71e396077` |
| Original generated-source inventory | `7d1a074bed1c8001d3dce502751f2ecc2a1c7554b0a934b93604b7e1109a1abc` |
| Namespace-staged native source | `c2c06fdebe7293bb0aec1f5e9e8af4262be9a61b42de60f2d89c7c086b6322b5` |
| Six-sheet schema | `a7593590045cf21cac5f8e502002aaee416ae3ace9dde1c92d166e79d946a6ca` |
| Loading-image evidence manifest | `9b2deb42c97f6756c0a32fa82f43b75008324b07c05c706f391d88c3834db865` |

The previous generated family is preserved externally at
`ffxiv-3.3-native-layout/native-family-before-richpresence-full-01/`.
The read-only upstream clone and original IDA databases were not modified.

### Accepted controlled gates

All run names below are under the same evidence root. Compilation, emission,
execution, schema equality and executable authorization remain distinct claims.

| Gate | Accepted run(s) | Observation |
| --- | --- | --- |
| Full generated candidate | `richpresence-full-{player-c,player-archive,build}-01` | Corrected independent PlayerStatus C archive and genuine generated Windows build. |
| Generated calls | `richpresence-full-{player,utf8}-wine-01` | Positive fixture bodies: received/reset identities and rejected short/stale reads; six UTF-8 C calls and four rejected calls. |
| Deterministic generation | `richpresence-native-determinism-01`, `richpresence-schema-determinism-01` | Exact staged native hashes; six sheets and 91 physical descriptors. Derived loading-image ordinal is additional. |
| Adapter | `richpresence-adapter-tests-build-03`, `richpresence-adapter-wine-02` | 229 passed, 34 ignored. Identity/config precedence, cycle/depth/unreadable/type rejection; FC/map/party/housing; partial conditions; public-instance boundaries. Ignored/skipped tests are not positive evidence. |
| Richpresence | `richpresence-plugin-tests-build-03`, `richpresence-plugin-wine-02`, `richpresence-core-wine-01` | 57 plugin and 11 core tests pass. Semantic descriptors/flags, opaque schema identity/staleness, required loading image, known cutscene policy, truthful unknowns and territory retention. |
| Captured sheets | `richpresence-six-sheets-wine-01` | Six real EXH/EXDF sheets, world/DC joins, eight normalized loading-image examples and physical-schema rejection. |
| Exact executable | `richpresence-ten-signatures-wine-01` | Ten signatures and eight static routes through production `.text`; whole-image controls remain strict; zero native game calls. |
| Installed hook regressions | `richpresence-hook-fixture-build-01`, `richpresence-{pinned-chat,recovered-chat,recovered-tick}-wine-01` | Independent C build and actual MinHook in three fresh Wine processes; signed chat returns, exact arguments, byte tick return, reentry, epochs and cancellation. |
| Installed six-sheet data | `richpresence-api-installed-tests-build-01`, `richpresence-installed-sheets-proton-02` | Production admission in the existing Proton prefix; six sheets, ten rows, four joins, Gridania→3/Foundation→5, selected public schema and marker-change retirement. |
| Public ABI | `richpresence-{data,presence}-api-wine-01`, `richpresence-c-abi-check-01` | Two data and two presence Rust tests execute; independent Windows C11 compile-time size/offset/version/flag assertions pass. C compilation is not a native-call claim. |
| Repository checks | `richpresence-workspace-check-01`, `richpresence-isolation-01`, `richpresence-architecture-01`, `richpresence-format-check-02`, `richpresence-plugin-format-check-01` | Windows GNU workspace, default/opt-in graph isolation, 8,721-source architecture guard and both formatting checks pass. |
| Artifacts | `richpresence-payload-build-01`, `richpresence-plugin-build-01` | Feature-enabled Windows GNU payload and Richpresence DLL builds pass. Bootstrap/loader artifacts are reused byte-identically from the preceding stage. |

The installed-data gate ran as a separate test process with
`/usr/share/steam/compatibilitytools.d/proton-cachyos-slr/files/bin/wine` and the
existing game prefix; no game process was running when checked. It establishes
installed-data access, not live native adapter composition. Ordinary native
fixtures used `WINEPREFIX=/home/mimi/.wine WINEDEBUG=-all`.

Retained initial failures were fixture migrations: `richpresence-adapter-tests-build-01`
had one old array assignment after introducing `PresenceConditions`;
`richpresence-adapter-wine-01` expected ABI minor 3 and seven bindings;
`richpresence-plugin-wine-01` advertised data minor 1 in fake tables and expected
the old duplicate-descriptor error classification. Final suites above pass.
The separate API layout test's expected minor was also updated to 2 before its
accepted execution. These final API/installed-data fixture changes are test-only;
the production artifact builds and broader controlled suites remain applicable.

`richpresence-installed-sheets-proton-01` passed but printed the old four-sheet
marker despite asserting six enumerated sheets. The final `-02` gate corrects
that marker and positively reads World/DC rows and derived images as well.
`richpresence-runtime-environment-supplement.json` records the five omitted
`ANDROMEDA_*` assignments reconstructed from the original invocations, explicitly
distinguished from contemporaneous capture. The original records remain intact;
the wrapper now captures those variables directly.

### Publication boundaries and staging

Presence ABI 1.4 preserves the 336-byte body and marks only duty/cutscene subsets
when the full condition set is unknown. Data ABI 1.2 marks derived fields in the
high-bit ordinal namespace on both descriptors and values. Physical ordinals
remain intact, including historical TerritoryType ordinal 7 (ExclusiveType).
Loading images follow Region → exact client switch → exact texture filename,
normalized to the existing image IDs. Richpresence has no production 3.3 schema
branch and requires loading-image metadata and known cutscene state.

World IDs require received PlayerStatus, matching local entity, and matching
config character identity. Raw public-instance values remain unknown until a
change is witnessed within one continuously sampled loaded character/territory/map
epoch. Missing observations, transitions or identity/epoch changes reset this
evidence. A same-valued network update is not distinguishable by polling and
therefore remains unknown after reset.

The stage-only snapshot is
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/staged/recovered-33-05/`.
Its ledger includes the full candidate, six-sheet resources, condition/loading
captures, current fixtures and source/evidence input hashes. The user-managed
payload symlink still points exactly to Cargo's debug DLL, now containing the
rebuilt payload. The installed Richpresence DLL, plugin manifest and configuration
retain their pre-build hashes; the new plugin and manifest are staged for the next
live test. `plugin.json` is the staged manifest (installed name `richpresence.json`).

| Staged artifact | SHA-256 |
| --- | --- |
| `andromeda.dll` | `171d76d2eeee4733a573ac9ec335b2d21135bf8e83502e2881da61da36e813c9` |
| `andromeda_richpresence.dll` | `14bd771a2d22257948e9929f942ebcd4c6cb268d2166dc81b14f125892c5a22a` |
| `plugin.json` | `fdd0b1ab4cebcd5d925a9232feba6c5b060073a700973dfbdb5b8949b4ec7cb0` |

Live acceptance should exercise login/world identity, FC/status, a cutscene/duty,
party changes, a territory transition and the expected loading image; housing and
instance observations need their corresponding in-game contexts. The current
controlled evidence does not claim these live transitions or Discord receipt.

`richpresence-artifact-stage-01` recorded 9,765 source/recovery-input hashes.
Ledger SHA-256:
`c0b857f074f6f02ad4c5d1fcfbea6cff2c8aac2485806bb5048d551096387c14`.
`richpresence-runtime-acceptance.json` binds the accepted gates, raw diagnostic
hashes, environment supplement and installed-artifact preservation checks to
that ledger. This staging note postdates the ledger and changes no code.

### Subsequent user-confirmed live acceptance

After completion of the full runtime integration and `recovered-33-05` staging,
the user reported: “Yes, it works. Good work.” This updates the pending-live
status recorded at the controlled gate above. It establishes user-confirmed
operation of the latest work, without an individually enumerated transition
matrix or a new installed-artifact hash capture. The immutable acceptance JSON
retains its original pre-confirmation status.

The [data-recovery handoff](../research/ffxiv-33-data-recovery.md) records how the
native and sheet data were obtained, exact evidence locations, reproducible
commands, historical pitfalls and remaining recovery boundaries for the next agent.
