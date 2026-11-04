# Projection provenance

This package is an internal source projection. It exposes no adapter service,
plugin ABI, wire API, executable profile, or deployment authorization.

## Pinned input

* Input: `/tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets/`
* Canonical input manifest: `f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f` (`816` files,
  including the source `Cargo.lock`; the package does not copy that lockfile)
* Supplied historical manifest (absolute-path form): `28ea0ad42a80ae363966378679471026085f873a0218933b664381cf44f8e307`
* Original `Cargo.toml` SHA-256: `59f2c515460430a8c6b945bd3d1abb348180238cf75afec29cab5437635cb5db`
* SaintCoinach provider: `0b22b78f97951bb66bfa78fb561aa4c7bf7af7cd`
* Generated Excel marker: `2026.10.16.0000.0000`
* Original source tree excluding `Cargo.lock`/`target`: `815` files (`Cargo.toml`
  plus `814` Rust/README files)
* Source Rust/README inventory projected: `814` files
* Projected Rust/README inventory after the mechanical helper split: `815` files
* Original `hair_make_type.rs` SHA-256: `3ceb54105daf54de30ce3a2f03109fce2342736a37cd56c112eb40e6593f272f`
* Projected Cargo/source/README manifest: `5d084b75165c4d24dc90374864d0350802b1593b768e5dcc7ec0c34373f5f916` (`816` files)

The input tree was checked for the exact canonical manifest before any output
was written. Any equivalent relocated copy of the pinned tree is accepted;
the content hash, not an absolute path, is the pin. `Cargo.lock` and `target/`
are intentionally excluded from the new package. The generated source is
copied byte-for-byte before deterministic rustfmt projection, except for the
public root module boundary and the mechanical `HairMakeType` split.

## Dependency and notices

The package pins registry `ironworks = "=0.4.1"` with the `excel` feature.
The supplied registry checksum is
`f39c5c802fc29dab4cde744ca2e9b6f718cca9137dc7d25d4a49cb5b75496d1f`.
SaintCoinach/WTFPL and ironworks/MIT provenance are recorded in `NOTICE.md`,
`LICENSE-WTFPL`, and `LICENSE-MIT`.

## Exact projection command

```text
python3 scripts/project-ffxiv-sheets.py --input /tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets --output andromeda-ffxiv-sheets
```

CWD: repository root. Environment: `PYTHONHASHSEED=0`, `RUSTUP_TOOLCHAIN=nightly`
(the script does not depend on hash iteration order). The command is deterministic and may be
rerun for the designated package; it does not delete unrelated output files.

## Deterministic projection facts

The values in this section are produced by this projector on every successful
run; they are not historical validation claims.

* Formatter: `rustfmt 1.9.0-nightly (f8a08b688c 2026-05-30)`
* Pre-format projection manifest: `c03df1f570f48f024bf2523c78b750c6a9c2bbb8101f0d6011457f6cce2b0c67`
* Post-format projection manifest: `5d084b75165c4d24dc90374864d0350802b1593b768e5dcc7ec0c34373f5f916`
* Formatted output hashes: `src/error.rs` `5762d7d10776b361189f8ffae298ac2d45a1acb614c8908aa10bc10cbeea725b`, `src/lib.rs` `2f9f07ab3dea1ccd5a5f556e52ed97ca6815c968b9658d8be423dc3a7b1381d9`, `src/sheet/hair_make_type.rs` `1fdf2b36629a76cbfa74f587daea32ee3c8527815455065275d01e1bb0eb4a3a`, `src/sheet/hair_make_type_populate.rs` `e9b6206c648fef3db150622f66014dcb7a0973b88cf99f2fe9271482c020ee6c`

## Historical validation evidence

The initial projection evidence predates the World.Name facade and is tied to
the original package manifest
`d5909bbb145fd0d5e1d4475f999afe6466f846c585b5316246232434ad692876`; it must not be rewritten with the
current projection manifest. The initial projection command's empty-output log
is archived at `/tmp/opencode/ffxiv-sheets-validation/projection-final.log`
(SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`).
The complete historical raw evidence remains under
`/tmp/opencode/ffxiv-sheets-validation/`, including the original Windows GNU,
workspace, architecture, isolation, and formatter logs. Those records are
immutable historical evidence, not checks performed by a later projector run.
That evidence reports 814 original Rust/README files, 812 byte-identical before
formatting, retention of all 1,166 field/ordinal conversions across the hair
split, and root lockfile SHA-256
`6693830d29505c8d7587173f48edfcc2b7642ed48aae4abf5eaa42b7f9f2edb`.

## Gate-1 facade validation addendum

The following is externally recorded evidence, not validation executed by this
projector. It is tied to the current package manifest
`8a3cdd3eb852f60c765b4d0f196e151a379bc5d6dec6f63dba9f3fc238175f4e` and the
exact raw logs under `/tmp/opencode/ffxiv-world-slice/gate1-facade/`.

```text
python3 scripts/project-ffxiv-sheets.py --input /tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets --output andromeda-ffxiv-sheets
CWD: repository root; environment: PYTHONHASHSEED=0; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/projection.log; log SHA-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

python3 scripts/project-ffxiv-sheets.py --input /tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets --output andromeda-ffxiv-sheets (idempotence rerun)
CWD: repository root; environment: PYTHONHASHSEED=0; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/idempotence.log; log SHA-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

CARGO_NET_OFFLINE=true cargo +nightly check -p andromeda-ffxiv-sheets --target x86_64-pc-windows-gnu --locked --offline
CWD: repository root; environment: CARGO_NET_OFFLINE=true; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/windows-check.log; log SHA-256: 7e67a2a42d27067e2ec6fc1906118fadbab656b281d56b4ee5560a779661a4bb

cargo +nightly fmt --manifest-path andromeda-ffxiv-sheets/Cargo.toml -- --check
CWD: repository root; environment: RUSTUP_TOOLCHAIN=nightly; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/fmt.log; log SHA-256: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855

python3 scripts/check_architecture.py
CWD: repository root; environment: default; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/architecture.log; log SHA-256: 275171e09bb4df0c1764104f31980d2704597e0796a7b7391237ad0c6fd6993e

scripts/check-core-isolation.sh
CWD: repository root; environment: default; exit: 0; raw log: /tmp/opencode/ffxiv-world-slice/gate1-facade/core-isolation.log; log SHA-256: a87ce9cdd6e7cdc06e269a15b7696fb38cf2a63f006edae47d7d5fb9590c4fb1
```

The package-only formatter and architecture checks establish repository
invariants; the Windows GNU check is compilation evidence only. None of these
records proves live-game execution, profile/schema authorization, or the
facade's executed row behavior; the combined Windows consumer assertion is a
later gate.
