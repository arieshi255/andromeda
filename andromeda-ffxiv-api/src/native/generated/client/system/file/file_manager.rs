// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.System.File.FileManager: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FileManager;
pub struct FileManagerView<'a> {
  bytes: &'a [u8]
}
impl<'a> FileManagerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field FileThread at source offset 56; provenance: FFXIVClientStructs/FFXIV/Client/System/File/FileManager.cs
impl<'a> FileManagerView<'a> {
  pub fn file_thread(&self) -> Option<*mut crate::native::client::system::file::FileThread> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
