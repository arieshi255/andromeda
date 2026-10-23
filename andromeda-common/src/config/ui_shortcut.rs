use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

const VK_BACK: u32 = 0x08;
const VK_TAB: u32 = 0x09;
const VK_RETURN: u32 = 0x0d;
const VK_ESCAPE: u32 = 0x1b;
const VK_SPACE: u32 = 0x20;
const VK_PRIOR: u32 = 0x21;
const VK_NEXT: u32 = 0x22;
const VK_END: u32 = 0x23;
const VK_HOME: u32 = 0x24;
const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_DOWN: u32 = 0x28;
const VK_INSERT: u32 = 0x2d;
const VK_DELETE: u32 = 0x2e;

const MOD_CTRL: u8 = 1;
const MOD_ALT: u8 = 2;
const MOD_SHIFT: u8 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UiShortcut {
  virtual_key: u32,
  modifiers: u8
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiShortcutParseError {
  Empty,
  MissingKey,
  MultipleKeys,
  InvalidOrder,
  DuplicateModifier,
  UnsupportedModifier,
  UnknownKey
}

impl fmt::Display for UiShortcutParseError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let message = match self {
      Self::Empty => "shortcut is empty",
      Self::MissingKey => "shortcut is missing a key",
      Self::MultipleKeys => "shortcut contains multiple keys",
      Self::InvalidOrder => "shortcut modifiers must precede the key",
      Self::DuplicateModifier => "shortcut contains a duplicate modifier",
      Self::UnsupportedModifier => "shortcut contains an unsupported modifier",
      Self::UnknownKey => "shortcut contains an unknown or unsupported key"
    };
    f.write_str(message)
  }
}

impl std::error::Error for UiShortcutParseError {}

impl Default for UiShortcut {
  fn default() -> Self {
    Self {
      virtual_key: 0x7b,
      modifiers: 0
    }
  }
}

impl UiShortcut {
  pub fn virtual_key(&self) -> u32 {
    self.virtual_key
  }

  pub fn ctrl(&self) -> bool {
    self.modifiers & MOD_CTRL != 0
  }

  pub fn alt(&self) -> bool {
    self.modifiers & MOD_ALT != 0
  }

  pub fn shift(&self) -> bool {
    self.modifiers & MOD_SHIFT != 0
  }

  fn key_name(&self) -> &'static str {
    match self.virtual_key {
      VK_BACK => "Backspace",
      VK_TAB => "Tab",
      VK_RETURN => "Enter",
      VK_ESCAPE => "Escape",
      VK_SPACE => "Space",
      VK_PRIOR => "PageUp",
      VK_NEXT => "PageDown",
      VK_END => "End",
      VK_HOME => "Home",
      VK_LEFT => "Left",
      VK_UP => "Up",
      VK_RIGHT => "Right",
      VK_DOWN => "Down",
      VK_INSERT => "Insert",
      VK_DELETE => "Delete",
      key @ 0x30..=0x39 => match char::from_u32(key) {
        Some(value) => match value {
          '0' => "0",
          '1' => "1",
          '2' => "2",
          '3' => "3",
          '4' => "4",
          '5' => "5",
          '6' => "6",
          '7' => "7",
          '8' => "8",
          '9' => "9",
          _ => "Unknown"
        },
        None => "Unknown"
      },
      key @ 0x41..=0x5a => match char::from_u32(key) {
        Some(value) => match value {
          'A' => "A",
          'B' => "B",
          'C' => "C",
          'D' => "D",
          'E' => "E",
          'F' => "F",
          'G' => "G",
          'H' => "H",
          'I' => "I",
          'J' => "J",
          'K' => "K",
          'L' => "L",
          'M' => "M",
          'N' => "N",
          'O' => "O",
          'P' => "P",
          'Q' => "Q",
          'R' => "R",
          'S' => "S",
          'T' => "T",
          'U' => "U",
          'V' => "V",
          'W' => "W",
          'X' => "X",
          'Y' => "Y",
          'Z' => "Z",
          _ => "Unknown"
        },
        None => "Unknown"
      },
      key @ 0x70..=0x87 => match key - 0x6f {
        1 => "F1",
        2 => "F2",
        3 => "F3",
        4 => "F4",
        5 => "F5",
        6 => "F6",
        7 => "F7",
        8 => "F8",
        9 => "F9",
        10 => "F10",
        11 => "F11",
        12 => "F12",
        13 => "F13",
        14 => "F14",
        15 => "F15",
        16 => "F16",
        17 => "F17",
        18 => "F18",
        19 => "F19",
        20 => "F20",
        21 => "F21",
        22 => "F22",
        23 => "F23",
        24 => "F24",
        _ => "Unknown"
      },
      _ => "Unknown"
    }
  }
}

impl fmt::Display for UiShortcut {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let mut first = true;
    for (enabled, name) in [(self.ctrl(), "Ctrl"), (self.alt(), "Alt"), (self.shift(), "Shift")] {
      if enabled {
        if !first {
          f.write_str("+")?;
        }
        f.write_str(name)?;
        first = false;
      }
    }
    if !first {
      f.write_str("+")?;
    }
    f.write_str(self.key_name())
  }
}

impl FromStr for UiShortcut {
  type Err = UiShortcutParseError;

  fn from_str(value: &str) -> Result<Self, Self::Err> {
    if value.trim().is_empty() {
      return Err(UiShortcutParseError::Empty);
    }

    let mut virtual_key = None;
    let mut modifiers = 0;
    for part in value.split('+') {
      let token = part.trim();
      if token.is_empty() {
        return Err(UiShortcutParseError::MissingKey);
      }
      let normalized = token.to_ascii_lowercase();
      let modifier = match normalized.as_str() {
        "ctrl" => Some(MOD_CTRL),
        "alt" => Some(MOD_ALT),
        "shift" => Some(MOD_SHIFT),
        "win" | "windows" | "meta" | "super" | "cmd" | "command" | "control" => {
          return Err(UiShortcutParseError::UnsupportedModifier);
        }
        _ => None
      };
      if let Some(modifier) = modifier {
        if virtual_key.is_some() {
          return Err(UiShortcutParseError::InvalidOrder);
        }
        if modifiers & modifier != 0 {
          return Err(UiShortcutParseError::DuplicateModifier);
        }
        modifiers |= modifier;
        continue;
      }

      if virtual_key.is_some() {
        return Err(UiShortcutParseError::MultipleKeys);
      }
      virtual_key = Some(parse_key(token)?);
    }

    Ok(Self {
      virtual_key: virtual_key.ok_or(UiShortcutParseError::MissingKey)?,
      modifiers
    })
  }
}

fn parse_key(value: &str) -> Result<u32, UiShortcutParseError> {
  let key = value.to_ascii_uppercase();
  if key.len() == 1 {
    let byte = key.as_bytes()[0];
    if byte.is_ascii_uppercase() || byte.is_ascii_digit() {
      return Ok(byte as u32);
    }
  }

  let virtual_key = match key.as_str() {
    "BACKSPACE" => VK_BACK,
    "TAB" => VK_TAB,
    "ENTER" | "RETURN" => VK_RETURN,
    "ESCAPE" | "ESC" => VK_ESCAPE,
    "SPACE" => VK_SPACE,
    "PAGEUP" | "PGUP" => VK_PRIOR,
    "PAGEDOWN" | "PGDN" => VK_NEXT,
    "END" => VK_END,
    "HOME" => VK_HOME,
    "LEFT" => VK_LEFT,
    "UP" => VK_UP,
    "RIGHT" => VK_RIGHT,
    "DOWN" => VK_DOWN,
    "INSERT" | "INS" => VK_INSERT,
    "DELETE" | "DEL" => VK_DELETE,
    _ => {
      if let Some(number) = key.strip_prefix('F').and_then(|number| number.parse::<u32>().ok()) &&
        (1..=24).contains(&number) &&
        key == format!("F{number}")
      {
        return Ok(0x6f + number);
      }
      return Err(UiShortcutParseError::UnknownKey);
    }
  };
  Ok(virtual_key)
}

impl Serialize for UiShortcut {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&self.to_string())
  }
}

impl<'de> Deserialize<'de> for UiShortcut {
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    String::deserialize(deserializer)?
      .parse()
      .map_err(serde::de::Error::custom)
  }
}

#[cfg(test)]
mod tests {
  use super::{UiShortcut, UiShortcutParseError};

  #[test]
  fn canonical_shortcuts_serialize_as_strings() {
    assert_eq!(UiShortcut::default().to_string(), "F12");
    assert_eq!(
      "shift+ALT+ctrl+f10".parse::<UiShortcut>().unwrap().to_string(),
      "Ctrl+Alt+Shift+F10"
    );
    assert_eq!("ctrl+pageup".parse::<UiShortcut>().unwrap().virtual_key(), 0x21);
  }

  #[test]
  fn invalid_shortcuts_are_rejected() {
    for value in [
      "",
      "Ctrl",
      "Win+F12",
      "Ctrl+Ctrl+F12",
      "F12+F13",
      "F12+Ctrl",
      "F25",
      "Ctrl+F0"
    ] {
      assert!(
        value.parse::<UiShortcut>().is_err(),
        "accepted invalid shortcut {value}"
      );
    }
    assert_eq!(
      "Win+F12".parse::<UiShortcut>(),
      Err(UiShortcutParseError::UnsupportedModifier)
    );
  }
}
