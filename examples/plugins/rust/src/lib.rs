use andromeda_sdk::{Host, Id, Memory, MemoryError, Plugin, Result, Scan, ScanError, Status, UiFrame, export_plugin};

const STATUS_FAULT: i32 = -11;
const STATUS_NOT_FOUND: i32 = -8;

fn read_exact(memory: &Memory<'_>, address: u64, output: &mut [u8]) -> Result<()> {
  let count = unsafe { memory.read(address, output).map_err(MemoryError::status)? };
  if count == output.len() as u64 {
    Ok(())
  } else {
    Err(Status(STATUS_FAULT))
  }
}

fn write_exact(memory: &Memory<'_>, address: u64, input: &[u8]) -> Result<()> {
  let count = unsafe { memory.write(address, input).map_err(MemoryError::status)? };
  if count == input.len() as u64 {
    Ok(())
  } else {
    Err(Status(STATUS_FAULT))
  }
}

fn exercise_memory(memory: &Memory<'_>) -> Result<()> {
  let mut sentinel = [0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48];
  let original = sentinel;
  let address = sentinel.as_mut_ptr() as u64;
  let mut observed = [0u8; 8];
  read_exact(memory, address, &mut observed)?;
  if observed != original {
    return Err(Status(STATUS_FAULT));
  }
  let mut changed = original;
  changed[0] ^= 0x5a;
  changed[7] ^= 0xa5;
  let probe = (|| {
    write_exact(memory, address, &changed)?;
    read_exact(memory, address, &mut observed)?;
    if observed != changed {
      return Err(Status(STATUS_FAULT));
    }
    Ok(())
  })();
  let restore = write_exact(memory, address, &original);
  if probe.is_err() {
    let _ = restore;
    return probe;
  }
  restore?;
  read_exact(memory, address, &mut observed)?;
  if observed != original {
    return Err(Status(STATUS_FAULT));
  }
  Ok(())
}

fn exercise_scan(memory: &Memory<'_>, scan: &Scan<'_>) -> Result<()> {
  let module = scan.module_open("").map_err(ScanError::status)?;
  let mut dos_header = [0u8; 64];
  let result = (|| {
    read_exact(memory, module.base(), &mut dos_header)?;
    if dos_header[..2] != *b"MZ" {
      return Err(Status(STATUS_FAULT));
    }
    let matches = unsafe {
      scan
        .scan(&module, 0, 64, b"MZ", &[1, 1], 1)
        .map_err(ScanError::status)?
    };
    if matches.len() == 1 && matches[0] == module.base() {
      Ok(())
    } else {
      Err(Status(STATUS_FAULT))
    }
  })();
  let close = module.close();
  result?;
  close
}

fn exercise_optional_common_services(host: &Host<'_>) -> Result<()> {
  let memory = match host.memory() {
    Ok(memory) => memory,
    Err(status) if status.raw() == STATUS_NOT_FOUND => return Ok(()),
    Err(status) => return Err(status)
  };
  exercise_memory(&memory)?;
  let scan = match host.scan() {
    Ok(scan) => scan,
    Err(status) if status.raw() == STATUS_NOT_FOUND => return Ok(()),
    Err(status) => return Err(status)
  };
  exercise_scan(&memory, &scan)
}

#[derive(Default)]
struct RustPlugin {
  enabled: bool,
  amount: f32
}

impl Plugin for RustPlugin {
  fn start(&mut self, host: &Host<'_>) -> Result<()> {
    host.log(1, "Rust SDK plugin started")?;
    exercise_optional_common_services(host)
  }

  fn frame(&mut self, ui: &mut UiFrame<'_>) -> Result<()> {
    let enabled_id = Id::new(2).expect("constant widget ID is non-zero");
    let amount_id = Id::new(3).expect("constant widget ID is non-zero");
    let click_id = Id::new(1).expect("constant widget ID is non-zero");
    let panel_id = Id::new(100).expect("constant widget ID is non-zero");
    let enabled = &mut self.enabled;
    let amount = &mut self.amount;
    ui.panel(panel_id, "Andromeda Rust", |scope| {
      scope.label("Rust SDK plugin")?;
      if scope.button(click_id, "Click")? {
        *enabled = !*enabled;
      }
      scope.checkbox(enabled_id, "Enabled", enabled)?;
      scope.slider_f32(amount_id, "Amount", amount, 0.0, 1.0)
    })
  }
}

export_plugin!(RustPlugin);
