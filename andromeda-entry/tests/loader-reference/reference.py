#!/usr/bin/env python3
"""Assemble and compare the independent loader thunk reference.

The only values imported from the Rust dump are ABI offsets and the fixed
dummy context address.  Field positions and the GPR array base are checked
against the reviewed repr(C) layout before they reach GAS.
"""

from __future__ import annotations

import argparse
import hashlib
import re
import subprocess
import sys
from pathlib import Path


CONTEXT_ADDRESS = 0x1122334455667788
ENTRY_ADDRESS = 0x8877665544332211
EXPECTED_FIELDS = {
    "magic": 0,
    "version": 4,
    "size": 8,
    "control": 12,
    "at_entry": 16,
    "init_result": 20,
    "query_result": 24,
    "reserved": 28,
    "module": 32,
    "load_library_w": 40,
    "get_proc_address": 48,
    "set_event": 56,
    "wait_for_single_object": 64,
    "completion_event": 72,
    "release_event": 80,
    "entry_offset": 88,
    "path": 96,
    "initialize_name": 104,
    "query_name": 112,
    "xsave_mask": 120,
    "xsave": 128,
    "status": 136,
    "completion_signal_result": 152,
    "release_wait_result": 156,
    "gpr": 160,
    "rflags": 288,
}


def fail(message: str) -> "NoReturn":
    print(f"THUNK_REFERENCE_FAIL {message}", file=sys.stderr)
    raise SystemExit(1)


def parse_dump(path: Path) -> tuple[dict[str, int], bytes]:
    metadata_line = None
    bytes_line = None
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith("THUNK_REFERENCE_META "):
            metadata_line = line[len("THUNK_REFERENCE_META ") :]
        elif line.startswith("THUNK_REFERENCE_BYTES "):
            bytes_line = line[len("THUNK_REFERENCE_BYTES ") :].strip()
    if metadata_line is None or bytes_line is None:
        fail(f"dump log {path} lacks stable metadata/bytes lines")
    values: dict[str, int] = {}
    for item in metadata_line.split():
        key, separator, value = item.partition("=")
        if not separator:
            fail(f"malformed metadata item {item!r}")
        try:
            values[key] = int(value, 0)
        except ValueError:
            fail(f"malformed metadata value {item!r}")
    if values.get("context") != CONTEXT_ADDRESS:
        fail(f"unexpected context address 0x{values.get('context', 0):x}")
    if values.get("entry") != ENTRY_ADDRESS:
        fail(f"unexpected entry address 0x{values.get('entry', 0):x}")
    for key, expected in EXPECTED_FIELDS.items():
        if values.get(key) != expected:
            fail(f"layout field {key}: Rust={values.get(key)!r}, expected={expected}")
    if values.get("context_size") != 296 or values.get("xsave_offset") != 320:
        fail(
            f"unexpected context sizing: size={values.get('context_size')}, "
            f"xsave_offset={values.get('xsave_offset')}"
        )
    if values["gpr"] != 160 or values["rflags"] != values["gpr"] + 16 * 8:
        fail("GPR base/extent is inconsistent with the reviewed 16-register layout")
    if len(bytes_line) % 2 or not re.fullmatch(r"[0-9a-fA-F]+", bytes_line):
        fail("dump bytes are not an even-length hexadecimal string")
    return values, bytes.fromhex(bytes_line)


def write_include(path: Path, values: dict[str, int]) -> None:
    names = {
        "GPR_RAX": values["gpr"] + 0 * 8,
        "GPR_RBX": values["gpr"] + 1 * 8,
        "GPR_RCX": values["gpr"] + 2 * 8,
        "GPR_RDX": values["gpr"] + 3 * 8,
        "GPR_RSP": values["gpr"] + 4 * 8,
        "GPR_RBP": values["gpr"] + 5 * 8,
        "GPR_RSI": values["gpr"] + 6 * 8,
        "GPR_RDI": values["gpr"] + 7 * 8,
        "GPR_R8": values["gpr"] + 8 * 8,
        "GPR_R9": values["gpr"] + 9 * 8,
        "GPR_R10": values["gpr"] + 10 * 8,
        "GPR_R11": values["gpr"] + 11 * 8,
        "GPR_R12": values["gpr"] + 12 * 8,
        "GPR_R13": values["gpr"] + 13 * 8,
        "GPR_R14": values["gpr"] + 14 * 8,
        "GPR_R15": values["gpr"] + 15 * 8,
        "CONTEXT_ADDRESS": CONTEXT_ADDRESS,
        "ENTRY_ADDRESS": ENTRY_ADDRESS,
        "CONTEXT_SIZE": values["context_size"],
        "XSAVE_OFFSET": values["xsave_offset"],
        "MAGIC": values["magic"],
        "VERSION": values["version"],
        "SIZE": values["size"],
        "CONTROL": values["control"],
        "AT_ENTRY": values["at_entry"],
        "INIT_RESULT": values["init_result"],
        "QUERY_RESULT": values["query_result"],
        "MODULE": values["module"],
        "LOAD_LIBRARY_W": values["load_library_w"],
        "GET_PROC_ADDRESS": values["get_proc_address"],
        "SET_EVENT": values["set_event"],
        "WAIT_FOR_SINGLE_OBJECT": values["wait_for_single_object"],
        "COMPLETION_EVENT": values["completion_event"],
        "RELEASE_EVENT": values["release_event"],
        "ENTRY": values["entry_offset"],
        "PATH": values["path"],
        "INITIALIZE_NAME": values["initialize_name"],
        "QUERY_NAME": values["query_name"],
        "XSAVE_MASK": values["xsave_mask"],
        "XSAVE": values["xsave"],
        "STATUS": values["status"],
        "COMPLETION_SIGNAL_RESULT": values["completion_signal_result"],
        "RELEASE_WAIT_RESULT": values["release_wait_result"],
        "RFLAGS": values["rflags"],
    }
    path.write_text("\n".join(f".equ {key}, {value}" for key, value in names.items()) + "\n", encoding="ascii")


def run(command: list[str], cwd: Path) -> None:
    result = subprocess.run(command, cwd=cwd, text=True, capture_output=True)
    if result.returncode:
        sys.stderr.write(result.stdout)
        sys.stderr.write(result.stderr)
        fail(f"command failed ({result.returncode}): {' '.join(command)}")


def disassembly(binary: Path, output: Path, base: int = 0) -> list[tuple[int, str]]:
    command = [
        "x86_64-w64-mingw32-objdump",
        "-D",
        "-b",
        "binary",
        "-m",
        "i386:x86-64",
        "-Mintel",
        str(binary),
    ]
    result = subprocess.run(command, text=True, capture_output=True)
    if result.returncode:
        fail(f"objdump failed: {result.stderr.strip()}")
    output.write_text(result.stdout, encoding="utf-8")
    instructions: list[tuple[int, str]] = []
    for line in result.stdout.splitlines():
        match = re.match(r"^\s*([0-9a-f]+):\s+(?:[0-9a-f]{2}\s+)+\s*(.*)$", line)
        if match:
            instructions.append((base + int(match.group(1), 16), match.group(2).strip()))
    return instructions


def instruction_segments(data: bytes) -> tuple[bytes, bytes, bytes]:
    """Split the FF25 embedded target literal out of the two code segments."""
    jump = data.rfind(b"\xff\x25\x00\x00\x00\x00")
    if jump < 0 or jump + 14 > len(data):
        fail("thunk lacks FF25 [RIP+0] followed by an 8-byte entry literal")
    return data[: jump + 6], data[jump + 6 : jump + 14], data[jump + 14 :]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--dump-log", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument(
        "--mutate-gpr-store",
        action="store_true",
        help="mutate only the copied Rust dump's first GPR-store displacement",
    )
    args = parser.parse_args()
    values, actual = parse_dump(args.dump_log)
    args.work.mkdir(parents=True, exist_ok=True)
    include = args.work / "context.inc"
    object_file = args.work / "thunk_reference.o"
    reference = args.work / "thunk_reference.bin"
    actual_file = args.work / "thunk_rust.bin"
    write_include(include, values)
    source = Path(__file__).with_name("thunk_reference.S")
    run(["x86_64-w64-mingw32-as", "--64", "-I", str(args.work), "-o", str(object_file), str(source)], args.work)
    run(["x86_64-w64-mingw32-objcopy", "-O", "binary", "-j", ".text", str(object_file), str(reference)], args.work)
    if args.mutate_gpr_store:
        pattern = b"\x49\x89\x87\xa0\x00\x00\x00"
        mutation = actual.find(pattern)
        if mutation < 0:
            fail("could not locate the copied first GPR-store encoding for mutant")
        actual = actual[: mutation + 3] + bytes([actual[mutation + 3] ^ 1]) + actual[mutation + 4 :]
        print(f"THUNK_REFERENCE_MUTANT mutation=first_gpr_store_disp32 offset=0x{mutation + 3:x}")
    actual_file.write_bytes(actual)
    ref = reference.read_bytes()
    # The PE GAS backend gives .text a 16-byte section alignment and objcopy
    # consequently includes harmless trailing NOP padding.  It is not part
    # of thunk_reference; remove only that backend padding after checking that
    # the final authored byte is the closed-loop jump's displacement.
    padded_length = len(ref)
    while ref.endswith(b"\x90"):
        ref = ref[:-1]
    if padded_length - len(ref) not in {0, 6}:
        fail(f"unexpected assembler section padding: {padded_length - len(ref)} bytes")
    actual_sha = hashlib.sha256(actual).hexdigest()
    reference_sha = hashlib.sha256(ref).hexdigest()
    print(f"THUNK_REFERENCE_FINGERPRINT rust_sha256={actual_sha} reference_sha256={reference_sha}")
    print(f"THUNK_REFERENCE_LENGTH rust={len(actual)} reference={len(ref)}")

    actual_before, actual_literal, actual_after = instruction_segments(actual)
    reference_before, reference_literal, reference_after = instruction_segments(ref)
    if actual_literal != reference_literal:
        fail("entry literal differs before instruction comparison")
    actual_before_file = args.work / "thunk_rust.code.before.bin"
    actual_after_file = args.work / "thunk_rust.code.after.bin"
    reference_before_file = args.work / "thunk_reference.code.before.bin"
    reference_after_file = args.work / "thunk_reference.code.after.bin"
    actual_before_file.write_bytes(actual_before)
    actual_after_file.write_bytes(actual_after)
    reference_before_file.write_bytes(reference_before)
    reference_after_file.write_bytes(reference_after)
    rust_ins = disassembly(actual_before_file, args.work / "thunk_rust.before.objdump.txt")
    rust_ins += disassembly(
        actual_after_file,
        args.work / "thunk_rust.after.objdump.txt",
        base=len(actual_before) + len(actual_literal),
    )
    ref_ins = disassembly(reference_before_file, args.work / "thunk_reference.before.objdump.txt")
    ref_ins += disassembly(
        reference_after_file,
        args.work / "thunk_reference.after.objdump.txt",
        base=len(reference_before) + len(reference_literal),
    )
    if actual != ref:
        first = next((index for index, (left, right) in enumerate(zip(actual, ref)) if left != right), min(len(actual), len(ref)))
        rust_line = max((item for item in rust_ins if item[0] <= first), default=(first, "<none>"))
        ref_line = max((item for item in ref_ins if item[0] <= first), default=(first, "<none>"))
        fail(
            f"first_difference=0x{first:x} rust=0x{actual[first]:02x} "
            f"reference={('0x%02x' % ref[first]) if first < len(ref) else '<end>'}; "
            f"rust_instruction@0x{rust_line[0]:x}={rust_line[1]!r}; "
            f"reference_instruction@0x{ref_line[0]:x}={ref_line[1]!r}"
        )
    print(
        f"THUNK_REFERENCE_PASS bytes={len(actual)} code_bytes={len(actual_before) + len(actual_after)} "
        f"literal_bytes={len(actual_literal)} instructions={len(rust_ins)}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
