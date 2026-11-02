# Andromeda Rich Presence Core NOTICE

This crate is an AGPL-3.0-or-later derivative work of
`Bronya-Rand/Dalamud.RichPresence`, commit
`c6b414d4d860c548a563f3eb152a04b858e1ad04`.

Upstream copyright is retained by the original authors. The upstream project
and its source are available at:

<https://github.com/Bronya-Rand/Dalamud.RichPresence>

The Rust implementation in this directory ports the upstream configuration,
tag vocabulary, context/presence policy, and continuity-sensitive FC cache
semantics. It intentionally does **not** read game memory or manufacture live
state. An adapter must provide an owned `PresenceSnapshot` before this crate
can produce an activity.

This file is a notice, not a grant of additional rights. The complete
GNU Affero General Public License, version 3, 19 November 2007, is included
in `LICENSE`; this crate is offered under version 3 or any later version.
