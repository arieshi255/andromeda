# Andromeda Discord Bridge offline relay core

Copyright (C) 2026 Andromeda contributors.

This crate is an original, game-neutral implementation released under the
GNU Affero General Public License, version 3. It contains no copied upstream
source. The crate is intentionally only an offline queue and recording
transport boundary; it is not an Andromeda plugin and does not connect to a
game, host ABI, Discord gateway, or HTTP service.

The intended outbound relay behavior is informed by
`reiichi001/Dalamud.DiscordBridge` (https://github.com/reiichi001/Dalamud.DiscordBridge,
AGPL-3.0), a fork of `goaaats/Dalamud.DiscordBridge`
(https://github.com/goaaats/Dalamud.DiscordBridge, AGPL-3.0).
No source from either repository is included in this offline core.

The complete license text is in `LICENSE-AGPL-3.0.txt`.
