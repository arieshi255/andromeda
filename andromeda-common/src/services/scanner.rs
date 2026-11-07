//! Bounded signature matching, chunk overlap, and expected-count semantics.

use super::{
  MAX_SCAN_RANGE, SCAN_CHUNK, ScanError,
  budget::{ScanBudget, reserve_scan_bytes},
  memory::transfer,
  scan_pattern::ScanPattern,
  state::Inner
};
use andromeda_abi::{
  AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_PARTIAL, AN_STATUS_REVOKED, AN_STATUS_STALE
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum ScanScope {
  /// An explicitly requested range is strict: every byte must be readable.
  Range { start_offset: u64, length: u64 },
  /// Every byte in the retained image, without page-readability filtering.
  Module,
  /// The named PE .text section's VirtualAddress and VirtualSize.
  Text
}

pub(super) fn scan(
  inner: &Arc<Inner>,
  session_id: u64,
  handle: u64,
  generation: u64,
  scope: ScanScope,
  pattern: &[u8],
  mask: &[u8],
  expected_count: u32
) -> Result<Vec<u64>, ScanError> {
  if pattern.is_empty() ||
    pattern.len() > 256 ||
    mask.len() != pattern.len() ||
    mask.iter().any(|value| *value > 1) ||
    expected_count == 0 ||
    expected_count > 8192 ||
    matches!(scope, ScanScope::Range { length, .. } if length == 0 || length > MAX_SCAN_RANGE)
  {
    return Err(ScanError {
      status: AN_STATUS_INVALID_ARGUMENT,
      count: 0
    });
  }
  let lease = {
    let state = inner.state.lock().map_err(|_| ScanError {
      status: AN_STATUS_NOT_READY,
      count: 0
    })?;
    if state.revoked.contains(&session_id) {
      return Err(ScanError {
        status: AN_STATUS_REVOKED,
        count: 0
      });
    }
    let Some(session) = state.sessions.get(&session_id) else {
      return Err(ScanError {
        status: AN_STATUS_STALE,
        count: 0
      });
    };
    session.modules.get(&(handle, generation)).cloned().ok_or(ScanError {
      status: AN_STATUS_STALE,
      count: 0
    })?
  };
  let (start_offset, length) = match scope {
    ScanScope::Range { start_offset, length } => (start_offset, length),
    ScanScope::Module => (0, lease.info.size),
    ScanScope::Text => {
      let text = lease.text.ok_or(ScanError {
        status: AN_STATUS_FAULT,
        count: 0
      })?;
      (text.offset, text.length)
    }
  };
  let end = start_offset.checked_add(length).ok_or(ScanError {
    status: AN_STATUS_INVALID_ARGUMENT,
    count: 0
  })?;
  if length == 0 || length > MAX_SCAN_RANGE || end > lease.info.size {
    return Err(ScanError {
      status: AN_STATUS_INVALID_ARGUMENT,
      count: 0
    });
  }
  let active = &inner.active_scan_bytes;
  reserve_scan_bytes(active, length).ok_or(ScanError {
    status: AN_STATUS_NOT_READY,
    count: 0
  })?;
  let _scan_guard = ScanBudget { active, length };
  let absolute_base = lease.info.base.checked_add(start_offset).ok_or(ScanError {
    status: AN_STATUS_INVALID_ARGUMENT,
    count: 0
  })?;
  absolute_base.checked_add(length).ok_or(ScanError {
    status: AN_STATUS_INVALID_ARGUMENT,
    count: 0
  })?;
  scan_memory(absolute_base, length, pattern, mask, expected_count)
}

fn scan_memory(base: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<Vec<u64>, ScanError> {
  let search = ScanPattern::new(pattern, mask);
  let mut matches = Vec::new();
  let mut address = base;
  let mut tail = Vec::new();
  while address < base + length {
    let chunk_len = (base + length - address).min(SCAN_CHUNK as u64) as usize;
    let mut bytes = vec![0u8; chunk_len];
    let (status, actual) = unsafe { transfer(address, bytes.as_mut_ptr(), chunk_len as u64, false) };
    if status != AN_OK || actual != chunk_len as u64 {
      return Err(ScanError {
        status: if actual == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        count: matches.len() as u32
      });
    }
    let tail_len = tail.len();
    let mut combined = tail;
    combined.extend_from_slice(&bytes);
    if combined.len() >= pattern.len() {
      let mut next = 0;
      while let Some(index) = search.find(&combined, next) {
        next = index + 1;
        let found = address - tail_len as u64 + index as u64;
        if found + pattern.len() as u64 <= address {
          continue;
        }
        matches.push(found);
        if matches.len() as u32 > expected {
          return Err(ScanError {
            status: AN_STATUS_AMBIGUOUS,
            count: matches.len() as u32
          });
        }
      }
    }
    let keep = pattern.len().saturating_sub(1).min(combined.len());
    tail = combined[combined.len() - keep..].to_vec();
    address += chunk_len as u64;
  }
  match matches.len() as u32 {
    count if count == expected => Ok(matches),
    count if count < expected => Err(ScanError {
      status: AN_STATUS_NOT_FOUND,
      count
    }),
    count => Err(ScanError {
      status: AN_STATUS_AMBIGUOUS,
      count
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::{Duration, Instant};
  use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree
  };

  #[test]
  fn matcher_distinguishes_zero_wildcard_from_one_literal() {
    assert_eq!(ScanPattern::new(&[0, 0x42], &[0, 1]).find(&[0x90, 0x42], 0), Some(0));
    assert_eq!(ScanPattern::new(&[0, 0x42], &[0, 1]).find(&[0x90, 0x41], 0), None);
    assert_eq!(ScanPattern::new(&[0, 0x42], &[1, 1]).find(&[0x90, 0x42], 0), None);
  }

  #[test]
  fn scanner_reports_repeated_matches_and_zero_literal_semantics() {
    let page = unsafe { VirtualAlloc(None, 131072, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!page.is_null(), "test allocation");
    let bytes = [0u8, 0x7f, 0, 0x7f];
    unsafe {
      std::ptr::copy_nonoverlapping(bytes.as_ptr(), page as *mut u8, bytes.len());
    }
    let base = page as u64;
    assert_eq!(
      scan_memory(base, bytes.len() as u64, &[0], &[1], 2).unwrap(),
      vec![base, base + 2]
    );
    assert_eq!(scan_memory(base, bytes.len() as u64, &[0], &[0], 4).unwrap().len(), 4);
    assert_eq!(
      scan_memory(base, bytes.len() as u64, &[0x7f], &[1], 1),
      Err(ScanError {
        status: AN_STATUS_AMBIGUOUS,
        count: 2
      })
    );
    let edge = unsafe { (page as *mut u8).add(SCAN_CHUNK - 1) };
    unsafe {
      std::ptr::copy_nonoverlapping([0xa5, 0x5a].as_ptr(), edge, 2);
    }
    assert_eq!(
      scan_memory(base, (SCAN_CHUNK + 2) as u64, &[0xa5, 0x5a], &[1, 1], 1).unwrap(),
      vec![base + (SCAN_CHUNK - 1) as u64]
    );
    unsafe {
      let _ = VirtualFree(page, 0, MEM_RELEASE);
    }
  }

  #[test]
  fn optimized_scan_preserves_long_overlap_and_unreadable_tail_failure() {
    use windows::Win32::System::Memory::{PAGE_NOACCESS, VirtualProtect};
    let length = SCAN_CHUNK * 2;
    let page = unsafe { VirtualAlloc(None, length, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!page.is_null());
    let _allocation = OwnedScanAllocation(page);
    let pattern = (0..256).map(|n| n as u8).collect::<Vec<_>>();
    let mut mask = [1; 256];
    mask[..4].fill(0);
    mask[100..150].fill(0);
    let offset = SCAN_CHUNK - 127;
    unsafe {
      std::ptr::copy_nonoverlapping(pattern.as_ptr(), (page as *mut u8).add(offset), pattern.len());
    }
    assert_eq!(
      scan_memory(page as u64, length as u64, &pattern, &mask, 1).unwrap(),
      vec![page as u64 + offset as u64]
    );
    let unreadable = unsafe { (page as *mut u8).add(length - 4096) };
    let mut previous = PAGE_READWRITE;
    unsafe { VirtualProtect(unreadable as *const _, 4096, PAGE_NOACCESS, &mut previous) }.unwrap();
    let error = scan_memory(page as u64, length as u64, &pattern, &mask, 1).unwrap_err();
    assert_eq!(error.status, AN_STATUS_PARTIAL);
    println!("SCAN_BOUNDARIES_BODY_DONE overlap=256 unreadable_tail=rejected no_early_unique_return=verified");
  }

  struct OwnedScanAllocation(*mut core::ffi::c_void);

  impl Drop for OwnedScanAllocation {
    fn drop(&mut self) {
      unsafe {
        let _ = VirtualFree(self.0, 0, MEM_RELEASE);
      }
    }
  }

  const BENCHMARK_BYTES: usize = 58_847_232;
  const BENCHMARK_CHUNK_COUNT: usize = (BENCHMARK_BYTES + SCAN_CHUNK - 1) / SCAN_CHUNK;
  const BENCHMARK_FILL: u8 = 0xa5;
  const BENCHMARK_PATTERN: [u8; 16] = [
    0xd3, 0x00, 0xa1, 0xa5, 0x7e, 0x4c, 0x00, 0x92, 0xb7, 0x00, 0x39, 0xe8, 0x5d, 0x00, 0xc2, 0x71
  ];
  const BENCHMARK_MASK: [u8; 16] = [1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
  const BENCHMARK_OFFSET: usize = 8 * 1024 * 1024 + 123;
  const BENCHMARK_DUPLICATE_OFFSET: usize = BENCHMARK_BYTES - BENCHMARK_PATTERN.len() - 4096;

  fn benchmark_write(base: *mut u8, offset: usize) {
    unsafe {
      std::ptr::copy_nonoverlapping(BENCHMARK_PATTERN.as_ptr(), base.add(offset), BENCHMARK_PATTERN.len());
    }
  }

  fn benchmark_clear(base: *mut u8, offset: usize) {
    unsafe {
      std::ptr::write_bytes(base.add(offset), BENCHMARK_FILL, BENCHMARK_PATTERN.len());
    }
  }

  fn benchmark_scan(base: u64, expected: u64) -> Result<Vec<u64>, ScanError> {
    scan_memory(base, BENCHMARK_BYTES as u64, &BENCHMARK_PATTERN, &BENCHMARK_MASK, 1).map(|matches| {
      assert_eq!(matches, vec![expected]);
      matches
    })
  }

  fn duration_median(values: &mut [Duration]) -> Duration {
    values.sort_unstable();
    values[values.len() / 2]
  }

  #[test]
  fn owned_memory_scan_baseline_and_mutation_controls() {
    let allocation = unsafe { VirtualAlloc(None, BENCHMARK_BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!allocation.is_null(), "owned benchmark allocation");
    let _allocation = OwnedScanAllocation(allocation);
    let base = allocation as *mut u8;
    unsafe {
      std::ptr::write_bytes(base, BENCHMARK_FILL, BENCHMARK_BYTES);
    }
    benchmark_write(base, BENCHMARK_OFFSET);
    let base_address = base as u64;
    let expected = base_address + BENCHMARK_OFFSET as u64;
    assert!(BENCHMARK_PATTERN.contains(&0), "fixture includes literal zero bytes");
    assert!(BENCHMARK_MASK.contains(&0), "fixture includes wildcard bytes");

    let mut baseline = Vec::with_capacity(3);
    for _ in 0..3 {
      let started = Instant::now();
      assert_eq!(benchmark_scan(base_address, expected).unwrap(), vec![expected]);
      baseline.push(started.elapsed());
    }
    let baseline_max = baseline.iter().copied().max().unwrap();
    let baseline_median = duration_median(&mut baseline);
    println!(
      "owned_scan_baseline bytes={} chunks={} iterations=3 median_ms={:.3} max_ms={:.3} expected=0x{:x}",
      BENCHMARK_BYTES,
      BENCHMARK_CHUNK_COUNT,
      baseline_median.as_secs_f64() * 1000.0,
      baseline_max.as_secs_f64() * 1000.0,
      expected
    );
    println!("owned_scan_provisional_target_ms=2.000 result=measurement_only");

    benchmark_write(base, BENCHMARK_DUPLICATE_OFFSET);
    let duplicate = scan_memory(
      base_address,
      BENCHMARK_BYTES as u64,
      &BENCHMARK_PATTERN,
      &BENCHMARK_MASK,
      1
    )
    .unwrap_err();
    assert_eq!(duplicate.status, AN_STATUS_AMBIGUOUS);
    assert_eq!(duplicate.count, 2);
    println!("owned_scan_duplicate_control status=ambiguous count=2");
    benchmark_clear(base, BENCHMARK_DUPLICATE_OFFSET);

    unsafe {
      *base.add(BENCHMARK_OFFSET + 1) = 0x01;
    }
    let destroyed = scan_memory(
      base_address,
      BENCHMARK_BYTES as u64,
      &BENCHMARK_PATTERN,
      &BENCHMARK_MASK,
      1
    )
    .unwrap_err();
    assert_eq!(destroyed.status, AN_STATUS_NOT_FOUND);
    assert_eq!(destroyed.count, 0);
    println!("owned_scan_destroyed_control status=not_found count=0");

    benchmark_write(base, BENCHMARK_OFFSET);
    assert_eq!(benchmark_scan(base_address, expected).unwrap(), vec![expected]);
    println!("owned_scan_restore_control status=success expected=0x{:x}", expected);
    println!("owned_scan_unreadable_static_route_control status=not_covered scanner_only_fixture");
  }
}
