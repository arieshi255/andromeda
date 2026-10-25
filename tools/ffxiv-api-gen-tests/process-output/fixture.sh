#!/usr/bin/env bash
set -euo pipefail

# Fill stderr past a normal pipe before stdout is written. The parent must drain
# both streams concurrently or the child blocks before it can close stdout.
dd if=/dev/zero bs=1048576 count=2 status=none | tr '\0' 'E' >&2
dd if=/dev/zero bs=1048576 count=2 status=none | tr '\0' 'O'
exit 23
