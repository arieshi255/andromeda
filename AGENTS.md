# Andromeda agent notes

## Build and checks
- `rust-toolchain.toml` selects nightly. `.cargo/config.toml` targets `x86_64-pc-windows-gnu` even on Linux; a native Linux build is not the default or a substitute for Windows validation.
- Check the workspace with `cargo check --workspace`; narrow to a crate with e.g. `cargo check -p andromeda-entry`. Cross-checking still requires the Windows target and dependency build prerequisites; it does not validate DLL loading or hooks.
- Use `cargo fmt --all -- --check` for a non-writing format check. Nightly rustfmt settings include two-space indentation, no trailing commas, and 120-column width.
- MSVC is a separate explicit target (`--target x86_64-pc-windows-msvc`); its static-CRT flags and XWIN environment settings live in `.cargo/config.toml`, not in the default GNU target configuration.

## DLL execution boundaries
- `andromeda-entry/src/lib.rs` is the bootstrap DLL (`cdylib`); it loads the payload `andromeda.dll` and calls the exported `inject_andromeda_entrypoint`.
- `andromeda-lib` produces **`andromeda.dll`**, not `andromeda_lib.dll` (`[lib].name = "andromeda"`). Its entrypoint installs DX11 hooks; shared startup/config/API types live in `andromeda-common`.
- `andromeda-runner` is only a Windows DirectInput loading probe: it loads `dinput8.dll` and resolves `DirectInput8Create`. It does not automatically locate or stage Cargo's built DLLs.
- The bootstrap's `thread_main` loads config, applies patches, and loads the payload without an unconditional test panic; payload-load errors are logged and return a non-zero thread result.
- Bootstrap and payload must deploy matching `StartupConfig` ABI versions: startup strings are borrowed UTF-8 pointer/length spans copied by the payload during the entrypoint call.
- Config is outside the checkout: `dirs::config_dir()/Andromeda/andromeda_config.json`; logs are under `Andromeda/logs`. Payload lookup uses `Andromeda/loader/dev/andromeda.dll` when `devBuild` is true (the default), otherwise `Andromeda/loader/<latestVersion>/andromeda.dll`. See `andromeda-common/src/config/andromeda_config.rs`.
- `ensure_payload_loaded` serializes attempts and marks the payload loaded only after a successful export call; a loaded payload remains resident because it may own installed hooks.
