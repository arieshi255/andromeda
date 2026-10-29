//! Search copied chunks using an exact literal run, then verify the full mask.
//! Wildcards never participate in the skip table: they cannot hide a match.

pub(super) struct ScanPattern<'a> {
  bytes: &'a [u8],
  mask: &'a [u8],
  anchor_offset: usize,
  anchor: &'a [u8],
  skip: [usize; 256]
}

impl<'a> ScanPattern<'a> {
  // The scanner boundary has already checked non-empty/equal lengths and masks.
  pub(super) fn new(bytes: &'a [u8], mask: &'a [u8]) -> Self {
    let mut longest = 0..0;
    let mut start = 0;
    for index in 0..=mask.len() {
      if index < mask.len() && mask[index] != 0 {
        continue;
      }
      if index - start > longest.len() {
        longest = start..index;
      }
      start = index + 1;
    }
    let anchor_offset = longest.start;
    let anchor = &bytes[longest];
    let mut skip = [anchor.len().max(1); 256];
    for index in 0..anchor.len().saturating_sub(1) {
      skip[anchor[index] as usize] = anchor.len() - index - 1;
    }
    Self {
      bytes,
      mask,
      anchor_offset,
      anchor,
      skip
    }
  }

  pub(super) fn find(&self, bytes: &[u8], mut start: usize) -> Option<usize> {
    let last = bytes.len().checked_sub(self.bytes.len())?;
    if self.anchor.is_empty() {
      return (start <= last).then_some(start);
    }
    // Boyer-Moore-Horspool over only the longest exact run. Checking the full
    // masked pattern at each literal candidate preserves overlapping matches.
    while start <= last {
      let anchor_start = start + self.anchor_offset;
      let anchor_end = anchor_start + self.anchor.len();
      let trailing = bytes[anchor_end - 1];
      if trailing == self.anchor[self.anchor.len() - 1] &&
        &bytes[anchor_start..anchor_end] == self.anchor &&
        self.matches(&bytes[start..start + self.bytes.len()])
      {
        return Some(start);
      }
      start += self.skip[trailing as usize];
    }
    None
  }

  fn matches(&self, bytes: &[u8]) -> bool {
    bytes
      .iter()
      .zip(self.bytes)
      .zip(self.mask)
      .all(|((byte, wanted), kind)| *kind == 0 || byte == wanted)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn compare(bytes: &[u8], pattern: &[u8], mask: &[u8]) {
    let expected = bytes
      .windows(pattern.len())
      .enumerate()
      .filter_map(|(index, window)| {
        window
          .iter()
          .zip(pattern)
          .zip(mask)
          .all(|((a, b), m)| *m == 0 || a == b)
          .then_some(index)
      })
      .collect::<Vec<_>>();
    let search = ScanPattern::new(pattern, mask);
    let mut actual = Vec::new();
    let mut next = 0;
    while let Some(index) = search.find(bytes, next) {
      actual.push(index);
      next = index + 1;
    }
    assert_eq!(actual, expected, "bytes={bytes:?} pattern={pattern:?} mask={mask:?}");
  }

  #[test]
  fn literal_skip_matches_reference_for_overlaps_wildcards_and_every_start() {
    for length in 1..=4 {
      for shape in 0..(1usize << (length * 2)) {
        let pattern = (0..length).map(|i| ((shape >> (i * 2)) & 1) as u8).collect::<Vec<_>>();
        let mask = (0..length)
          .map(|i| ((shape >> (i * 2 + 1)) & 1) as u8)
          .collect::<Vec<_>>();
        for input in 0..64 {
          let bytes = (0..6).map(|i| ((input >> i) & 1) as u8).collect::<Vec<_>>();
          compare(&bytes, &pattern, &mask);
        }
      }
    }
    let mut seed = 0xd731ab91u32;
    let mut random = || {
      seed ^= seed << 13;
      seed ^= seed >> 17;
      seed ^= seed << 5;
      seed as u8
    };
    for length in 1..=256 {
      for _ in 0..8 {
        let pattern = (0..length).map(|_| random()).collect::<Vec<_>>();
        let mask = (0..length).map(|_| u8::from(random() % 3 != 0)).collect::<Vec<_>>();
        let mut bytes = (0..(length * 3 + 7)).map(|_| random()).collect::<Vec<_>>();
        let offset = random() as usize % (bytes.len() - length + 1);
        for index in 0..length {
          if mask[index] != 0 {
            bytes[offset + index] = pattern[index];
          }
        }
        compare(&bytes, &pattern, &mask);
        compare(&bytes[..length - 1], &pattern, &mask);
      }
    }
    println!("SCAN_PATTERN_REFERENCE_BODY_DONE exhaustive=21760 generated=2048 lengths=1..256");
  }
}
