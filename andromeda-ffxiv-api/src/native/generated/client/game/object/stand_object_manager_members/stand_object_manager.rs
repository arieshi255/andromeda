// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterEntry {
  #[doc = "source-name: Character"]
  pub character: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: ObjectKind"]
  pub object_kind: crate::native::client::game::object::ObjectKind,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Index"]
  pub index: u16,
  #[doc = "source-name: MemoryIndex"]
  pub memory_index: u16
}
