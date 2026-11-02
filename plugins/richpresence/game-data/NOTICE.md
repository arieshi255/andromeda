# Notice

This standalone crate is licensed under **AGPL-3.0-or-later**.

It uses the `physis` 0.7.1 crate, which is licensed under GPL-3.0-or-later and
copyright 2023 Joshua Goins. `physis` is used as an unmodified dependency for
read-only EXH/EXD decoding.

The selected column-layout manifest in `src/lib.rs` is derived from
`xivdev/EXDSchema` commit `e773c41a90aed788cf4c1c48469fa85618ef01fb` using
the pinned `NotAdam/Lumina.Excel` generator commit
`f79754d7659243cbc2b2a0d9ec55c66319aa42a9`. The manifest is deliberately
narrow: fields without a reviewed physical column mapping are not read.
