# DiscordBridge chat consumer and bot hold point

This directory contains an independently built Rust plugin DLL that consumes
the host-owned `game.chat` v1 pull interface. It copies every event's
`source`, `channel`, `sender`, and `text` into owned Rust strings, formats a
bounded relay message, and drains it only from the plugin lifecycle owner
thread.

The plugin is deliberately offline unless a future security-approved bot
activation path is supplied:

- a default build has no bot and stays inactive;
- the `fixture` feature enables only the in-memory recording transport;
- `bot+fixture` has exactly the same recording-only behavior as `fixture` and
  never loads credentials or creates a gateway/HTTP client;
- `bot` without `fixture` requires an explicitly enabled, validated local
  config plus credentials from the secure store. The current store always
  returns `Unavailable` while its pathname/identity race gate is unresolved,
  so this build remains inactive with `unsupported` status and creates no
  worker, gateway, HTTP client, network connection, or avatar request;
- bot startup uses no environment variable, command-line, plaintext credential,
  installed-game, executable, or deployment read;
- a missing or wrong-version `game.chat` provider is retained as an observable
  startup status and never replaced with synthetic data;
- polling has a finite per-frame budget, retries a short buffer without
  advancing the host cursor, and validates all offsets, lengths, and UTF-8
  before enqueueing. A future active worker would receive only an owned copy
  through bounded `WorkerInput::try_send_chat`; frame code never performs I/O,
  waits, runtime work, or queue draining.

The fixture records the exact UTF-8 JSON bytes delivered to the recording sink:

```json
{"content":"fixture.chat|一般|Élodie|こんにちは 🌙","allowed_mentions":{"parse":[]}}
```

This is a fixture-only delivery seam. It makes no live-game, profile, loader,
Discord delivery, or production transport claim. The plugin source is AGPL-3.0
only; this directory does not relicense the GPL-licensed or differently
licensed parts of the surrounding Andromeda workspace. Combined distribution
obligations still depend on the complete set of included components. Upstream
AGPL attribution and both source URLs remain in `NOTICE.md`.

## Security hold and capability boundary

The bot worker, gateway adapter, and HTTP adapter are present as isolated
offline code, but `run_gateway` is intentionally not connected to worker
startup: the protected store is unavailable, and no credentialed Discord
session is authorized by these checks. Stop closes admission and signals
cancellation without joining or replacing a retained worker; pending chat is
discarded. This is not a fully operational bot claim.

The available `game.chat` v1 event contains only source, display channel,
sender, and text. It does not provide duty, world, or retainer data; those
features are not inferred, enriched, or fetched by this plugin.

## Offline checks

From the repository root, with the already-populated Cargo cache:

```sh
cargo test --manifest-path plugins/discordbridge/plugin/Cargo.toml --features fixture --offline --locked
cargo check --manifest-path plugins/discordbridge/plugin/Cargo.toml --features fixture \
  --target x86_64-pc-windows-gnu --locked --offline
```

The fixture DLL exports only these observation getters with `--features
fixture`: `andromeda_discord_bridge_recorded_count`,
`andromeda_discord_bridge_recorded_utf8`,
`andromeda_discord_bridge_stop_count`, and
`andromeda_discord_bridge_last_sequence`. `recorded_utf8` returns the required
or copied length and copies nothing when the caller capacity is insufficient;
it uses caller-owned storage and never exposes a retained host buffer.

The real-DLL host/Wine positive and absent-provider/version/stop controls are
owned by the parent fixture lane; building this crate alone is not evidence of
plugin loading or host delivery.

## Optional game-data reader

The off-by-default `game-data` feature links the exact `physis = 0.7.1`
GPL-3.0 dependency inside this standalone AGPL plugin only. Its private reader
accepts an explicitly supplied read-only `game/` directory, and only permits
generic EXH metadata or an explicitly requested row from `World`, `Item`, or
`ContentFinderCondition`. It performs no path discovery, recursive row scan,
startup read, or Discord egress. No versioned semantic column mapping is
claimed: unknown language/schema returns a typed failure and no fabricated
`Name`, `Icon`, or `Image` enrichment is exposed. Distribution and source-
obligation review is required before shipping this feature.
