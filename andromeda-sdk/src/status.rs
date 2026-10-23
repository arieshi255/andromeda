use andromeda_abi::{
  self as abi, AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT,
  AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_UNSUPPORTED,
  AN_STATUS_VERSION, AnStatus
};

/// A status returned by the C ABI. Unknown numeric values remain errors and are
/// preserved for diagnostics rather than being guessed at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Status(pub AnStatus);

impl Status {
  pub const fn raw(self) -> AnStatus {
    self.0
  }

  pub const fn is_known(self) -> bool {
    matches!(
      self.0,
      AN_OK |
        AN_STATUS_INVALID_ARGUMENT |
        AN_STATUS_UNSUPPORTED |
        AN_STATUS_VERSION |
        AN_STATUS_BUFFER_TOO_SMALL |
        AN_STATUS_STALE |
        AN_STATUS_REVOKED |
        AN_STATUS_NOT_READY |
        AN_STATUS_NOT_FOUND |
        AN_STATUS_AMBIGUOUS |
        abi::AN_STATUS_PARTIAL |
        AN_STATUS_FAULT
    )
  }
}

pub type Result<T> = core::result::Result<T, Status>;

pub(crate) fn result_from_status(status: AnStatus) -> Result<()> {
  if status == AN_OK { Ok(()) } else { Err(Status(status)) }
}

pub(crate) fn invalid() -> Status {
  Status(AN_STATUS_INVALID_ARGUMENT)
}

pub(crate) fn unsupported() -> Status {
  Status(AN_STATUS_UNSUPPORTED)
}

pub(crate) fn table_version_error() -> Status {
  Status(AN_STATUS_VERSION)
}
