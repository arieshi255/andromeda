# Andromeda Rich Presence transport

This crate is licensed under **AGPL-3.0-or-later**.

The transport protocol and command shapes are implemented with attribution to
[Bronya-Rand/Dalamud.RichPresence](https://github.com/Bronya-Rand/Dalamud.RichPresence)
and the protocol reference
[Lachee/discord-rpc-csharp](https://github.com/Lachee/discord-rpc-csharp).

The Windows endpoint is Discord's `\\.\pipe\discord-ipc-N` named pipe. On
Unix, `ANDROMEDA_DISCORD_IPC_PATH` or `DISCORD_IPC_PATH` can explicitly select
a socket/bridge endpoint; otherwise the usual runtime and `/tmp` socket paths
are tried. No Wine bridge discovery is claimed beyond that explicit path.
