#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
HERE="$ROOT/scripts/ffxiv-api-fixtures"
TARGET=""
CANDIDATE=""

usage() { echo "usage: $0 --candidate PATH --target-dir PATH" >&2; exit 2; }
while (($#)); do
  case "$1" in
    --candidate) (($# >= 2)) || usage; CANDIDATE="$2"; shift 2 ;;
    --target-dir) (($# >= 2)) || usage; TARGET="$2"; shift 2 ;;
    *) usage ;;
  esac
done
[[ -n "$CANDIDATE" && -n "$TARGET" ]] || usage
[[ -f "$CANDIDATE/Cargo.toml" ]] || { echo "candidate Cargo.toml missing: $CANDIDATE" >&2; exit 1; }
[[ -f "$CANDIDATE/src/native/client/game/control/emote_controller_members/emote_controller.rs" ]] || { echo "EmoteDetails candidate missing" >&2; exit 1; }
[[ -f "$CANDIDATE/src/native/interop/framework/global_system.rs" ]] || { echo "formatted-v3 framework candidate missing" >&2; exit 1; }
candidate_hash() {
  find "$1" -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum
}
FROZEN_CANDIDATE_SHA="$(candidate_hash "$CANDIDATE")"

mkdir -p "$TARGET"
rm -rf "$TARGET/harness" "$TARGET/mutation-candidate" "$TARGET/mutation-harness"

write_harness() {
  local dir="$1" candidate="$2"
  mkdir -p "$dir/src" "$dir/tests"
  cp "$HERE/copy_views.rs" "$dir/tests/copy_views.rs"
  printf '%s\n' \
    '[package]' \
    'name = "andromeda-copy-view-evidence"' \
    'version = "0.0.0"' \
    'edition = "2024"' \
    '[dependencies.andromeda-ffxiv-generated-candidate]' \
    "path = \"$candidate\"" \
    '[workspace]' > "$dir/Cargo.toml"
}

HARNESS="$TARGET/harness"
write_harness "$HARNESS" "$CANDIDATE"
export CARGO_TARGET_DIR="$TARGET/cargo-target"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="wine"
mkdir -p "$TARGET/logs"

GNU_LOG="$TARGET/logs/copy-view-gnu-test.log"
MSVC_LOG="$TARGET/logs/copy-view-msvc-check.log"
MUTATION_LOG="$TARGET/logs/copy-view-mutation-regression.log"

# Break only a copied candidate's Icon setter. The focused test must fail,
# proving it exercises writes rather than merely compiling source strings.
MUTATION="$TARGET/mutation-candidate"
mkdir -p "$MUTATION"
(cd "$CANDIDATE" && tar --exclude='./target' -cf - .) | (cd "$MUTATION" && tar -xf -)
python3 - "$MUTATION/src/native/client/game/control/emote_controller_members/emote_controller.rs" <<'PY'
from pathlib import Path
import sys

path = Path(sys.argv[1])
text = path.read_text()
needle = "pub fn set_icon(&mut self, value: u32) -> bool {"
start = text.index(needle)
end = text.index("\n  }\n", start)
body = text[start:end]
if "\n    true" not in body:
    raise SystemExit("setter body shape changed; mutation was not applied")
body = body.replace("\n    true", "\n    false", 1)
text = text[:start] + body + text[end:]
path.write_text(text)
PY
write_harness "$TARGET/mutation-harness" "$MUTATION"
set +e
cargo test --manifest-path "$TARGET/mutation-harness/Cargo.toml" --target x86_64-pc-windows-gnu --tests --offline >"$MUTATION_LOG" 2>&1
mutation_status=$?
set -e
if [[ "$mutation_status" -eq 0 ]]; then
  echo "mutation regression unexpectedly passed; setter test is not meaningful" >&2
  exit 1
fi

# Only after the deliberate regression has failed do we run the untouched
# current capture. This ordering makes the mutation evidence an actual
# fail-then-pass guard rather than a compile-only negative check.
cargo test --manifest-path "$HARNESS/Cargo.toml" --target x86_64-pc-windows-gnu --tests --offline >"$GNU_LOG" 2>&1
cargo check --manifest-path "$HARNESS/Cargo.toml" --target x86_64-pc-windows-msvc --tests --offline >"$MSVC_LOG" 2>&1
[[ "$FROZEN_CANDIDATE_SHA" == "$(candidate_hash "$CANDIDATE")" ]] || { echo "frozen candidate changed" >&2; exit 1; }

cat >"$TARGET/logs/copy-view-summary.log" <<EOF
candidate=$CANDIDATE
gnu_test=passed
msvc_check=passed
mutation_regression=failed_as_expected
frozen_candidate_unchanged=verified
EOF
echo "copy-view evidence passed: GNU/Wine runtime, MSVC check, and setter mutation regression"
