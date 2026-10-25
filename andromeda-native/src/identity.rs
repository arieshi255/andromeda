//! Exact, game-neutral build identity and profile selection.

use std::{fmt, str::FromStr};

use crate::support::BindingProfile;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GameId(String);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameIdError {
  Empty,
  InvalidSegment,
  InvalidCharacter
}

impl GameId {
  pub fn new(value: impl AsRef<str>) -> Result<Self, GameIdError> {
    let value = value.as_ref();
    if value.is_empty() {
      return Err(GameIdError::Empty);
    }
    for segment in value.split('.') {
      let mut characters = segment.chars();
      let first = characters.next().ok_or(GameIdError::InvalidSegment)?;
      if !first.is_ascii_lowercase() {
        return Err(if first.is_ascii() {
          GameIdError::InvalidSegment
        } else {
          GameIdError::InvalidCharacter
        });
      }
      if characters.any(|character| {
        !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_' || character == '-')
      }) {
        return Err(GameIdError::InvalidCharacter);
      }
    }
    Ok(Self(value.to_owned()))
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl AsRef<str> for GameId {
  fn as_ref(&self) -> &str {
    self.as_str()
  }
}

impl fmt::Display for GameId {
  fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
    output.write_str(self.as_str())
  }
}

impl fmt::Display for GameIdError {
  fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
    output.write_str(match self {
      Self::Empty => "identifier must not be empty",
      Self::InvalidSegment => "identifier contains an empty or invalid segment",
      Self::InvalidCharacter => "identifier contains a non-lowercase-ASCII character"
    })
  }
}

impl std::error::Error for GameIdError {}

impl FromStr for GameId {
  type Err = GameIdError;

  fn from_str(value: &str) -> Result<Self, Self::Err> {
    Self::new(value)
  }
}

impl TryFrom<&str> for GameId {
  type Error = GameIdError;

  fn try_from(value: &str) -> Result<Self, Self::Error> {
    Self::new(value)
  }
}

impl TryFrom<String> for GameId {
  type Error = GameIdError;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    Self::new(value)
  }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct TargetIdentity {
  pub module: String,
  pub architecture: String
}

impl TargetIdentity {
  pub fn new(module: impl Into<String>, architecture: impl Into<String>) -> Self {
    Self {
      module: module.into(),
      architecture: architecture.into()
    }
  }
}

/// Exact selection input. Version strings are deliberately absent: adapters
/// may retain opaque version labels for diagnostics, but they never establish
/// trust or select a profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenericBuildFingerprint {
  pub game_id: GameId,
  pub target: TargetIdentity,
  pub digest: [u8; 32]
}

#[derive(Debug)]
pub struct GenericBuildProfile {
  pub fingerprint: GenericBuildFingerprint,
  pub opaque_version: Option<String>,
  pub bindings: &'static BindingProfile
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfileSelectionError {
  UnknownBuild,
  AmbiguousBuild,
  InvalidProfile
}

/// Selects exactly one reviewed profile. Empty catalogs and unknown builds
/// fail closed; no basename, architecture, or version fallback exists.
pub fn select_profile<'a>(
  profiles: &'a [GenericBuildProfile],
  fingerprint: &GenericBuildFingerprint
) -> Result<&'a GenericBuildProfile, ProfileSelectionError> {
  let mut selected = None;
  for profile in profiles {
    if profile.bindings.validate().is_err() {
      return Err(ProfileSelectionError::InvalidProfile);
    }
    if &profile.fingerprint == fingerprint {
      if selected.is_some() {
        return Err(ProfileSelectionError::AmbiguousBuild);
      }
      selected = Some(profile);
    }
  }
  selected.ok_or(ProfileSelectionError::UnknownBuild)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::support::{
    AbiContract, BindingEntry, BindingId, BindingProfile, BindingRoute, CallingConvention, DirectRoute, HiddenReturn,
    LayoutContract, ReceiverPlacement, Signature, TargetDomain, ValueCarrier
  };

  const ID: BindingId = BindingId::new("fixture", "Thing", "value", "() -> u32");
  const ABI: AbiContract = AbiContract::new(
    CallingConvention::Win64,
    ReceiverPlacement::None,
    HiddenReturn::None,
    &[],
    ValueCarrier::Integer(32)
  );
  const LAYOUT: LayoutContract = LayoutContract::new(1, 4, 4, 4);
  const ENTRY: BindingEntry = BindingEntry::new(
    ID,
    ABI,
    LAYOUT,
    BindingRoute::Direct(DirectRoute {
      module_id: 1,
      signature: Signature::new(b"\x90", b"\x01"),
      domain: TargetDomain::MainExecutable
    })
  );
  static ENTRIES: &[BindingEntry] = &[ENTRY];
  static PROFILE: BindingProfile = BindingProfile::new(1, ENTRIES);

  fn fingerprint(game: &str, digest: u8) -> GenericBuildFingerprint {
    GenericBuildFingerprint {
      game_id: GameId::new(game).unwrap(),
      target: TargetIdentity::new("game.exe", "x86_64-windows"),
      digest: [digest; 32]
    }
  }

  #[test]
  fn selection_requires_exact_game_target_and_digest() {
    let first = fingerprint("game.one", 1);
    let second = fingerprint("game.two", 2);
    let profiles = [
      GenericBuildProfile {
        fingerprint: first.clone(),
        opaque_version: Some("opaque".into()),
        bindings: &PROFILE
      },
      GenericBuildProfile {
        fingerprint: second.clone(),
        opaque_version: None,
        bindings: &PROFILE
      }
    ];
    assert_eq!(select_profile(&profiles, &first).unwrap().fingerprint, first);
    assert!(matches!(
      select_profile(&profiles, &fingerprint("game.one", 3)),
      Err(ProfileSelectionError::UnknownBuild)
    ));
    assert!(matches!(
      select_profile(&[], &second),
      Err(ProfileSelectionError::UnknownBuild)
    ));
  }
}
