use andromeda_sdk::{
  CommandInvocation, Host, Id, Memory, Plugin, Result, Scan, Status, UiFrame, WindowOptions, export_plugin
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const STATUS_FAULT: i32 = -11;
const STATUS_NOT_FOUND: i32 = -8;

static RUST_OPEN_REQUESTED: AtomicBool = AtomicBool::new(false);
static RUST_OPEN_CALLBACKS: AtomicU64 = AtomicU64::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn andromeda_rust_command_observations() -> u64 {
  RUST_OPEN_CALLBACKS.load(Ordering::Acquire)
}

fn rust_open(_invocation: CommandInvocation<'_>) -> Result<()> {
  RUST_OPEN_CALLBACKS.fetch_add(1, Ordering::Relaxed);
  RUST_OPEN_REQUESTED.store(true, Ordering::Release);
  Ok(())
}

static RUST_OPEN_HANDLER: fn(CommandInvocation<'_>) -> Result<()> = rust_open;

fn diagnostic(host: &Host<'_>, message: String) {
  let _ = host.log(2, &message);
}

fn read_exact(host: &Host<'_>, memory: &Memory<'_>, address: u64, output: &mut [u8], operation: &str) -> Result<()> {
  match unsafe { memory.read(address, output) } {
    Ok(count) if count == output.len() as u64 => Ok(()),
    Ok(count) => {
      diagnostic(
        host,
        format!(
          "Rust SDK {operation} failed: status={STATUS_FAULT} count={count} expected={}",
          output.len()
        )
      );
      Err(Status(STATUS_FAULT))
    }
    Err(error) => {
      diagnostic(
        host,
        format!(
          "Rust SDK {operation} failed: status={} count={}",
          error.status().raw(),
          error.transferred().unwrap_or(0)
        )
      );
      Err(error.status())
    }
  }
}

fn write_exact(host: &Host<'_>, memory: &Memory<'_>, address: u64, input: &[u8], operation: &str) -> Result<()> {
  match unsafe { memory.write(address, input) } {
    Ok(count) if count == input.len() as u64 => Ok(()),
    Ok(count) => {
      diagnostic(
        host,
        format!(
          "Rust SDK {operation} failed: status={STATUS_FAULT} count={count} expected={}",
          input.len()
        )
      );
      Err(Status(STATUS_FAULT))
    }
    Err(error) => {
      diagnostic(
        host,
        format!(
          "Rust SDK {operation} failed: status={} count={}",
          error.status().raw(),
          error.transferred().unwrap_or(0)
        )
      );
      Err(error.status())
    }
  }
}

fn exercise_memory(host: &Host<'_>, memory: &Memory<'_>) -> Result<()> {
  let mut sentinel = [0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48];
  let original = sentinel;
  let address = sentinel.as_mut_ptr() as u64;
  let mut observed = [0u8; 8];
  read_exact(host, memory, address, &mut observed, "memory read")?;
  if observed != original {
    diagnostic(host, "Rust SDK memory read failed: sentinel mismatch".to_string());
    return Err(Status(STATUS_FAULT));
  }
  let mut changed = original;
  changed[0] ^= 0x5a;
  changed[7] ^= 0xa5;
  let probe = (|| {
    write_exact(host, memory, address, &changed, "memory write")?;
    read_exact(host, memory, address, &mut observed, "memory readback")?;
    if observed != changed {
      diagnostic(host, "Rust SDK memory readback failed: sentinel mismatch".to_string());
      return Err(Status(STATUS_FAULT));
    }
    Ok(())
  })();
  let restore = write_exact(host, memory, address, &original, "memory restore");
  if probe.is_err() {
    let _ = restore;
    return probe;
  }
  restore?;
  read_exact(host, memory, address, &mut observed, "memory restore read")?;
  if observed != original {
    diagnostic(host, "Rust SDK memory restore failed: sentinel mismatch".to_string());
    return Err(Status(STATUS_FAULT));
  }
  Ok(())
}

fn exercise_scan(host: &Host<'_>, memory: &Memory<'_>, scan: &Scan<'_>) -> Result<()> {
  let module = match scan.module_open("") {
    Ok(module) => module,
    Err(error) => {
      diagnostic(
        host,
        format!("Rust SDK module open failed: status={}", error.status().raw())
      );
      return Err(error.status());
    }
  };
  let mut dos_header = [0u8; 64];
  let result = (|| {
    read_exact(host, memory, module.base(), &mut dos_header, "module header read")?;
    if dos_header[..2] != *b"MZ" {
      diagnostic(
        host,
        format!(
          "Rust SDK module header MZ check failed: status={STATUS_FAULT} observed={:02x}{:02x}",
          dos_header[0], dos_header[1]
        )
      );
      return Err(Status(STATUS_FAULT));
    }
    let matches = match unsafe { scan.scan(&module, 0, 64, b"MZ", &[1, 1], 1) } {
      Ok(matches) => matches,
      Err(error) => {
        diagnostic(
          host,
          format!(
            "Rust SDK scan match failed: status={} count={}",
            error.status().raw(),
            error.observed().unwrap_or(0)
          )
        );
        return Err(error.status());
      }
    };
    if matches.len() == 1 && matches[0] == module.base() {
      Ok(())
    } else {
      diagnostic(
        host,
        format!(
          "Rust SDK scan match/count failed: status={STATUS_FAULT} count={} expected=1 base_match={}",
          matches.len(),
          matches.len() == 1 && matches[0] == module.base()
        )
      );
      Err(Status(STATUS_FAULT))
    }
  })();
  let close = module.close();
  if let Err(error) = &close {
    diagnostic(host, format!("Rust SDK module close failed: status={}", error.raw()));
  }
  result?;
  close
}

fn exercise_optional_common_services(host: &Host<'_>) -> Result<()> {
  let memory = match host.memory() {
    Ok(memory) => memory,
    Err(status) if status.raw() == STATUS_NOT_FOUND => return Ok(()),
    Err(status) => {
      diagnostic(
        host,
        format!("Rust SDK common.memory query failed: status={}", status.raw())
      );
      return Err(status);
    }
  };
  exercise_memory(host, &memory)?;
  let scan = match host.scan() {
    Ok(scan) => scan,
    Err(status) if status.raw() == STATUS_NOT_FOUND => return Ok(()),
    Err(status) => {
      diagnostic(
        host,
        format!("Rust SDK common.scan query failed: status={}", status.raw())
      );
      return Err(status);
    }
  };
  exercise_scan(host, &memory, &scan)
}

#[derive(Default)]
struct RustPlugin {
  enabled: bool,
  amount: f32,
  window_open: bool,
  launcher_open: bool,
  config_open: bool,
  closed_notice: bool
}

impl Plugin for RustPlugin {
  const HAS_MAIN_UI: bool = true;
  const HAS_CONFIG_UI: bool = true;

  fn start(&mut self, host: &Host<'_>) -> Result<()> {
    self.window_open = true;
    self.launcher_open = true;
    self.config_open = false;
    RUST_OPEN_REQUESTED.store(false, Ordering::Release);
    RUST_OPEN_CALLBACKS.store(0, Ordering::Relaxed);
    host.log(1, "Rust SDK plugin starting")?;
    exercise_optional_common_services(host)?;
    match host.commands() {
      Ok(commands) => {
        commands.register_static("rust-open", &RUST_OPEN_HANDLER)?;
      }
      Err(status) if status.raw() == STATUS_NOT_FOUND => {}
      Err(status) => return Err(status)
    }
    host.log(1, "Rust SDK plugin startup complete")?;
    Ok(())
  }

  fn frame(&mut self, ui: &mut UiFrame<'_>) -> Result<()> {
    if RUST_OPEN_REQUESTED.swap(false, Ordering::AcqRel) {
      self.window_open = true;
      self.closed_notice = false;
    }
    let enabled_id = Id::new(2).expect("constant widget ID is non-zero");
    let amount_id = Id::new(3).expect("constant widget ID is non-zero");
    let click_id = Id::new(1).expect("constant widget ID is non-zero");
    let panel_id = Id::new(100).expect("constant widget ID is non-zero");
    let launcher_id = Id::new(101).expect("constant widget ID is non-zero");
    let config_id = Id::new(102).expect("constant widget ID is non-zero");
    let enabled = &mut self.enabled;
    let amount = &mut self.amount;
    let main_open = &mut self.window_open;
    let launcher_open = &mut self.launcher_open;
    let config_open = &mut self.config_open;
    let closed_notice = &mut self.closed_notice;
    let was_open = *main_open;

    // This small launcher deliberately opts out of the close button while
    // retaining its title bar, so the plugin always has a practical way to
    // reopen the main window after the user clicks its standard X.
    ui.panel_with_options(
      launcher_id,
      "Andromeda Rust Controls",
      WindowOptions {
        no_close_button: true,
        no_title_bar: false
      },
      launcher_open,
      |scope| {
        if *closed_notice {
          scope.label("Main window closed — reopen it here.")?;
        } else {
          scope.label("Main window controls")?;
        }
        if scope.button(Id::new(5).expect("constant widget ID is non-zero"), "Open main window")? {
          *main_open = true;
          *closed_notice = false;
        }
        if scope.button(
          Id::new(6).expect("constant widget ID is non-zero"),
          "Open config window"
        )? {
          *config_open = true;
        }
        Ok(())
      }
    )?;

    ui.panel_with_options(
      config_id,
      "Andromeda Rust Configuration",
      WindowOptions::default(),
      config_open,
      |scope| scope.label("Configuration opened through ui.actions")
    )?;

    ui.panel_with_options(
      panel_id,
      "Andromeda Rust",
      WindowOptions::default(),
      main_open,
      |scope| {
        scope.label("Rust SDK plugin")?;
        if scope.button(click_id, "Click")? {
          *enabled = !*enabled;
        }
        scope.checkbox(enabled_id, "Enabled", enabled)?;
        scope.slider_f32(amount_id, "Amount", amount, 0.0, 1.0)
      }
    )?;
    if was_open && !*main_open {
      *closed_notice = true;
    }
    Ok(())
  }

  fn open_main_ui(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
    self.window_open = true;
    self.closed_notice = false;
    Ok(())
  }

  fn open_config_ui(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
    self.config_open = true;
    Ok(())
  }
}

export_plugin!(RustPlugin);
