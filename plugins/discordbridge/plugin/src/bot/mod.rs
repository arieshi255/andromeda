pub mod credentials;
pub mod gateway;
pub mod http;
pub mod ingress;
pub mod storage;
pub mod worker;

/// Validate local activation inputs without starting a runtime or transport.
/// The secure store currently fails closed while its pathname/identity
/// publication gate is unresolved, making this the bot feature's hold point.
#[cfg(not(feature = "fixture"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ActivationError {
  Unavailable,
  InvalidConfig,
  Disabled,
  Credentials
}

#[cfg(not(feature = "fixture"))]
pub(crate) fn validate_local_activation() -> Result<(), ActivationError> {
  let store = storage::SecureStore::open().map_err(|_| ActivationError::Unavailable)?;
  let config = store.load_config().map_err(|_| ActivationError::InvalidConfig)?;
  if !config.enabled {
    return Err(ActivationError::Disabled);
  }
  let credentials = credentials::CredentialStore::open().map_err(|_| ActivationError::Unavailable)?;
  credentials.load().map_err(|_| ActivationError::Credentials)?;
  Ok(())
}
