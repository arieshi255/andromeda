//! Bounded signature matching, chunk overlap, and expected-count semantics.

use super::{
  MAX_SCAN_RANGE, SCAN_CHUNK, ScanError,
  budget::{ScanBudget, reserve_scan_bytes},
  memory::transfer,
  state::Inner
};
use andromeda_abi::{
  AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_PARTIAL, AN_STATUS_REVOKED, AN_STATUS_STALE
};
use std::sync::Arc;

pub(super) fn scan(
  inner: &Arc<Inner>,
  session_id: u64,
  handle: u64,
  generation: u64,
  start_offset: u64,
  length: u64,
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
    length == 0 ||
    length > MAX_SCAN_RANGE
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
  let end = start_offset.checked_add(length).ok_or(ScanError {
    status: AN_STATUS_INVALID_ARGUMENT,
    count: 0
  })?;
  if end > lease.info.size {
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
  let mut matches = Vec::new();
  let mut offset = 0u64;
  let mut previous_end = base;
  let mut tail = Vec::new();
  while offset < length {
    let chunk_len = (length - offset).min(SCAN_CHUNK as u64) as usize;
    let mut bytes = vec![0u8; chunk_len];
    let (status, actual) = unsafe { transfer(base + offset, bytes.as_mut_ptr(), chunk_len as u64, false) };
    if status != AN_OK || actual != chunk_len as u64 {
      return Err(ScanError {
        status: if actual == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        count: matches.len() as u32
      });
    }
    if base + offset != previous_end {
      tail.clear();
    }
    let tail_len = tail.len();
    let mut combined = tail;
    combined.extend_from_slice(&bytes);
    if combined.len() >= pattern.len() {
      for index in 0..=combined.len() - pattern.len() {
        let address = base + offset - tail_len as u64 + index as u64;
        if address + pattern.len() as u64 <= base + offset {
          continue;
        }
        if matcher(&combined[index..index + pattern.len()], pattern, mask) {
          matches.push(address);
          if matches.len() as u32 > expected {
            return Err(ScanError {
              status: AN_STATUS_AMBIGUOUS,
              count: matches.len() as u32
            });
          }
        }
      }
    }
    let keep = pattern.len().saturating_sub(1).min(combined.len());
    tail = combined[combined.len() - keep..].to_vec();
    offset += chunk_len as u64;
    previous_end = base + offset;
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

fn matcher(bytes: &[u8], pattern: &[u8], mask: &[u8]) -> bool {
  bytes
    .iter()
    .zip(pattern)
    .zip(mask)
    .all(|((byte, wanted), kind)| *kind == 0 || byte == wanted)
}

#[cfg(test)]
mod tests {
  use super::*;
  use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree
  };

  #[test]
  fn matcher_distinguishes_zero_wildcard_from_one_literal() {
    assert!(matcher(&[0x90, 0x42], &[0, 0x42], &[0, 1]));
    assert!(!matcher(&[0x90, 0x41], &[0, 0x42], &[0, 1]));
    assert!(!matcher(&[0x90, 0x42], &[0, 0x42], &[1, 1]));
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
}
