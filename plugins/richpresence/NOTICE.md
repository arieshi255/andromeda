# Rich Presence attribution

This AGPL-3.0-or-later Rust port is derived from
[Bronya-Rand/Dalamud.RichPresence](https://github.com/Bronya-Rand/Dalamud.RichPresence),
revision `c6b414d4d860c548a563f3eb152a04b858e1ad04`, by Bronya Rand
(formerly Franz), goat, and its contributors.

The Andromeda port replaces the Dalamud integration with generated Rust game
bindings, copied host interfaces, the Andromeda plugin ABI, the required
`game.ffxiv.data` service, and an independent Rust Discord IPC implementation.
It also changes privacy defaults and documents features that are not
operationally supported.

The complete AGPL version 3 license is included in [`core/LICENSE`](core/LICENSE)
and [`transport/LICENSE`](transport/LICENSE). Historical provenance for the
retired local reader remains in the project history; no reader source or game
archive is part of this workspace.
The workspace components, including the plugin DLL source, are licensed under
AGPL-3.0-or-later. Preserve upstream attribution and provide corresponding
source when distributing covered binaries, subject to the license terms.

Discord protocol behavior was also referenced against
[Lachee/discord-rpc-csharp](https://github.com/Lachee/discord-rpc-csharp)
(MIT). No Discord application, game assets, or credentials are supplied.
