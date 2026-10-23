//! Internal contracts for selecting and publishing an optional process adapter.
//!
//! These are Rust contracts inside the runtime build. They are not a DLL ABI:
//! no trait object, pointer, or Rust layout defined here crosses an independently
//! compiled module boundary.

use std::ffi::c_void;
use std::fmt;
use std::mem::size_of;
use std::ptr;
use std::str::FromStr;
use std::sync::Arc;

use andromeda_abi::{AN_STATUS_INVALID_ARGUMENT, AnHeader, AnStatus};

use crate::services::CommonServices;

/// A validated lowercase ASCII namespace identifier.
///
/// Identifiers use dot-separated segments. Each segment starts with a lowercase
/// ASCII letter and may continue with lowercase ASCII letters, digits, `_`, or
/// `-`. This keeps IDs stable for registry and diagnostic use without adding an
/// expanding Rust enum.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GameId(String);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameIdError {
  Empty,
  InvalidSegment,
  InvalidCharacter
}

impl fmt::Display for GameIdError {
  fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
    let message = match self {
      Self::Empty => "identifier must not be empty",
      Self::InvalidSegment => "identifier contains an empty or invalid segment",
      Self::InvalidCharacter => "identifier contains a non-lowercase-ASCII character"
    };
    output.write_str(message)
  }
}

impl std::error::Error for GameIdError {}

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

/// Generic observations collected before an adapter decides whether a build is
/// recognized. `fingerprint` is diagnostic input only; an adapter owns the
/// policy that can turn it into a verified identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessObservation {
  pub executable_name: String,
  pub architecture: String,
  pub fingerprint: Option<String>,
  pub version_hint: Option<String>
}

/// An adapter-owned, verified build identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildIdentity {
  pub game_id: GameId,
  pub version: String,
  pub fingerprint: String
}

/// Opaque adapter-owned version and fingerprint selectors.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GameRequirement {
  pub game_id: Option<GameId>,
  pub version: Option<String>,
  pub fingerprint: Option<String>
}

/// A request sent from an adapter to the host UI boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiRequest {
  OpenMainWindow
}

/// Thread-safe, fire-and-forget UI request boundary.
pub trait UiRequestSink: Send + Sync {
  fn request(&self, request: UiRequest);
}

/// Thread-safe session validation boundary.
///
/// The context is opaque. Implementations must validate ownership and lifetime
/// before using it; this contract never authorizes dereferencing an untrusted
/// pointer in the adapter layer.
pub trait SessionAccess: Send + Sync {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus>;
}

/// Services an adapter may use without receiving private runtime state.
#[derive(Clone)]
pub struct AdapterServices {
  pub memory: CommonServices,
  pub sessions: Arc<dyn SessionAccess>,
  pub ui: Arc<dyn UiRequestSink>
}

impl AdapterServices {
  pub fn new(memory: CommonServices, sessions: Arc<dyn SessionAccess>, ui: Arc<dyn UiRequestSink>) -> Self {
    Self { memory, sessions, ui }
  }
}

/// A validated borrowed view of an interface table.
///
/// This stores only a copied header and an opaque pointer. It does not own or
/// retain the table. The registry/provider must retain the backing allocation
/// and its code for the required process or session lifetime.
/// The view is intentionally not given an unsafe `Send` or `Sync` implementation;
/// the provider controls the table's thread and session-affinity contract.
#[derive(Clone, Copy)]
pub struct InterfaceTable {
  pointer: *const c_void,
  header: AnHeader
}

impl InterfaceTable {
  /// Creates a table view after copying and validating its leading header.
  ///
  /// # Safety
  ///
  /// `pointer` must be non-null, correctly aligned, and point to a readable
  /// `AnHeader` followed by an immutable table whose advertised prefix remains
  /// valid for the process or session lifetime required by its provider. The
  /// caller must retain the backing table and provider/code; this function does
  /// not take ownership, make a copy of the table, or extend its lifetime.
  /// Version compatibility is deliberately not checked here; the registry owns
  /// namespace and version policy.
  pub unsafe fn from_raw(pointer: *const c_void) -> Result<Self, AnStatus> {
    if pointer.is_null() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }

    let header = unsafe { ptr::read(pointer.cast::<AnHeader>()) };
    if header.struct_size < size_of::<AnHeader>() as u32 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }

    Ok(Self { pointer, header })
  }

  /// Returns the opaque backing-table address without transferring ownership.
  pub fn as_ptr(&self) -> *const c_void {
    self.pointer
  }

  pub fn header(&self) -> AnHeader {
    self.header
  }
}

/// A retained provider for one independently versioned interface namespace.
///
/// Providers must validate the session and current availability on every
/// cached callback path, not only during lookup. Their owner must retain the
/// backing table, native hooks, and provider code until callbacks are impossible.
pub trait InterfaceProvider: Send + Sync {
  fn resolve(&self, session_context: *mut c_void) -> Result<InterfaceTable, AnStatus>;
}

/// A registry publication. `major` belongs to this namespace and is independent
/// of the base ABI version; namespace validation and compatibility are registry
/// responsibilities.
pub struct InterfacePublication {
  pub namespace: String,
  pub major: u32,
  pub provider: Arc<dyn InterfaceProvider>
}

/// A verified adapter selected by the runtime.
pub trait ActiveAdapter: Send + Sync {
  fn identity(&self) -> &BuildIdentity;
  fn matches_requirement(&self, requirement: &GameRequirement) -> bool;
  fn interfaces(&self) -> Vec<InterfacePublication>;

  /// Revokes availability for new and cached calls. It must not drop or unload
  /// native hook owners; those remain resident until process exit.
  fn deactivate(&self);

  /// Installs adapter-owned native hooks after the generic hook library is
  /// initialized and before graphics/plugin staging. Implementations must not
  /// unload their hook owners during deactivation.
  fn install_hooks(&self) -> Result<(), AnStatus> {
    Ok(())
  }
}

/// A factory that probes one adapter-owned identity policy.
pub trait AdapterFactory: Send + Sync {
  fn id(&self) -> &GameId;
  fn prepare(&self, observation: &ProcessObservation, services: &AdapterServices) -> ProbeResult;
}

/// Result of an adapter-owned preparation probe.
pub enum ProbeResult {
  Unsupported,
  Candidate { diagnostic: String },
  Verified(Arc<dyn ActiveAdapter>),
  Failed { diagnostic: String }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::atomic::{AtomicU32, Ordering};

  #[test]
  fn ids_are_lowercase_ascii_namespaces() {
    let parsed = "fixture.sandbox".parse::<GameId>().expect("valid ID");
    assert_eq!(parsed.as_str(), "fixture.sandbox");
    assert_eq!(GameId::try_from(parsed.as_str()).unwrap(), parsed);
    assert!("".parse::<GameId>().is_err());
    assert!("Fixture.sandbox".parse::<GameId>().is_err());
    assert!("fixture..sandbox".parse::<GameId>().is_err());
    assert!("fixture.sand box".parse::<GameId>().is_err());
    assert!("fixture.sándbox".parse::<GameId>().is_err());
  }

  #[test]
  fn interface_table_validates_only_null_and_prefix_size() {
    #[repr(C)]
    struct Backing {
      header: AnHeader,
      extension: [u8; 16]
    }

    let backing = Backing {
      header: AnHeader {
        struct_size: size_of::<Backing>() as u32,
        major: 41,
        minor: 7
      },
      extension: [0; 16]
    };
    let table = unsafe { InterfaceTable::from_raw((&backing as *const Backing).cast()) }.expect("valid table");
    assert_eq!(table.header().major, 41);
    assert_eq!(table.header().minor, 7);
    assert_eq!(table.header().struct_size, size_of::<Backing>() as u32);
    assert!(!table.as_ptr().is_null());

    let short = AnHeader {
      struct_size: (size_of::<AnHeader>() as u32).saturating_sub(1),
      major: 41,
      minor: 7
    };
    assert!(matches!(
      unsafe { InterfaceTable::from_raw((&short as *const AnHeader).cast()) },
      Err(AN_STATUS_INVALID_ARGUMENT)
    ));
    assert!(matches!(
      unsafe { InterfaceTable::from_raw(ptr::null()) },
      Err(AN_STATUS_INVALID_ARGUMENT)
    ));
  }

  struct FixtureProvider {
    pointer: usize,
    resolves: AtomicU32
  }

  impl InterfaceProvider for FixtureProvider {
    fn resolve(&self, _session_context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
      self.resolves.fetch_add(1, Ordering::Relaxed);
      unsafe { InterfaceTable::from_raw(self.pointer as *const c_void) }
    }
  }

  #[test]
  fn publication_version_is_independent_from_table_version() {
    #[repr(C)]
    struct Backing {
      header: AnHeader
    }

    let backing = Box::new(Backing {
      header: AnHeader {
        struct_size: size_of::<Backing>() as u32,
        major: 99,
        minor: 3
      }
    });
    let provider = Arc::new(FixtureProvider {
      pointer: (&*backing as *const Backing) as usize,
      resolves: AtomicU32::new(0)
    });
    let publication = InterfacePublication {
      namespace: "fixture.sandbox.interface".to_owned(),
      major: 4,
      provider: provider.clone()
    };
    let table = publication.provider.resolve(ptr::null_mut()).expect("fixture table");
    assert_eq!(publication.namespace, "fixture.sandbox.interface");
    assert_eq!(publication.major, 4);
    assert_eq!(table.header().major, 99);
    assert_eq!(provider.resolves.load(Ordering::Relaxed), 1);
  }
}
