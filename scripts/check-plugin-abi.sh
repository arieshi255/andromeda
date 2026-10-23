#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
HEADER="$ROOT/andromeda-abi/include"
FFXIV_HEADER="$ROOT/andromeda-ffxiv-api/include"
OUT="${ABI_PROBE_OUT:-$ROOT/target/plugin-abi-probes}"
mkdir -p "$OUT"

run_logged() {
  local log_file=$1
  shift
  if ! "$@" >"$log_file" 2>&1; then
    cat "$log_file" >&2
    return 1
  fi
}

new_stage_dir() {
  local parent=${1:-/tmp/opencode}
  mkdir -p "$parent"
  mktemp -d -p "$parent" "andromeda-plugin-stage.XXXXXX"
}

declare -a COMPILERS=()
add_compiler() {
  local compiler=$1
  local name
  name=$(basename "$compiler")
  local existing
  for existing in "${COMPILERS[@]}"; do
    if [[ "$existing" == "$compiler" ]]; then
      return
    fi
  done
  COMPILERS+=("$compiler")
}

add_compiler "${CC:-cc}"
command -v gcc >/dev/null 2>&1 && add_compiler gcc
command -v clang >/dev/null 2>&1 && add_compiler clang
command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 && add_compiler x86_64-w64-mingw32-gcc

for compiler in "${COMPILERS[@]}"; do
  name=$(basename "$compiler")
  layout_output="$OUT/layout-$name"
  [[ "$name" == *mingw* ]] && layout_output+=".exe"
  echo "checking C11 layout with $compiler"
  "$compiler" -std=c11 -Wall -Wextra -Werror -I"$HEADER" -I"$FFXIV_HEADER" \
    "$ROOT/examples/plugins/c/layout_probe.c" -o "$layout_output"

  echo "building independent C plugin with $compiler"
  case "$name" in
    *mingw*)
       "$compiler" -std=c11 -Wall -Wextra -Werror -shared -I"$HEADER" -I"$FFXIV_HEADER" \
        "$ROOT/examples/plugins/c/plugin.c" -o "$OUT/plugin-$name.dll"
      ;;
    *)
       "$compiler" -std=c11 -Wall -Wextra -Werror -fPIC -shared -I"$HEADER" -I"$FFXIV_HEADER" \
        "$ROOT/examples/plugins/c/plugin.c" -o "$OUT/plugin-$name.so"
      ;;
  esac
done

if command -v c++ >/dev/null 2>&1; then
  echo "checking C++17 linkage compatibility with c++"
  c++ -std=c++17 -Wall -Wextra -Werror -I"$HEADER" -I"$FFXIV_HEADER" \
    "$ROOT/examples/plugins/c/cpp_probe.cpp" -o "$OUT/layout-cpp"
fi

native_cc="${CC:-cc}"
native_machine=$("$native_cc" -dumpmachine 2>/dev/null || true)
if [[ "$native_machine" != *mingw* && "$native_machine" != *windows* ]]; then
  for compiler in "${COMPILERS[@]}"; do
    name=$(basename "$compiler")
    [[ "$name" == *mingw* ]] && continue
    echo "running native C layout probe with $compiler"
    "$OUT/layout-$name"
  done
  if [[ -x "$OUT/layout-cpp" ]]; then
    echo "running native C++ layout probe"
    "$OUT/layout-cpp"
  fi
fi
if [[ "$native_machine" != *mingw* && "$native_machine" != *windows* ]]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo not found; skipped native Rust SDK and cross-language harness"
  else
    rust_target="${ABI_RUST_TARGET:-x86_64-unknown-linux-gnu}"
    run_logged "$OUT/andromeda-sdk-test.log" cargo test --manifest-path "$ROOT/Cargo.toml" -p andromeda-sdk --target "$rust_target"
    run_logged "$OUT/rust-plugin-build.log" cargo build --manifest-path "$ROOT/Cargo.toml" -p andromeda-rust-plugin-example --target "$rust_target" --release

    harness="$OUT/plugin-host-harness"
    link_flags=()
    if [[ "$native_machine" == *linux* ]]; then
      link_flags=(-ldl)
    fi
    "$native_cc" -std=c11 -Wall -Wextra -Werror -I"$HEADER" -I"$FFXIV_HEADER" \
      "$ROOT/examples/plugins/c/host_harness.c" -o "$harness" "${link_flags[@]}"
    rust_plugin="$ROOT/target/$rust_target/release/libandromeda_rust_plugin_example.so"
    "$harness" "$OUT/plugin-$(basename "$native_cc").so" "$rust_plugin"
  fi
else
  echo "native target is Windows; skipped native shared-library cross-language run"
fi

win_compiler=x86_64-w64-mingw32-gcc
win_target=x86_64-pc-windows-gnu
if command -v "$win_compiler" >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1 && \
  rustup target list --installed 2>/dev/null | grep -qx "$win_target"; then
  run_logged "$OUT/rust-plugin-win-build.log" cargo build --manifest-path "$ROOT/Cargo.toml" \
    -p andromeda-rust-plugin-example --target "$win_target" --release

  win_harness="$OUT/plugin-host-harness.exe"
  "$win_compiler" -std=c11 -Wall -Wextra -Werror -I"$HEADER" -I"$FFXIV_HEADER" \
    "$ROOT/examples/plugins/c/host_harness.c" -o "$win_harness"
  win_c_plugin="$OUT/plugin-$win_compiler.dll"
  win_rust_plugin="$ROOT/target/$win_target/release/andromeda_rust_plugin_example.dll"
  if command -v "${WINE:-wine}" >/dev/null 2>&1; then
    wine_cmd="${WINE:-wine}"
    wine_prefix="${WINEPREFIX:-$HOME/.wine}"
    win_harness_path=$(WINEPREFIX="$wine_prefix" winepath -w "$win_harness")
    win_c_plugin_path=$(WINEPREFIX="$wine_prefix" winepath -w "$win_c_plugin")
    win_rust_plugin_path=$(WINEPREFIX="$wine_prefix" winepath -w "$win_rust_plugin")
    win_layout_path=$(WINEPREFIX="$wine_prefix" winepath -w "$OUT/layout-$win_compiler.exe")
    echo "running MinGW C layout probe under Wine"
    WINEDEBUG=-all WINEPREFIX="$wine_prefix" "$wine_cmd" "$win_layout_path"
    echo "running Windows GNU C/Rust plugin harness under Wine"
    WINEDEBUG=-all WINEPREFIX="$wine_prefix" "$wine_cmd" "$win_harness_path" "$win_c_plugin_path" "$win_rust_plugin_path"

    manager_stage=$(new_stage_dir "${ABI_MANAGER_STAGE:-/tmp/opencode}")
    cp "$ROOT/examples/plugins/c/plugin.json" "$manager_stage/c.json"
    cp "$ROOT/examples/plugins/rust/plugin.json" "$manager_stage/rust.json"
    cp "$win_c_plugin" "$manager_stage/andromeda_c_plugin.dll"
    cp "$win_rust_plugin" "$manager_stage/andromeda_rust_plugin_example.dll"

    echo "building Windows GNU plugin manager test binary"
    manager_test_log="$OUT/andromeda-lib-test-build.jsonl"
    run_logged "$manager_test_log" cargo test --manifest-path "$ROOT/Cargo.toml" -p andromeda-lib \
      --target "$win_target" --lib --no-run --message-format=json
    manager_test_binary=$(python3 - "$manager_test_log" <<'PY'
import json
import sys

for line in open(sys.argv[1], encoding="utf-8"):
    try:
        event = json.loads(line)
    except json.JSONDecodeError:
        continue
    target = event.get("target", {})
    profile = event.get("profile", {})
    if (event.get("reason") == "compiler-artifact" and event.get("executable") and
            target.get("name") == "andromeda" and profile.get("test")):
        print(event["executable"])
        break
PY
    )
    if [[ -z "$manager_test_binary" ]]; then
      echo "unable to locate the Windows plugin manager test binary" >&2
      exit 1
    fi
    manager_stage_path=$(WINEPREFIX="$wine_prefix" winepath -w "$manager_stage")
    manager_test_path=$(WINEPREFIX="$wine_prefix" winepath -w "$manager_test_binary")
    echo "running actual C/Rust DLL plugin manager integration under Wine"
    WINEDEBUG=-all WINEPREFIX="$wine_prefix" ANDROMEDA_TEST_PLUGIN_DIR="$manager_stage_path" \
      "$wine_cmd" "$manager_test_path" --exact plugins::loader::tests::staged_example_dlls_negotiate_through_real_egui_frames --nocapture
    WINEDEBUG=-all WINEPREFIX="$wine_prefix" "$wine_cmd" "$manager_test_path" \
      --exact plugins::loader::tests::common_tables_operate_on_real_process_memory_and_module_image --nocapture
  else
    echo "Wine not found; skipped Windows DLL behavioral harness"
  fi
else
  echo "MinGW or Windows GNU Rust target unavailable; skipped Windows DLL behavioral harness"
fi

echo "C ABI probes passed; artifacts are under $OUT"
