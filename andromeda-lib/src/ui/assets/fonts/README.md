# Bundled UI fonts

These unmodified fonts are embedded in the payload. Runtime font discovery,
downloads, and host-installed language packs are not required.

## Typography and coverage

- Noto Sans Regular (400): body text and small labels.
- Noto Sans Medium (500): standard buttons.
- Noto Sans Semibold (600): headings and emphasized labels.
- Noto Sans CJK Regular: fallback for Japanese, Chinese, and Korean, in all
  three host weights and the default proportional/monospace families.
- Host and plugin UI share Noto typography, including explicitly proportional
  text. egui's existing symbol/emoji fallbacks and the monospace primary font
  are preserved.

The Latin fonts cover Latin (including Vietnamese), Greek, and Cyrillic.
The CJK collection is kept whole (approximately 19.5 MB), without UI-string
subsetting, so dynamic plugin names, user input, and logs can use its coverage.
All weights use the regular CJK fallback. Collection face 0 uses Japanese Han
forms and covers kana, Han, and Hangul; locale-specific SC/TC/HK/KR Han forms
are not automatically selected. Language-aware face selection belongs to future
localization work.

This is glyph coverage, not a claim of complete localization or all-Unicode
support. Arabic/Indic shaping, bidirectional layout, locale-specific line
breaking, and OS IME behavior require separate work and validation with the
pinned egui 0.32 renderer. The input test injects committed Unicode text; it
does not exercise a native IME.

## Provenance and licenses

### Noto Sans 2.015

Copyright 2022 The Noto Project Authors
(https://github.com/notofonts/latin-greek-cyrillic).

License: [SIL Open Font License 1.1](OFL-NotoSans.txt).

Regular and Medium were copied from `/usr/share/fonts/noto/`. Their bytes were
verified against `NotoSans/hinted/ttf/` in the upstream release archive. Semibold
and the license were imported from that archive:

https://github.com/notofonts/latin-greek-cyrillic/releases/download/NotoSans-v2.015/NotoSans-v2.015.zip

### Noto Sans CJK 2.004

© 2014-2021 Adobe (http://www.adobe.com/).

License: [SIL Open Font License 1.1](OFL-NotoSansCJK.txt).

`NotoSansCJK-Regular.ttc` was copied from `/usr/share/fonts/noto-cjk/`;
the license came from `/usr/share/licenses/noto-fonts-cjk/LICENSE`.
Upstream: https://github.com/notofonts/noto-cjk/tree/Sans2.004

### SHA-256

```text
478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823  NotoSans-Regular.ttf
635d93d1131d791f2576de90b3bb0f7cdf61929906e8420a61b5f7f8e76420bb  NotoSans-Medium.ttf
a4e91fd530ac2b4ef5367240144ff37d7d65d66cf76f2e9a2187b93c676f92d0  NotoSans-SemiBold.ttf
b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a  NotoSansCJK-Regular.ttc
```
