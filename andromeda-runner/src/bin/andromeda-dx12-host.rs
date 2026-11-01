#[cfg(windows)]
#[path = "../dx12_host.rs"]
mod dx12_host;

#[cfg(windows)]
fn main() {
  if std::env::args_os().any(|arg| arg == "--diagnostic-self-test") {
    if let Err(error) = dx12_host::diagnostic_self_test() {
      eprintln!("DX12_DIAGNOSTIC_SELF_TEST status=FAIL error={error}");
      std::process::exit(1);
    }
    return;
  }
  if std::env::args_os().any(|arg| arg == "--window-self-test") {
    if let Err(error) = dx12_host::window_self_test() {
      eprintln!("DX12_WINDOW_PREFLIGHT status=FAIL error={error}");
      std::process::exit(1);
    }
    return;
  }
  if std::env::args_os().any(|arg| arg == "--ownership-self-test") {
    if let Err(error) = dx12_host::ownership_self_test() {
      eprintln!("DX12_OWNERSHIP_TEST status=FAIL error={error}");
      std::process::exit(1);
    }
    return;
  }
  if std::env::args_os().any(|arg| arg == "--print-config-root") {
    if let Err(error) = dx12_host::print_config_root() {
      eprintln!("DX12_CONFIG_ROOT status=FAIL error={error}");
      std::process::exit(1);
    }
    return;
  }
  if let Err(error) = dx12_host::run(std::env::args_os()) {
    eprintln!("DX12_FIXTURE status=FAIL error={error}");
    std::process::exit(1);
  }
}

#[cfg(not(windows))]
fn main() {
  eprintln!("andromeda-dx12-host is Windows-only");
  std::process::exit(1);
}
