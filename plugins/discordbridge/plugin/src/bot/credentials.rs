//! Runtime bot-token wrapper for the upstream plaintext configuration policy.
//!
//! The token is intentionally persisted as plaintext in `config.json` by
//! `storage::SecureStore`; this type only keeps the loaded value redacted from
//! formatting/serialization and wipes its owned buffer on drop. Webhook IDs
//! are metadata and webhook tokens have no representation here.

use super::storage::{SecureStore, StorageError};

#[derive(Clone)]
pub struct Credentials {
  bot_token: String
}

impl Credentials {
  pub fn new(bot_token: impl Into<String>) -> Result<Self, CredentialError> {
    let value = Self { bot_token: bot_token.into() };
    validate_token(&value.bot_token)?;
    Ok(value)
  }

  pub fn bot_token(&self) -> &str { &self.bot_token }
}

impl Drop for Credentials {
  fn drop(&mut self) {
    unsafe {
      for byte in std::slice::from_raw_parts_mut(self.bot_token.as_mut_ptr(), self.bot_token.len()) {
        std::ptr::write_volatile(byte, 0);
      }
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CredentialError {
  Unavailable,
  NotFound,
  InvalidConfig,
  TooLarge,
  StorageFailed
}

impl std::fmt::Display for CredentialError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Self::Unavailable => "bot configuration storage unavailable",
      Self::NotFound => "bot configuration not found",
      Self::InvalidConfig => "bot configuration is invalid",
      Self::TooLarge => "bot configuration is too large",
      Self::StorageFailed => "bot configuration storage failed"
    })
  }
}

impl std::error::Error for CredentialError {}

fn validate_token(value: &str) -> Result<(), CredentialError> {
  if value.is_empty() || value.len() > 4096 || value.chars().any(|c| c.is_control()) {
    Err(CredentialError::InvalidConfig)
  } else {
    Ok(())
  }
}

pub struct CredentialStore {
  store: SecureStore
}

impl CredentialStore {
  pub fn open() -> Result<Self, CredentialError> {
    Ok(Self { store: SecureStore::open().map_err(map_storage_error)? })
  }

  pub fn load(&self) -> Result<Credentials, CredentialError> {
    let document = self.store.load().map_err(map_storage_error)?;
    Credentials::new(document.bot_token()).map_err(|_| CredentialError::InvalidConfig)
  }

  #[cfg(test)]
  pub(crate) fn from_store(store: SecureStore) -> Self { Self { store } }
}

fn map_storage_error(error: StorageError) -> CredentialError {
  match error {
    StorageError::Unavailable => CredentialError::Unavailable,
    StorageError::NotFound => CredentialError::NotFound,
    StorageError::InvalidConfig | StorageError::InsecurePath => CredentialError::InvalidConfig,
    StorageError::TooLarge => CredentialError::TooLarge,
    StorageError::Io => CredentialError::StorageFailed
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn runtime_wrapper_rejects_empty_token() {
    assert!(matches!(Credentials::new(""), Err(CredentialError::InvalidConfig)));
  }
}
