# Dalamud memory permissions and scanning

**Source reviewed:** [`goatcorp/Dalamud` at commit `a74096043b58d69b08af214ac724f3d42c3a238b`](https://github.com/goatcorp/Dalamud/tree/a74096043b58d69b08af214ac724f3d42c3a238b). This is a source review, not a measurement of a running FFXIV process.

## Findings

**Dalamud does change protection on some FFXIV image memory, but the reviewed patching paths restore the previous protection afterward.** For example, its boot code sets the game entrypoint region to `PAGE_EXECUTE_READWRITE` while writing replacement bytes. The shared `memory_tenderizer` saves each affected region’s prior protection and restores it when the operation ends ([entrypoint write](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/rewrite_entrypoint.cpp#L113-L126), [protection helper](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/utils.cpp#L436-L500)). Import-table and other patching paths likewise make their targets writable for the write ([import hook](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/hooks.h#L72-L80), [`.text` restoration](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/xivfixes.cpp#L78-L102)).

The bundled SafetyHook implementation can temporarily use `PAGE_READWRITE` on a hook target—thus temporarily removing execute permission—or `PAGE_EXECUTE_READWRITE` in specified cases. It then restores the saved protection ([SafetyHook protection changes](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/lib/safetyhook/safetyhook.cpp#L1408-L1448)). Separately allocated trampolines and thunks can remain executable; **those allocations are not FFXIV image sections**.

## What scanning reads

| Path | Search range | Filters by current page readability? | Changes protection to scan? |
|---|---|---:|---:|
| Managed `SigScanner.ScanText` | PE `.text` section | No | No |
| Managed `SigScanner.ScanData` | PE `.data` section | No | No |
| Managed `SigScanner.ScanModule` | Entire loaded module range (`ModuleMemorySize`) | No | No |
| Native boot `signature_finder` | Caller-supplied range, commonly a named `.text` section | No | No |

The managed ranges come from PE section offsets and sizes, not a `VirtualQuery` walk. Its byte matcher reads the chosen range directly ([scan methods](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Game/SigScanner.cs#L212-L297), [section setup](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Game/SigScanner.cs#L467-L512), [matcher](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Game/SigScanner.cs#L424-L442)). Consequently, **`ScanModule` is a whole-module scan, not a scan that skips unreadable pages**. An optional copy mode first copies the module into private memory for scanning; it does not change the selected search range ([copy setup](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Game/SigScanner.cs#L514-L525)).

The native finder similarly searches supplied spans; a caller can supply a named PE section rather than the whole image ([range selection](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/utils.cpp#L288-L296), [matching](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/utils.cpp#L411-L438)). Other, unrelated Dalamud memory-inspection code does query region state or protection; that does not make the signature scanners protection-filtered.

## Which path hooks use

**The provided signature-to-hook paths search `.text`, not the whole module.** Plugin-facing `HookFromSignature` calls `ScanText` and passes its result to `HookFromAddress` ([implementation](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Hooking/Internal/GameInteropProviderPluginScoped.cs#L69-L96)). Attribute-based hook resolution uses `TryScanText`; its `StaticAddress` mode also starts from a `.text` signature ([dispatch](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Utility/Signatures/SignatureHelper.cs#L81-L84), [hook creation](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud/Utility/Signatures/SignatureHelper.cs#L194-L197)). Native boot-time direct hooks use their separate finder on `.text` before installing a hook ([example](https://github.com/goatcorp/Dalamud/blob/a74096043b58d69b08af214ac724f3d42c3a238b/Dalamud.Boot/xivfixes.cpp#L490-L532)).

A hook created from an **already known address** performs no signature scan through that API. Likewise, a plugin can call `ScanModule` or `ScanData` itself; the claim above concerns Dalamud’s provided signature-to-hook paths.

**Conclusion:** Scanning does not itself change page permissions. Dalamud offers a whole-module scan, but its built-in signature-based hook paths use PE `.text` ranges without checking each page’s current protection. Permission changes occur later, when a hook or other patch is written, and the reviewed paths restore the original game-image protection afterward.
