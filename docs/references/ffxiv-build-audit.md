# FFXIV build route audit

`tools/ffxiv-api-validation/inspect_build.py` is the read-only, offline audit
for the complete frozen FFXIV callable catalog. It consumes the authoritative
`scripts/ffxiv-api-coverage/frozen-routing.v1.json` (2,831 entries: 1,808
direct/member, 906 virtual, and 117 static-address routes), the local PE, and
`ffxivgame.ver`.

The candidate identity is the local `ffxiv_dx11.exe` with SHA-256
`46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a`, version
`2026.10.16.0000.0000`, and AMD64 machine type. The parent identity record is
`target/ffxiv-build-candidate/identity.json`. No game file is written and no
process is launched, inspected, attached to, or injected.

## Invocation

```text
python3 tools/ffxiv-api-validation/inspect_build.py \
  --exe /home/mimi/.xlcore/ffxiv/game/ffxiv_dx11.exe \
  --version-file /home/mimi/.xlcore/ffxiv/game/ffxivgame.ver \
  --routes scripts/ffxiv-api-coverage/frozen-routing.v1.json \
  --output target/ffxiv-build-candidate/full-audit.json
```

When present beside the output, `target/ffxiv-build-candidate/identity.json`
is automatically checked as the parent identity record; `--identity-file` can
be used to select it explicitly.

## Candidate result

The generated `target/ffxiv-build-candidate/full-audit.json` contains all
2,831 rows. The 1,925 signature routes produced 1,921 unique resolutions and
four ambiguous results; all 906 virtual routes are explicitly
`receiver-required` and `offlineVerified: false`. There were no signature
not-found results. The ambiguous IDs are:

* `M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetCrafterContentId~System.UInt64`
* `M:FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo.UpdateAetheryteList~FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.Game.UI.TeleportInfo}*`
* `M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager*`
* `M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.SetDrawState(FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.DrawState*,System.Byte)`

The file hash before and after the audit was unchanged at
`46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a`.
Therefore direct/static readiness is false and the existing runtime gate must
deny unresolved or ambiguous routes; this is an honest offline audit result,
not a claim of live-game execution or live-call readiness. Virtual receivers
remain untested, and no profile filtering or override was made.

The report preserves every canonical route. Member and static signatures are
scanned only in the loader-shaped `.text` RVA region. PE section raw offsets
are used solely to read file bytes; they are never treated as RVAs. Section
virtual tails are zero-filled, and all reads and signed rel32 targets are
bounds checked. Explicit and automatic relative follows use the same algorithm
as `andromeda-native` (`current + displacement offset + 4 + signed disp32`).
There is no first-match or whole-image fallback: not-found and ambiguous
results stay unresolved.

After a unique signed-relative resolution, the auditor applies the same
runtime-domain section-rights boundary: direct/member targets must be in an
executable PE section, while static-address targets must be in a readable PE
section. Missing or incompatible rights produce `invalid-target-rights` and
remain fail-closed; they are not promoted to `resolved`.

Virtual slots are reported as `receiver-required`, not falsely treated as
offline resolutions. A receiver is needed to read a vtable slot; this audit
does not dereference heap state or execute a route. Any unresolved, ambiguous,
malformed, or out-of-bounds route must deny an existing runtime admission gate.

The report records the executable hash before and after scanning, section RVAs,
the pinned source commit/version and IR hash, a source-facts digest, and the
audit-tool hash. Signature resolution is not independent ABI/layout proof: the
pinned FFXIVClientStructs source and compiled metadata remain authoritative.
Static read spans are metadata distinctions, not runtime reads; this includes
the canonical 96-byte `MacroDecoder` and `Tm36` records and does not turn either
one into a clock-only profile gate.

Unit tests use synthetic PE bytes only:

```text
python3 -m unittest tools/ffxiv-api-validation/test_inspect_build.py
```
