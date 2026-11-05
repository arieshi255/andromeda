//! Bounded session log capture, independent of UI visibility and level filters.

use std::{
  collections::VecDeque,
  sync::{Arc, LazyLock, Mutex}
};

pub(crate) const MAX_ENTRIES: usize = 2_000;
const MAX_ENTRY_BYTES: usize = 8_192;
const MAX_HISTORY_BYTES: usize = 2 * 1024 * 1024;

pub(crate) struct Entry {
  pub level: log::Level,
  pub text: String
}

#[derive(Default)]
struct History {
  entries: VecDeque<Arc<Entry>>,
  bytes: usize
}

impl History {
  fn push(&mut self, mut entry: Entry) {
    if entry.text.len() > MAX_ENTRY_BYTES {
      let mut end = MAX_ENTRY_BYTES - "…".len();
      while !entry.text.is_char_boundary(end) {
        end -= 1;
      }
      entry.text.truncate(end);
      entry.text.push('…');
      entry.text.shrink_to_fit();
    }
    self.bytes += entry.text.len();
    self.entries.push_back(Arc::new(entry));
    while self.entries.len() > MAX_ENTRIES || self.bytes > MAX_HISTORY_BYTES {
      if let Some(entry) = self.entries.pop_front() {
        self.bytes -= entry.text.len();
      }
    }
  }
}

static HISTORY: LazyLock<Arc<Mutex<History>>> = LazyLock::new(Default::default);

fn history_output(history: Arc<Mutex<History>>) -> fern::Output {
  fern::Output::call(move |record| {
    let entry = Entry {
      level: record.level(),
      text: format!(
        "{} [{}] [{}] {}",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        record.level(),
        record.target(),
        record.args()
      )
    };
    if let Ok(mut history) = history.lock() {
      history.push(entry);
    }
  })
}

pub(crate) fn output() -> fern::Output {
  history_output(Arc::clone(&HISTORY))
}

/// Keep the previous UI snapshot if a logging thread is currently appending.
pub(crate) fn snapshot() -> Option<Vec<Arc<Entry>>> {
  HISTORY
    .try_lock()
    .ok()
    .map(|history| history.entries.iter().cloned().collect())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn fern_captures_every_level_with_target_and_multiline_message() {
    let history = Arc::new(Mutex::new(History::default()));
    let (_, logger) = fern::Dispatch::new()
      .level(log::LevelFilter::Trace)
      .chain(history_output(history.clone()))
      .into_log();
    for level in log::Level::iter() {
      logger.log(
        &log::Record::builder()
          .level(level)
          .target("andromeda::fixture")
          .args(format_args!("first line\nsecond line"))
          .build()
      );
    }
    let history = history.lock().unwrap();
    assert_eq!(history.entries.len(), 5);
    for (entry, level) in history.entries.iter().zip(log::Level::iter()) {
      assert_eq!(entry.level, level);
      assert!(
        entry
          .text
          .ends_with(&format!("[{level}] [andromeda::fixture] first line\nsecond line"))
      );
    }
  }

  #[test]
  fn history_evicts_oldest_and_bounds_utf8_storage() {
    let mut history = History::default();
    for index in 0..MAX_ENTRIES + 3 {
      history.push(Entry {
        level: log::Level::Info,
        text: index.to_string()
      });
    }
    assert_eq!(history.entries.len(), MAX_ENTRIES);
    assert_eq!(history.entries.front().unwrap().text, "3");
    for _ in 0..MAX_ENTRIES {
      history.push(Entry {
        level: log::Level::Error,
        text: "🛰".repeat(MAX_ENTRY_BYTES)
      });
    }
    assert!(history.bytes <= MAX_HISTORY_BYTES);
    assert_eq!(
      history.bytes,
      history.entries.iter().map(|entry| entry.text.len()).sum::<usize>()
    );
    assert!(
      history
        .entries
        .iter()
        .all(|entry| entry.text.capacity() <= MAX_ENTRY_BYTES && entry.text.ends_with('…'))
    );
  }
}
