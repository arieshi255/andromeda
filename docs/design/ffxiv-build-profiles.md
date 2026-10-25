# FFXIV build profile promotion

## Reviewed identity

The promoted profile is selected only for this exact installed-image identity:

- executable: `ffxiv_dx11.exe`
- architecture: AMD64 / PE32+
- version: `2026.10.16.0000.0000`
- SHA-256: `46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a`
- file size: `51,976,960`; PE image size: `58,847,232`
- PE timestamp: `0x6ad10bfd`

These are read-only candidate identity facts. Selection does not modify game
files or attach to a process. Any digest, executable-name, architecture, or
version mutation fails closed; there is no zero digest, wildcard, or pinned
profile fallback.

## Source and compiled profile authority

The ABI/layout authority is the matching pinned `FFXIVClientStructs` source at
commit `cbc865fb8a24b434db4437daa565e024e4285f7b`, with IR SHA-256
`f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f`.
The profile references the generated `PINNED_BINDING_PROFILE` directly: all
2,831 entries are retained (1,808 direct, 906 virtual, and 117 static), and
the existing seven callback exclusions remain unchanged. The generated chat
binding supplies its route and signature; the adapter does not duplicate
signatures or ABI declarations.

The binding/source identity may reuse the pinned profile ID because the source
version is exact. The executable digest remains a separate build identity and
must match independently. Existing per-call uniqueness, route executability,
relative-resolution, schema, receiver, generation, and module checks remain
mandatory. The catalog is on-demand metadata; it does not mass-install hooks.

## Evidence and limits

Promotion evidence establishes the installed identity and source/profile match,
plus validation of the complete compiled catalog. It does **not** claim that
all 2,831 native functions have been executed or that every live ABI has been
independently exercised. Offline route auditing is informational, not a
partial runtime whitelist. The [offline route audit](../references/ffxiv-build-audit.md)
reported 1,921 unique direct/static resolutions, four ambiguous resolutions,
906 receiver-required virtual routes, and zero not-found results across the
2,831-entry catalog. Ambiguous, unresolved, or otherwise invalid routes remain
fail-closed at runtime; these counts do not authorize unresolved routes or
prove execution. Runtime calls still require exact profile authorization and
the normal per-call checks.

The FFXIV adapter feature remains optional and off by default. This promotion
does not claim live injection, process attachment, or game execution.
