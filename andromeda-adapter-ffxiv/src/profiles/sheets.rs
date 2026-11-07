//! Supported compiled sheet bundle; deliberately contains no game-data revision.
pub const INPUT_MANIFEST_SHA256: &str = "f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f";
pub const API_MAJOR: u16 = 1;
pub const API_MINOR: u16 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SheetImplementation {
  Pinned,
  Recovered33
}

impl SheetImplementation {
  pub fn select(manifest: &str) -> Option<Self> {
    match manifest {
      INPUT_MANIFEST_SHA256 => Some(Self::Pinned),
      andromeda_ffxiv_api::data_abi::RECOVERED_33_SHEET_SCHEMA => Some(Self::Recovered33),
      _ => None
    }
  }
}
