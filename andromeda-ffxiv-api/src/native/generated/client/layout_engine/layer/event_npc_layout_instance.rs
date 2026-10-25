// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventNpcLayoutInstance {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance"]
  pub const CHARACTER_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterLayoutInstance"]
  pub unsafe fn character_layout_instance(
    &self
  ) -> crate::native::client::layout_engine::layer::CharacterLayoutInstance {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARACTER_LAYOUT_INSTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharacterLayoutInstance"]
  pub unsafe fn set_character_layout_instance(
    &mut self,
    value: crate::native::client::layout_engine::layer::CharacterLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: Unk80"]
  pub const UNK80_OFFSET: usize = 128;
  #[doc = "source-name: Unk80"]
  pub unsafe fn unk80(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK80_OFFSET).cast())
  }
  #[doc = "source-name: Unk80"]
  pub unsafe fn set_unk80(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK80_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: Unk81"]
  pub const UNK81_OFFSET: usize = 129;
  #[doc = "source-name: Unk81"]
  pub unsafe fn unk81(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK81_OFFSET).cast())
  }
  #[doc = "source-name: Unk81"]
  pub unsafe fn set_unk81(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK81_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: Unk82"]
  pub const UNK82_OFFSET: usize = 130;
  #[doc = "source-name: Unk82"]
  pub unsafe fn unk82(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK82_OFFSET).cast())
  }
  #[doc = "source-name: Unk82"]
  pub unsafe fn set_unk82(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK82_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::event_npc_layout_instance_members::EventNpcLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::event_npc_layout_instance_members::EventNpcLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.BaseId"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_BASE_ID_OFFSET: usize = 112;
  #[doc = "source-name: CharacterLayoutInstance.BaseId"]
  pub unsafe fn base_character_layout_instance_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Character"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_CHARACTER_OFFSET: usize = 48;
  #[doc = "source-name: CharacterLayoutInstance.Character"]
  pub unsafe fn base_character_layout_instance_character_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_CHARACTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Flags1"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: CharacterLayoutInstance.Flags1"]
  pub unsafe fn base_character_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Flags2"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: CharacterLayoutInstance.Flags2"]
  pub unsafe fn base_character_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Flags3"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: CharacterLayoutInstance.Flags3"]
  pub unsafe fn base_character_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.ILayoutInstance"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterLayoutInstance.ILayoutInstance"]
  pub unsafe fn base_character_layout_instance_i_layout_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::ILayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Id"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: CharacterLayoutInstance.Id"]
  pub unsafe fn base_character_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.IndexInPool"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: CharacterLayoutInstance.IndexInPool"]
  pub unsafe fn base_character_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.IndexInPrefab"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: CharacterLayoutInstance.IndexInPrefab"]
  pub unsafe fn base_character_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Layer"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: CharacterLayoutInstance.Layer"]
  pub unsafe fn base_character_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Layout"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: CharacterLayoutInstance.Layout"]
  pub unsafe fn base_character_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.NameId"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_NAME_ID_OFFSET: usize = 116;
  #[doc = "source-name: CharacterLayoutInstance.NameId"]
  pub unsafe fn base_character_layout_instance_name_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_NAME_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.QuantizedPosition"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_QUANTIZED_POSITION_OFFSET: usize = 56;
  #[doc = "source-name: CharacterLayoutInstance.QuantizedPosition"]
  pub unsafe fn base_character_layout_instance_quantized_position_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::layer::QuantizedCharacterPosition {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_QUANTIZED_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.SubId"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: CharacterLayoutInstance.SubId"]
  pub unsafe fn base_character_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Transform"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_TRANSFORM_OFFSET: usize = 64;
  #[doc = "source-name: CharacterLayoutInstance.Transform"]
  pub unsafe fn base_character_layout_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::Transform {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.Unk78"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_UNK78_OFFSET: usize = 120;
  #[doc = "source-name: CharacterLayoutInstance.Unk78"]
  pub unsafe fn base_character_layout_instance_unk78_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_UNK78_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventNpcLayoutInstance {
  #[doc = "source-name: CharacterLayoutInstance.VirtualTable"]
  pub const BASE_CHARACTER_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterLayoutInstance.VirtualTable"]  pub unsafe fn base_character_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::character_layout_instance_members::CharacterLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
