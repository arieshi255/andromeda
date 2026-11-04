# Generated sheet schema provenance

This directory is metadata only. It is generated from the read-only pinned source `/tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets`; no installed game files are read.

* Canonical input manifest SHA-256: `f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f` (816 files)
* Sheets: 808; flattened descriptors: 21175
* Canonical descriptor digest: `7d585dec51ac1a6a4109a79cdfd14ffcffe200a314a5c205840d64191f8d2dd7`
* Grammar: literal row.field conversions, nested Type::populate, and literal read_array count/stride.
* Primitive families preserve exact generated conversion widths: I8, I16, I32, I64, U8, U16, U32, U64, F32, String, and Bool; packed-bool compatibility is a later reader concern.
* Physical ordinals are checked for dense zero-based coverage per sheet; unsupported or ambiguous input aborts generation.
