# Independent FFXIV coverage checks

`check.sh` runs the independent schema-2 inventory or delivery validator and
writes the console result under `/tmp/opencode/andromeda-full-ffxiv-api/validation`.
The pinned clone is an input only; no generated output is written there.

```text
scripts/ffxiv-api-coverage/check.sh inventory /tmp/.../ir.v2.json
scripts/ffxiv-api-coverage/check.sh delivery /tmp/.../ir.v2.json /tmp/.../delivery.json
```

Delivery coverage must contain separate `types` and `members` rows, the pinned
commit, exact `irSha256`, explicit native/CLR scope, and verified artifact and
evidence data. Reviewed CLR equivalences belong in
`tools/ffxiv-api-validation/scope-map.json`; generated origin is not an
infrastructure exemption.

The recovered Gate 3 artifact summary is
`recovered-candidate-audit.json`. It records source-required versus generated
counts, the 27 original-source rows requiring classification review, helper
mapping evidence gaps, exact input hashes, and the terminal status/warning
diagnosis for the existing GNU/native/MSVC logs.
