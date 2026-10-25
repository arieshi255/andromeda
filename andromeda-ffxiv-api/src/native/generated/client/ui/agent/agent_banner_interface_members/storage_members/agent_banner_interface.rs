// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterData {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Name1"]
  pub name1: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Name2"]
  pub name2: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkString1"]
  pub unk_string1: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkString2"]
  pub unk_string2: crate::native::client::system::string::Utf8String,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Job"]
  pub job: crate::native::client::system::string::Utf8String,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: WorldId"]
  pub world_id: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: UnkString3"]
  pub unk_string3: crate::native::client::system::string::Utf8String,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: CharaView"]
  pub chara_view: crate::native::client::ui::misc::CharaViewPortrait,
  pub __pad_5: [u8; 112],
  #[doc = "source-name: Title"]
  pub title: crate::native::client::system::string::Utf8String,
  pub __pad_6: [u8; 8],
  #[doc = "source-name: SomePointer"]
  pub some_pointer: *mut core::ffi::c_void,
  pub __tail: [u8; 8]
}
