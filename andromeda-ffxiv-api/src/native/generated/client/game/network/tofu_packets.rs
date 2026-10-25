// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TofuConfirmationPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuConfirmationPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TofuConfirmationPacketBytes {
  pub __storage: [u8; 9]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuConfirmationPacketBytes {
  pub const SOURCE_EXTENT: usize = 9;
  pub const SOURCE_STRIDE: usize = 9;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuConfirmationPacketBytes {
  #[doc = "source-name: BoardIndexInFolder"]
  pub const BOARD_INDEX_IN_FOLDER_OFFSET: usize = 8;
  #[doc = "source-name: BoardIndexInFolder"]
  pub fn board_index_in_folder(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::BOARD_INDEX_IN_FOLDER_OFFSET..Self::BOARD_INDEX_IN_FOLDER_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BoardIndexInFolder"]
  pub fn set_board_index_in_folder(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BOARD_INDEX_IN_FOLDER_OFFSET..Self::BOARD_INDEX_IN_FOLDER_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuConfirmationPacketBytes {
  #[doc = "source-name: ReceiverContentId"]
  pub const RECEIVER_CONTENT_ID_OFFSET: usize = 0;
  #[doc = "source-name: ReceiverContentId"]
  pub fn receiver_content_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::RECEIVER_CONTENT_ID_OFFSET..Self::RECEIVER_CONTENT_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ReceiverContentId"]
  pub fn set_receiver_content_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::RECEIVER_CONTENT_ID_OFFSET..Self::RECEIVER_CONTENT_ID_OFFSET + 8)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TofuRealTimeUpdatePacket {
  #[doc = "source-name: Checksum"]
  pub checksum: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Unk8"]
  pub unk8: u32,
  #[doc = "source-name: UnkC"]
  pub unk_c: u32,
  #[doc = "source-name: Unk10"]
  pub unk10: u8,
  #[doc = "source-name: Unk11"]
  pub unk11: u8,
  pub __tail: [u8; 46]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TofuStartSharingPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TofuStartSharingPacketBytes {
  pub __storage: [u8; 1178]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  pub const SOURCE_EXTENT: usize = 1178;
  pub const SOURCE_STRIDE: usize = 1178;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: BoardContent"]
  pub const BOARD_CONTENT_OFFSET: usize = 16;
  #[doc = "source-name: BoardContent"]
  pub fn board_content(&self) -> Option<crate::native::client::ui::misc::TofuPackedBoard> {
    let bytes = self
      .__storage
      .get(Self::BOARD_CONTENT_OFFSET..Self::BOARD_CONTENT_OFFSET + 1040)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BoardContent"]
  pub fn set_board_content(&mut self, value: crate::native::client::ui::misc::TofuPackedBoard) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BOARD_CONTENT_OFFSET..Self::BOARD_CONTENT_OFFSET + 1040)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: BoardIndexInSharedFolder"]
  pub const BOARD_INDEX_IN_SHARED_FOLDER_OFFSET: usize = 1176;
  #[doc = "source-name: BoardIndexInSharedFolder"]
  pub fn board_index_in_shared_folder(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::BOARD_INDEX_IN_SHARED_FOLDER_OFFSET..Self::BOARD_INDEX_IN_SHARED_FOLDER_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BoardIndexInSharedFolder"]
  pub fn set_board_index_in_shared_folder(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BOARD_INDEX_IN_SHARED_FOLDER_OFFSET..Self::BOARD_INDEX_IN_SHARED_FOLDER_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: Checksum"]
  pub const CHECKSUM_OFFSET: usize = 8;
  #[doc = "source-name: Checksum"]
  pub fn checksum(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::CHECKSUM_OFFSET..Self::CHECKSUM_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Checksum"]
  pub fn set_checksum(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::CHECKSUM_OFFSET..Self::CHECKSUM_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: SenderContentId"]
  pub const SENDER_CONTENT_ID_OFFSET: usize = 0;
  #[doc = "source-name: SenderContentId"]
  pub fn sender_content_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::SENDER_CONTENT_ID_OFFSET..Self::SENDER_CONTENT_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SenderContentId"]
  pub fn set_sender_content_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SENDER_CONTENT_ID_OFFSET..Self::SENDER_CONTENT_ID_OFFSET + 8)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: TotalBoardsInSharedFolder"]
  pub const TOTAL_BOARDS_IN_SHARED_FOLDER_OFFSET: usize = 1177;
  #[doc = "source-name: TotalBoardsInSharedFolder"]
  pub fn total_boards_in_shared_folder(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::TOTAL_BOARDS_IN_SHARED_FOLDER_OFFSET..Self::TOTAL_BOARDS_IN_SHARED_FOLDER_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TotalBoardsInSharedFolder"]
  pub fn set_total_boards_in_shared_folder(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TOTAL_BOARDS_IN_SHARED_FOLDER_OFFSET..Self::TOTAL_BOARDS_IN_SHARED_FOLDER_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: _boardName"]
  pub const _BOARD_NAME_OFFSET: usize = 1116;
  #[doc = "source-name: _boardName"]
  pub fn _board_name(&self) -> Option<[u8; 60]> {
    let bytes = self
      .__storage
      .get(Self::_BOARD_NAME_OFFSET..Self::_BOARD_NAME_OFFSET + 60)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _boardName"]
  pub fn set__board_name(&mut self, value: [u8; 60]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_BOARD_NAME_OFFSET..Self::_BOARD_NAME_OFFSET + 60)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuStartSharingPacketBytes {
  #[doc = "source-name: _folderName"]
  pub const _FOLDER_NAME_OFFSET: usize = 1056;
  #[doc = "source-name: _folderName"]
  pub fn _folder_name(&self) -> Option<[u8; 60]> {
    let bytes = self
      .__storage
      .get(Self::_FOLDER_NAME_OFFSET..Self::_FOLDER_NAME_OFFSET + 60)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _folderName"]
  pub fn set__folder_name(&mut self, value: [u8; 60]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_FOLDER_NAME_OFFSET..Self::_FOLDER_NAME_OFFSET + 60)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TofuStopSharingPacket {
  pub __tail: [u8; 16]
}
