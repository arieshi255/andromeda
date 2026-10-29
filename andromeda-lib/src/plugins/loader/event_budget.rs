//! One budget for both sources; skipped/empty steps consume no callback quota.
use andromeda_abi::AnStatus;
use andromeda_common::adapters::AdapterEventOutcome;

pub(super) fn dispatch(
  first_adapter: bool,
  mut step: impl FnMut(bool) -> Result<Option<AdapterEventOutcome>, AnStatus>,
  mut handoff: impl FnMut(AdapterEventOutcome)
) -> Result<u32, AnStatus> {
  let mut done = [false; 2];
  let mut adapter = first_adapter;
  let mut count = 0;
  while count < 64 && !done.iter().all(|done| *done) {
    if !done[adapter as usize] {
      match step(adapter)? {
        Some(outcome) => {
          count += 1;
          handoff(outcome);
        }
        None => done[adapter as usize] = true
      }
    }
    adapter = !adapter;
  }
  Ok(count)
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn shared_budget_alternates_sources_and_empty_lane_yields() {
    let mut calls = [0; 2];
    let mut order = Vec::new();
    let count = dispatch(
      true,
      |adapter| {
        calls[adapter as usize] += 1;
        Ok(Some(AdapterEventOutcome {
          session_generation: adapter as u64,
          slot: 0,
          generation: 1,
          sequence: 1,
          status: 0
        }))
      },
      |outcome| order.push(outcome.session_generation)
    )
    .unwrap();
    assert_eq!(count, 64);
    assert_eq!(calls, [32, 32]);
    assert_eq!(&order[..4], &[1, 0, 1, 0]);
    let mut calls = [0; 2];
    assert_eq!(
      dispatch(
        false,
        |adapter| {
          calls[adapter as usize] += 1;
          Ok(adapter.then_some(AdapterEventOutcome {
            session_generation: 1,
            slot: 0,
            generation: 1,
            sequence: 1,
            status: 0
          }))
        },
        |_| {}
      )
      .unwrap(),
      64
    );
    assert_eq!(calls, [1, 64]);
  }
}
