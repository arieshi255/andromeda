use super::lookup::{BinarySearchResult, LookupHelper, RandomElementReadable, RangeError, SegmentedReadable};
use core::cmp::Ordering;

fn equality(left: &u8, right: &u8) -> bool {
  left == right
}

#[test]
fn searches_predicates_and_copy_ranges_are_positive() {
  let values = [1u8, 2, 2, 4, 7, 9];
  assert_eq!(
    LookupHelper::binary_search(&values[..], 0, values.len() as u64, &4, |left, right| left.cmp(right)),
    Ok(BinarySearchResult::Found(3))
  );
  assert_eq!(
    LookupHelper::binary_search(&values[..], 0, values.len() as u64, &3, |left, right| left.cmp(right)),
    Ok(BinarySearchResult::InsertAt(3))
  );
  assert_eq!(
    LookupHelper::default_to_array_range(&values[..], 1, 3),
    Ok(vec![2, 2, 4])
  );
  assert_eq!(LookupHelper::default_to_array(&values[..]), Ok(vec![1, 2, 2, 4, 7, 9]));
  assert_eq!(LookupHelper::default_to_array_from(&values[..], 4), Ok(vec![7, 9]));
  assert_eq!(
    LookupHelper::default_long_find_index(&values[..], |value| *value == 7),
    Ok(Some(4))
  );
  assert_eq!(
    LookupHelper::default_long_find_index_from(&values[..], 3, |value| *value == 7),
    Ok(Some(4))
  );
  assert_eq!(
    LookupHelper::default_long_find_index_range(&values[..], 1, 4, |value| *value == 4),
    Ok(Some(3))
  );
  assert_eq!(
    LookupHelper::default_long_find_last_index_range(&values[..], Some(4), 4, |value| *value == 2),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_find_last_index(&values[..], |value| *value == 2),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_find_last_index_from(&values[..], Some(4), |value| *value == 2),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_index_of(&values[..], &7, equality),
    Ok(Some(4))
  );
  assert_eq!(
    LookupHelper::default_long_index_of_from(&values[..], &7, 3, equality),
    Ok(Some(4))
  );
  assert_eq!(
    LookupHelper::default_long_index_of_subsequence(&values[..], &[2, 4], equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_index_of_subsequence_from(&values[..], &[2, 4], 1, equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of(&values[..], &2, equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_from(&values[..], &2, Some(4), equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_subsequence(&values[..], &[2], equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_subsequence_from(&values[..], &[2], Some(4), equality),
    Ok(Some(2))
  );
}

#[test]
fn comparator_state_can_disable_then_restore_a_successful_search() {
  let values = [1u8, 2, 3, 4];
  let mut enabled = false;
  let disabled = LookupHelper::binary_search(&values[..], 0, 4, &3, |left, right| {
    if enabled { left.cmp(right) } else { Ordering::Less }
  });
  assert_eq!(disabled, Ok(BinarySearchResult::InsertAt(4)));
  enabled = true;
  let restored = LookupHelper::binary_search(&values[..], 0, 4, &3, |left, right| {
    if enabled { left.cmp(right) } else { Ordering::Less }
  });
  assert_eq!(restored, Ok(BinarySearchResult::Found(2)));
}

#[test]
fn duplicate_reverse_empty_and_subsequence_semantics_are_explicit() {
  let values = [1u8, 2, 2, 2, 3];
  assert_eq!(
    LookupHelper::default_long_index_of_range(&values[..], &2, 2, 2, equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_range(&values[..], &2, Some(3), 4, equality),
    Ok(Some(3))
  );
  assert_eq!(
    LookupHelper::default_long_index_of_subsequence_range(&values[..], &[], 3, 0, equality),
    Ok(Some(3))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_subsequence_range(&values[..], &[], Some(3), 4, equality),
    Ok(Some(3))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_subsequence_range(&values[..], &[], None, 0, equality),
    Ok(None)
  );
  assert_eq!(
    LookupHelper::default_long_index_of_subsequence(&values[..], &[2, 2, 3], equality),
    Ok(Some(2))
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_subsequence(&values[..], &[1, 2], equality),
    Ok(Some(0))
  );
}

#[test]
fn bounds_and_overflow_are_fallible() {
  let values = [1u8, 2, 3];
  assert_eq!(
    LookupHelper::default_long_index_of_range(&values[..], &1, 4, 0, equality),
    Err(RangeError::IndexOutOfBounds { index: 4, length: 3 })
  );
  assert_eq!(
    LookupHelper::default_long_index_of_range(&values[..], &1, 2, 2, equality),
    Err(RangeError::CountOutOfBounds {
      index: 2,
      count: 2,
      length: 3
    })
  );
  assert_eq!(
    LookupHelper::default_long_last_index_of_range(&values[..], &1, Some(1), 3, equality),
    Err(RangeError::CountOutOfBounds {
      index: 1,
      count: 3,
      length: 3
    })
  );
  assert_eq!(
    LookupHelper::default_long_find_last_index_range(&values[..], None, 1, |_| true),
    Err(RangeError::ReverseStartOutOfBounds { start: None, length: 3 })
  );
  assert_eq!(
    LookupHelper::binary_search(&values[..], 0, u64::MAX, &1, |left, right| left.cmp(right)),
    Err(RangeError::CountOutOfBounds {
      index: 0,
      count: u64::MAX,
      length: 3
    })
  );
}

#[test]
fn segmented_readable_view_is_safe_and_matches_slice_oracle() {
  let first = [1u8, 2, 3];
  let second = [4u8, 5, 6];
  let segments = [&first[..], &second[..]];
  let view = SegmentedReadable::new(&segments).unwrap();
  assert_eq!(view.long_count(), 6);
  assert_eq!(view.get(4), Some(&5));
  assert_eq!(LookupHelper::default_long_index_of(&view, &5, equality), Ok(Some(4)));
  assert_eq!(
    LookupHelper::default_long_index_of_subsequence(&view, &[3, 4, 5], equality),
    Ok(Some(2))
  );
  assert_eq!(LookupHelper::default_to_array(&view), Ok(vec![1, 2, 3, 4, 5, 6]));
}

#[test]
fn exhaustive_small_inputs_match_independent_slice_oracle() {
  for mask in 0u16..256 {
    let mut values = Vec::new();
    for index in 0..8 {
      if mask & (1 << index) != 0 {
        values.push((index % 3) as u8);
      }
    }
    for query in 0u8..4 {
      let expected = values
        .iter()
        .position(|value| *value == query)
        .map(|index| index as u64);
      assert_eq!(
        LookupHelper::default_long_index_of(&values[..], &query, equality),
        Ok(expected)
      );
      let expected_last = values
        .iter()
        .rposition(|value| *value == query)
        .map(|index| index as u64);
      assert_eq!(
        LookupHelper::default_long_last_index_of(&values[..], &query, equality),
        Ok(expected_last)
      );
    }
    for start in 0..=values.len() {
      for count in 0..=values.len() - start {
        let expected = values[start..start + count]
          .iter()
          .position(|value| *value == 1)
          .map(|index| (start + index) as u64);
        assert_eq!(
          LookupHelper::default_long_index_of_range(&values[..], &1, start as u64, count as u64, equality),
          Ok(expected)
        );
      }
    }
  }
}
