#!/usr/bin/env python3
"""Build and stage the dependency-free native plugin.messages DLL fixtures.

This is deliberately a compiler/staging helper, not a test runner.  It uses
the already-installed Windows GNU compiler only and refuses to write outside
the ignored remaining-blockers evidence directory.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ALLOWED_ROOT = ROOT / "target" / "discordbridge-g2-implementation" / "remaining-blockers"
FIXTURE_ROOT = ROOT / "scripts" / "ffxiv-api-fixtures" / "plugin-messages"
PUBLISHER_ID = "andromeda.fixture.plugin_messages.publisher"
CONSUMER_ID = "andromeda.fixture.plugin_messages.consumer"


def sha(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument(
        "--compiler",
        default=os.environ.get("X86_64_W64_MINGW32_GCC", "x86_64-w64-mingw32-gcc"),
        help="cached x86_64 Windows GNU C compiler (default: x86_64-w64-mingw32-gcc)",
    )
    args = parser.parse_args()

    out = args.out.resolve()
    require(out.is_relative_to(ALLOWED_ROOT.resolve()), f"stage output must be under {ALLOWED_ROOT}")
    require(not out.exists(), f"stage output already exists; choose a fresh ignored directory: {out}")
    compiler = shutil.which(args.compiler)
    require(compiler is not None, f"cached compiler unavailable: {args.compiler}; no dependency fetch is permitted")
    require((FIXTURE_ROOT / "publisher.c").is_file(), "publisher fixture source missing")
    require((FIXTURE_ROOT / "consumer.c").is_file(), "consumer fixture source missing")

    out.mkdir(parents=True)
    include = ROOT / "andromeda-abi" / "include"
    common = [compiler, "-shared", "-O2", "-Wall", "-Wextra", "-Werror", "-static-libgcc", f"-I{include}"]
    commands: dict[str, list[str]] = {}
    for role in ("publisher", "consumer"):
        source = FIXTURE_ROOT / f"{role}.c"
        dll = out / f"{role}.dll"
        command = [*common, str(source), "-o", str(dll)]
        commands[role] = command
        subprocess.run(command, cwd=ROOT, check=True)

    manifests = {
        "publisher.json": {
            "id": PUBLISHER_ID,
            "binary": "publisher.dll",
            "abi_major": 1,
            "name": "plugin.messages publisher fixture",
            "required_interfaces": [],
        },
        "consumer.json": {
            "id": CONSUMER_ID,
            "binary": "consumer.dll",
            "abi_major": 1,
            "name": "plugin.messages consumer fixture",
            "required_interfaces": [],
        },
    }
    for filename, manifest in manifests.items():
        (out / filename).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

    windows_path = None
    winepath = shutil.which("winepath")
    if winepath:
        windows_path = subprocess.run(
            [winepath, "-w", str(out)], check=True, capture_output=True, text=True
        ).stdout.strip()

    files = [out / name for name in ("publisher.dll", "consumer.dll", "publisher.json", "consumer.json")]
    evidence = out.parent / f"{out.name}.fixture-evidence.json"
    evidence.write_text(
        json.dumps(
            {
                "status": "STAGED",
                "cwd": str(ROOT),
                "compiler": compiler,
                "commands": commands,
                "nativeStage": str(out),
                "wineStage": windows_path,
                "publisherId": PUBLISHER_ID,
                "consumerId": CONSUMER_ID,
                "sha256": {path.name: sha(path) for path in files},
                "offline": True,
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print(
        json.dumps(
            {"stage": str(out), "wineStage": windows_path, "evidence": str(evidence), "files": [path.name for path in files]},
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
