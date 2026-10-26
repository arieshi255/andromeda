#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
out=${DX11_ARMING_OUTPUT:-$root/target/early-launch-loader/dx11}
mkdir -p "$out"
run=$(mktemp -d -p "$out" run.XXXXXX)
log="$run/commands.log"

usage() {
  printf 'usage: %s [--unit|--fixture]\n' "$0" >&2
}

mode=${1:---unit}
case "$mode" in
  --unit|--fixture) ;;
  *) usage; exit 2 ;;
esac

command -v wine >/dev/null
command -v wineboot >/dev/null
command -v x86_64-w64-mingw32-gcc >/dev/null
rustup target list --installed | grep -Fx "$target" >/dev/null

printf 'DX11 arming validation mode=%s run=%s\n' "$mode" "$run" | tee "$log"
cargo test -p andromeda-lib --lib --no-run --target "$target" 2>&1 | tee -a "$log"
test_exe=$(find "$root/target/$target/debug/deps" -maxdepth 1 -type f -name 'andromeda-*.exe' -printf '%T@ %p\n' | sort -nr | head -n 1 | cut -d' ' -f2-)
test -s "$test_exe"

unit_prefix="$run/unit-wineprefix"
WINEPREFIX="$unit_prefix" WINEDEBUG=-all wineboot -u >>"$log" 2>&1
WINEPREFIX="$unit_prefix" WINEDEBUG=-all timeout --foreground 120s wine "$test_exe" \
  'discovery::tests' --nocapture 2>&1 | tee "$run/unit.log"

if [[ "$mode" == --unit ]]; then
  printf 'DX11 graphics production-plan/backend unit tests: PASS\n' | tee -a "$log"
  exit 0
fi

fixture="$run/fixture-build"
mkdir -p "$fixture"
x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror \
  -o "$fixture/dxgi.dll" "$root/andromeda-lib/tests/dx11-arming/graphics_stub.c"
x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror \
  -o "$fixture/d3d11.dll" "$root/andromeda-lib/tests/dx11-arming/graphics_stub.c"
x86_64-w64-mingw32-gcc -O2 -Wall -Wextra -Werror \
  -o "$fixture/controller.exe" "$root/andromeda-lib/tests/dx11-arming/controller.c"
cargo build -p andromeda-lib --target "$target" >>"$log" 2>&1
cp "$root/target/$target/debug/andromeda.dll" "$fixture/andromeda.dll"

make_stub_case() {
  local name=$1
  local define=${2:-}
  local case_dir="$run/$name"
  mkdir -p "$case_dir"
  if [[ -n "$define" ]]; then
    x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror "$define" \
      -o "$case_dir/dxgi.dll" "$root/andromeda-lib/tests/dx11-arming/graphics_stub.c"
  else
    cp "$fixture/dxgi.dll" "$case_dir/dxgi.dll"
  fi
  cp "$fixture/d3d11.dll" "$case_dir/d3d11.dll"
  cp "$fixture/controller.exe" "$case_dir/controller.exe"
  cp "$fixture/andromeda.dll" "$case_dir/andromeda.dll"
  printf '%s\n' "$case_dir"
}

run_case() {
  local name=$1
  local expected=$2
  local expect_armed=$3
  local second=${4:-}
  local case_dir
  case_dir=$(make_stub_case "$name" "${5:-}")
  local prefix="$run/$name-wineprefix"
  local appdata="$prefix/drive_c/users/$USER/AppData/Roaming"
  mkdir -p "$appdata/Andromeda"
  cat >"$appdata/Andromeda/andromeda_config.json" <<'JSON'
{
  "devBuild": true,
  "latestVersion": "fixture",
  "checkForUpdates": false,
  "plugins": [],
  "seenPlugins": [],
  "uiShortcut": "F12"
}
JSON
  WINEPREFIX="$prefix" WINEDEBUG=-all wineboot -u >"$case_dir/wineboot.log" 2>&1
  local appdata_win
  appdata_win=$(WINEPREFIX="$prefix" WINEDEBUG=-all winepath -w "$appdata")
  local status=0
  set +e
  (cd "$case_dir" && WINEPREFIX="$prefix" APPDATA="$appdata_win" WINEDEBUG=-all \
    SECOND_CALL="$second" timeout --foreground 120s wine ./controller.exe) >"$case_dir/controller.log" 2>&1
  status=$?
  set -e
  if [[ $status -ne $expected ]]; then
    cat "$case_dir/controller.log" >&2
    return 1
  fi
  grep -F 'DX11 retained application module dxgi.dll' "$case_dir/controller.log" >/dev/null
  grep -F 'DX11 retained application module d3d11.dll' "$case_dir/controller.log" >/dev/null
  test "$(grep -c 'DX11 retained application module dxgi.dll' "$case_dir/controller.log")" -eq 1
  test "$(grep -c 'DX11 retained application module d3d11.dll' "$case_dir/controller.log")" -eq 1
  grep -F "payload accepted=$([[ $expected -eq 0 ]] && echo 1 || echo 0)" "$case_dir/controller.log" >/dev/null
  if [[ $expect_armed == 5 ]]; then
    grep -F 'DX11 capture armed: 5 export hooks enabled' "$case_dir/controller.log" >/dev/null
    grep -F '[HOOK] hooked DXGICreateFactory called' "$case_dir/controller.log" >/dev/null
    grep -F '[HOOK] Hooked D3D11CreateDevice called' "$case_dir/controller.log" >/dev/null
    test "$(grep -c 'null_out=1' "$case_dir/controller.log")" -eq 5
  elif [[ $expect_armed == 4 ]]; then
    grep -F 'DX11 capture armed: 4 export hooks enabled' "$case_dir/controller.log" >/dev/null
    grep -F '[HOOK] hooked DXGICreateFactory called' "$case_dir/controller.log" >/dev/null
    grep -F '[HOOK] Hooked D3D11CreateDevice called' "$case_dir/controller.log" >/dev/null
    grep -F 'CreateDXGIFactory2 absent=1 optional=1' "$case_dir/controller.log" >/dev/null
  else
    ! grep -F 'DX11 capture armed:' "$case_dir/controller.log" >/dev/null
    grep -F 'payload second-accepted=0' "$case_dir/controller.log" >/dev/null
  fi
  cp "$case_dir/controller.log" "$out/$name.log"
}

run_case all 0 5
run_case optional-factory2-absent 0 4 '' -DOMIT_FACTORY2
run_case missing-required 4 0 1 -DOMIT_FACTORY1

printf 'DX11 MinHook app-local fixture cases: PASS\n' | tee -a "$log"
