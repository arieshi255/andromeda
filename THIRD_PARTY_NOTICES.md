# Third-Party Notices

## Bundled Noto fonts

The host UI embeds Noto Sans 2.015 (Regular, Medium, Semibold) and Noto Sans CJK
2.004 (Regular collection), under the SIL Open Font License 1.1.

- Noto Sans: Copyright 2022 The Noto Project Authors
  (https://github.com/notofonts/latin-greek-cyrillic).
- Noto Sans CJK: © 2014-2021 Adobe (http://www.adobe.com/).
- Full licenses and asset provenance are included in
  [`andromeda-lib/src/ui/assets/fonts/`](andromeda-lib/src/ui/assets/fonts/README.md).
  Distributions of the payload must include these font copyright notices and
  both OFL license files.

## FFXIV reference data

This project uses the following third-party works as **sources of reference data** for the
FFXIV API. A read-only clone of FFXIVClientStructs is retained at
`.slim/clonedeps/repos/aers__FFXIVClientStructs` and recorded in `.slim/clonedeps.json`.
`andromeda-ffxiv-api` owns the native Rust declarations and derived layout data, with the MIT
notice below; it does not wholesale-vendor the upstream C# source. The gated adapter consumes
that API surface and does not own its declarations.

## FFXIVClientStructs

- **Project:** aers/FFXIVClientStructs — "Resources for reverse-engineering the FFXIV client's
  native classes."
- **URL:** <https://github.com/aers/FFXIVClientStructs>
- **Ref used:** `main` @ `cbc865fb8a24b434db4437daa565e024e4285f7b`
- **Pinned URL:** <https://github.com/aers/FFXIVClientStructs/tree/cbc865fb8a24b434db4437daa565e024e4285f7b>
- **License:** MIT

  **Full license text (verbatim from upstream `LICENSE`):**

  ```
  MIT License

  Copyright (c) 2021-2023 aers

  Permission is hereby granted, free of charge, to any person obtaining a copy
  of this software and associated documentation files (the "Software"), to deal
  in the Software without restriction, including without limitation the rights
  to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
  copies of the Software, and to permit persons to whom the Software is
  furnished to do so, subject to the following conditions:

  The above copyright notice and this permission notice shall be included in all
  copies or substantial portions of the Software.

  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
  IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
  FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
  AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
  OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
  SOFTWARE.
  ```

- **Derived material:** effective layout offsets, struct sizes, inheritance base offsets, and
  the `StaticAddress` / `MemberFunction` signature masks referenced by the FFXIV adapter are
  derived from this project. Any redistribution of derived offsets/data requires inclusion of the
  above MIT copyright and permission notice.

## Dalamud (pinned behavioral reference only — no source copied)

- **Project:** goatcorp/Dalamud — "FFXIV plugin development framework and API."
- **URL:** <https://github.com/goatcorp/Dalamud>
- **License:** AGPL-3.0 (referenced for behavior only; **no code is copied**).

- **Ref consulted:** `b4bc561275d30bcade7b172f21dc6a41c19f0d51`
- **Pinned URL:** <https://github.com/goatcorp/Dalamud/tree/b4bc561275d30bcade7b172f21dc6a41c19f0d51>

  `xivfixes.cpp` at that reference was consulted for historical behavior only.
  It uses `SymInitialize` and a global-import strategy; it is not the source of
  Andromeda's independently restored `SymFromAddr`, global `OpenProcess`, and
  main-image IAT policies. No Dalamud source was copied into this repository or
  distributed with it, and no PDB metadata edits were derived from it.

## Upstream data version

- `ida/data.yml` at the pinned FFXIVClientStructs commit declares
  `version: 2026.10.16.0000.0000`, the game-data build the recorded structs are validated
  against.

## Status note

The FFXIV adapter is **gated**: runtime reads are live-disabled until an exact verified binary
(module file with a reviewed golden SHA-256 and matching `ffxivgame.ver`) is supplied. No
binary identity is asserted by this project until then.
