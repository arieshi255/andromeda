# Read-only 3.3 sheet probes

These offline utilities inspect the original SqPack archive using the cached
`ironworks` dependency. `INSTALL_ROOT` is the directory containing `game/` and
`boot/`, **not** the `game/` directory. Output must be outside the installation.

The default executable remains the bounded Addon probe:

```sh
cargo run --manifest-path scripts/ffxiv-33/probe/Cargo.toml \
  --target x86_64-unknown-linux-gnu --offline --locked -- \
  --game-root "$INSTALL_ROOT" --output "$NEW_ADDON_JSON"
```

The presence probe accepts up to 16 exact row requests from TerritoryType,
PlaceName, ClassJob, OnlineStatus, World and WorldDCGroupType. It prints physical
column ordinals, offsets, kinds and values, and extracts the referenced EXH/EXD
resources into a fresh output directory whose parent already exists:

```sh
cargo run --manifest-path scripts/ffxiv-33/probe/Cargo.toml --bin presence \
  --target x86_64-unknown-linux-gnu --offline --locked -- \
  "$INSTALL_ROOT" "$FRESH_OUTPUT_DIR" \
  TerritoryType:132 TerritoryType:418 PlaceName:52 PlaceName:2300 \
  ClassJob:19 OnlineStatus:0 OnlineStatus:17
```

It requires archive marker `2016.07.05.0000.0001`, selects English where present
and otherwise the neutral language, and checks row requests against EXH page
ranges. Existing output directories are rejected. The extracted resources
allow independent byte-level verification of the community reader's output.

This Linux utility supplies physical archive evidence. It does not test the
Windows native bindings, assign complete semantic schemas, or authorize an
adapter profile.
