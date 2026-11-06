#!/usr/bin/env python3
"""Supervise the full generated Windows test-target check and retain evidence."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import time


def check(manifest: Path, target_dir: Path, output: Path, deadline: float, timings: bool = False) -> dict:
    manifest = manifest.resolve(strict=True)
    output.mkdir(parents=True, exist_ok=False)
    environment = os.environ.copy()
    environment.update(CARGO_INCREMENTAL="0", CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(target_dir.resolve()))
    if timings:
        if "CARGO_ENCODED_RUSTFLAGS" in environment:
            flags = environment["CARGO_ENCODED_RUSTFLAGS"]
            environment["CARGO_ENCODED_RUSTFLAGS"] = flags + ("\x1f" if flags else "") + "-Ztime-passes"
        else:
            environment["RUSTFLAGS"] = (environment.get("RUSTFLAGS", "") + " -Ztime-passes").strip()
    command = ["cargo", "check", "--manifest-path", str(manifest), "--tests", "--target",
               "x86_64-pc-windows-gnu", "--offline", "--locked", "--message-format=json"]
    record = {
        "command": command, "cwd": str(Path.cwd()), "deadlineSeconds": deadline,
        "environment": {key: environment.get(key, "") for key in
                        ("PATH", "CARGO_INCREMENTAL", "CARGO_NET_OFFLINE", "CARGO_TARGET_DIR",
                         "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTUP_TOOLCHAIN")},
        "manifestSha256": hashlib.sha256(manifest.read_bytes()).hexdigest(),
    }
    sources = sorted(manifest.parent.rglob("*.rs"))
    record["sourceHashes"] = {str(p.relative_to(manifest.parent)): hashlib.sha256(p.read_bytes()).hexdigest()
                              for p in sources}
    (output / "invocation.json").write_text(json.dumps(record, indent=2) + "\n")
    started = time.monotonic()
    timed_out = False
    with (output / "cargo.stdout.jsonl").open("w") as stdout, (output / "cargo.stderr").open("w") as stderr:
        process = subprocess.Popen(command, env=environment, stdout=stdout, stderr=stderr, start_new_session=True)
        try:
            process.wait(timeout=deadline)
        except subprocess.TimeoutExpired:
            timed_out = True
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
    finished = []
    errors = []
    with (output / "cargo.stdout.jsonl").open() as stream:
        for line in stream:
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if message.get("reason") == "build-finished":
                finished.append(message.get("success"))
            if message.get("reason") == "compiler-message" and message["message"]["level"] == "error":
                errors.append(message["message"]["message"])
    unchanged = all(p.exists() and hashlib.sha256(p.read_bytes()).hexdigest() ==
                    record["sourceHashes"][str(p.relative_to(manifest.parent))] for p in sources)
    result = {"exit": process.returncode, "timedOut": timed_out, "elapsedSeconds": time.monotonic() - started,
              "buildFinished": finished, "errors": errors, "sourcesUnchanged": unchanged,
              "passed": not timed_out and process.returncode == 0 and finished == [True] and unchanged}
    (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--target-dir", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--deadline", default=600, type=float)
    parser.add_argument("--timings", action="store_true", help="Append nightly -Ztime-passes; retain existing flags")
    args = parser.parse_args()
    if args.deadline <= 0:
        parser.error("--deadline must be positive")
    result = check(args.manifest, args.target_dir, args.output, args.deadline, args.timings)
    print(json.dumps(result, indent=2))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
