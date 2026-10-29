# FFXIV API generator checks

Generated candidates can contain the full type universe even when only a few
callables are selected. Their one-shot verification disables incremental Rust
compilation (`CARGO_INCREMENTAL=0`) while retaining `cargo check --tests` and all
emitted layout assertions. The verifier explicitly selects Windows GNU and
uses cached dependencies offline. These settings are local to its subprocess;
they do not change workspace build profiles or authorize generated bindings.

For an external check from the repository root, reuse the populated target
directory and select the Windows target explicitly:

```sh
CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true \
  cargo check --manifest-path "$CANDIDATE/Cargo.toml" --tests \
  --target x86_64-pc-windows-gnu --offline --message-format=json
```

Use a supervised process-group deadline rather than repeated short outer-tool
timeouts. Keep raw output and require both exit status zero and Cargo's
`build-finished` success record. For diagnosis on the installed nightly compiler,
`RUSTFLAGS=-Ztime-passes` records compiler-phase timings; do not replace other
required Rust flags silently.

The unchanged selected-binding candidate passed the GNU check in 96.6 seconds
with incremental compilation disabled, including all five previously failing
closed `LinkList` layout assertions. This establishes compile-time checks only:
independent contract/provenance validation, linked/native execution, MSVC and
runtime-profile authorization remain separate gates.
