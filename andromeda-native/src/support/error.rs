//! Errors shared by the native binding foundation.

use core::fmt;

use super::binding::BindingError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProviderError {
  ReadFailed,
  ScanFailed,
  Unavailable,
  /// The provider has not selected a reviewed profile or admission owner.
  NotReady
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContextError {
  Provider(ProviderError),
  StaleGeneration,
  IdentityChanged,
  NullAddress,
  TargetOutsideDomain,
  NotReadable,
  NotExecutable,
  AmbiguousSignature,
  SignatureNotFound,
  Relative(RelativeError),
  Binding(BindingError),
  InvalidStaticAddress,
  InvalidVirtualObject,
  VtableSlotOverflow
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelativeError {
  ReadFailed,
  AddressOverflow,
  NegativeAddress
}

impl From<ProviderError> for ContextError {
  fn from(value: ProviderError) -> Self {
    Self::Provider(value)
  }
}

impl From<BindingError> for ContextError {
  fn from(value: BindingError) -> Self {
    Self::Binding(value)
  }
}

impl fmt::Display for ProviderError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "native provider error: {self:?}")
  }
}

impl fmt::Display for RelativeError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "relative target error: {self:?}")
  }
}

impl fmt::Display for ContextError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "native execution context error: {self:?}")
  }
}
