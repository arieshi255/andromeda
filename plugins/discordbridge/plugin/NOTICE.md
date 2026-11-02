# Andromeda DiscordBridge plugin fixture

Copyright (C) 2026 Andromeda contributors.

This source is an original Andromeda fixture-stage plugin consumer and is
licensed under the GNU Affero General Public License, version 3. It uses the
separately licensed `andromeda-discord-bridge` offline relay core as a local
dependency. The relay core contains no copied upstream source.

The intended one-way webhook behavior is informed by
`reiichi001/Dalamud.DiscordBridge`
(https://github.com/reiichi001/Dalamud.DiscordBridge, AGPL-3.0), a fork of
`goaaats/Dalamud.DiscordBridge`
(https://github.com/goaaats/Dalamud.DiscordBridge, AGPL-3.0). No source from
either repository is included here.

The `fixture` feature supplies an in-memory recording sink only. This plugin
does not implement Discord HTTP, TLS, gateway, credentials, deployment, or
live-game integration. See the repository's component licenses before
distributing a combined workspace product; this notice does not make the
whole workspace AGPL-3.0-only.
