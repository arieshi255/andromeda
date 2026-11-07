#!/usr/bin/env python3
"""Read-only exact-.text route and IDA-byte witness for recovered party lookups."""

import hashlib
import json
from pathlib import Path
import re
import sys

from verify_native_signature import EXPECTED_SHA256, parse_pe


def verify(image_path, source_path, evidence_path):
    data = image_path.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    if digest != EXPECTED_SHA256:
        raise ValueError("unexpected executable identity")
    image = parse_pe(data)
    text, = [section for section in image.sections if section.name == ".text"]
    if not text.executable or text.virtual_size > text.raw_size:
        raise ValueError("invalid .text extent")
    code = data[text.raw_offset:text.raw_offset + text.virtual_size]
    expected = {
        "GetMemberFromIndex": 0x1409DB0A0,
        "GetMemberFromEntityId": 0x1409DB050,
        "GetMemberFromCharaId": 0x1409DB150,
        "GetAllianceMemberFromIndex": 0x1409DB190,
    }
    functions = {
        int(record["ea"], 16): bytes.fromhex(record["bytes"])
        for record in json.loads(evidence_path.read_text())["functions"]
    }
    matches = re.findall(
        r'\[MemberFunction\("([0-9A-F ]+)"\)\]\s*'
        r'public partial PartyMember\* (\w+)\(', source_path.read_text()
    )
    patterns = {name: bytes.fromhex(pattern) for pattern, name in matches}
    if len(matches) != len(expected) or patterns.keys() != expected.keys():
        raise ValueError("unexpected party binding inventory")
    records = []
    for name, address in expected.items():
        pattern = patterns[name]
        offsets = []
        start = 0
        while (offset := code.find(pattern, start)) != -1:
            offsets.append(offset)
            start = offset + 1
        hits = [image.image_base + text.virtual_address + offset for offset in offsets]
        if hits != [address]:
            raise ValueError(f"{name}: expected unique {address:#x}, got {hits}")
        raw = functions[address]
        if code[offsets[0]:offsets[0] + len(raw)] != raw:
            raise ValueError(f"{name}: IDA bytes differ from exact executable")
        records.append({"name": name, "address": hex(address), "matches": 1,
                        "functionBytes": len(raw), "functionSha256": hashlib.sha256(raw).hexdigest()})
    return {
        "passed": True,
        "scope": "exact executable .text routing and IDA bytes; no game execution",
        "inputs": {str(path.resolve()): hashlib.sha256(path.read_bytes()).hexdigest()
                   for path in [image_path, source_path, evidence_path]},
        "bindings": records,
    }


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: verify-party-bindings.py IMAGE PartyPrefix.cs IDA_LOOKUPS.json")
    print(json.dumps(verify(*map(Path, sys.argv[1:])), indent=2))
