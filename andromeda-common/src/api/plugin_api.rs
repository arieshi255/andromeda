// impl FfxivApi_7_31 {
//   pub fn resolve() -> Option<Self> {
//     Some(Self {
//       get_player_hp: scan_pattern::<extern "C" fn(u32) -> i64>("48 89 5C 24 ?? 57 48 83 EC 20")?,
//       get_player_mana: scan_pattern::<extern "C" fn(u32) -> i32>("40 53 48 83 EC 20")?
//     })
//   }
// }
use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows::Win32::System::Memory::{
  MEM_COMMIT, MEM_IMAGE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS,
  PAGE_READONLY, PAGE_READWRITE, VIRTUAL_ALLOCATION_TYPE, VirtualQueryEx
};

use crate::api::{Game, GameVersion, ffxiv::FfxivApi7_31};

struct SigScanner {
  process_handle: HANDLE
}

impl SigScanner {
  fn new(handle: HANDLE) -> Self {
    Self { process_handle: handle }
  }

  /// Scan for a pattern and return a function pointer
  fn resolve<T>(&self, pattern: &str) -> Option<T> {
    let addr = self.scan(pattern);
    if addr.is_null() {
      None
    } else {
      Some(unsafe { std::mem::transmute_copy(&addr) })
    }
  }

  /// Scan process memory for a pattern using Win32 APIs
  fn scan(&self, pattern: &str) -> *const () {
    // Convert pattern string to bytes
    let pattern_bytes = self.parse_pattern(pattern);

    // Get the process memory regions and scan them
    match self.scan_memory_regions(&pattern_bytes) {
      Some(addr) => addr as *const (),
      None => std::ptr::null()
    }
  }

  /// Parse pattern string into bytes (e.g., "48 89 5C 24 ?? 57" -> [0x48, 0x89, 0x5C, 0x24, 0x00, 0x57])
  fn parse_pattern(&self, pattern: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let parts: Vec<&str> = pattern.split_whitespace().collect();

    for part in parts {
      if part == "?? " || part == "??\n" || part == "??\r\n" || part == "??" {
        bytes.push(0x00); // Wildcard
      } else {
        match u8::from_str_radix(part, 16) {
          Ok(byte) => bytes.push(byte),
          Err(_) => bytes.push(0x00) // Default to 0 on parse error
        }
      }
    }

    bytes
  }

  /// Scan memory regions for the pattern
  fn scan_memory_regions(&self, pattern: &[u8]) -> Option<usize> {
    let mut address: usize = 0;
    let mut last_region_end = 0;

    loop {
      let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
      let result = unsafe {
        VirtualQueryEx(
          self.process_handle,
          Some(address as *mut _),
          &mut mbi,
          std::mem::size_of::<MEMORY_BASIC_INFORMATION>()
        )
      };

      if result == 0 {
        break; // No more regions
      }

      // Check if this region is committed and has readable permissions
      let is_readable = (mbi.State & MEM_COMMIT) != VIRTUAL_ALLOCATION_TYPE(0) &&
        (mbi.Protect & (PAGE_EXECUTE_READWRITE | PAGE_READWRITE | PAGE_EXECUTE_READ | PAGE_READONLY)) !=
          PAGE_PROTECTION_FLAGS(0) &&
        mbi.Type == MEM_IMAGE;

      if is_readable {
        // Only scan within the region bounds
        let region_start = mbi.BaseAddress as usize;
        let region_end = region_start + mbi.RegionSize;

        // Avoid scanning the same region twice
        if region_start >= last_region_end {
          if let Some(addr) = self.scan_region(region_start, region_end, pattern) {
            return Some(addr);
          }
          last_region_end = region_end;
        }
      }

      // Move to the next region
      address = mbi.BaseAddress as usize + mbi.RegionSize;

      // Prevent infinite loop if we've gone too far
      if address <= mbi.BaseAddress as usize {
        break;
      }
    }

    None
  }

  /// Scan a specific memory region for the pattern
  fn scan_region(&self, start: usize, end: usize, pattern: &[u8]) -> Option<usize> {
    // Allocate buffer to read memory
    let mut buffer = vec![0u8; end - start];

    // Read memory from process
    let mut bytes_read = 0;
    let result = unsafe {
      ReadProcessMemory(
        self.process_handle,
        start as *const _,
        buffer.as_mut_ptr() as *mut _,
        buffer.len(),
        Some(&mut bytes_read)
      )
    };

    if result.is_err() || bytes_read == 0 {
      return None;
    }

    // Search for pattern in the buffer
    let pattern_len = pattern.len();
    if pattern_len == 0 || pattern_len > buffer.len() {
      return None;
    }

    for i in 0..(buffer.len() - pattern_len + 1) {
      let mut found = true;

      // Check each byte of the pattern
      for j in 0..pattern_len {
        if pattern[j] != 0x00 && pattern[j] != buffer[i + j] {
          found = false;
          break;
        }
      }

      if found {
        return Some(start + i);
      }
    }

    None
  }
}

fn init_ffxiv_7_31(scanner: &SigScanner) -> Option<Box<FfxivApi7_31>> {
  Some(Box::new(FfxivApi7_31 {
    get_player_hp: scanner.resolve("ffxiv 7.31 hp")?,
    get_player_mana: scanner.resolve("ffxiv 7.31 mp")?
  }))
}

pub fn load_game_api(game: &Game, version: &GameVersion) -> Option<Box<dyn std::any::Any>> {
  // This would be called from the entrypoint with a valid process handle
  // You'll need to pass the actual process handle when calling this
  None // Placeholder - implement actual logic based on how you get the process handle
}

// pub fn load_game_api(game: &Game, version: &GameVersion) {}
