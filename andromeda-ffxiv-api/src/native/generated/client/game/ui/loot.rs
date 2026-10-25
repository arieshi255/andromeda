// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Loot {
  pub __storage: [u8; 1760]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: SelectedIndex"]
  pub const SELECTED_INDEX_OFFSET: usize = 1104;
  #[doc = "source-name: SelectedIndex"]
  pub unsafe fn selected_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedIndex"]
  pub unsafe fn set_selected_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: UnkObjectId"]
  pub const UNK_OBJECT_ID_OFFSET: usize = 1112;
  #[doc = "source-name: UnkObjectId"]
  pub unsafe fn unk_object_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_OBJECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkObjectId"]
  pub unsafe fn set_unk_object_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_OBJECT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: UnkObjectId2"]
  pub const UNK_OBJECT_ID2_OFFSET: usize = 1720;
  #[doc = "source-name: UnkObjectId2"]
  pub unsafe fn unk_object_id2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_OBJECT_ID2_OFFSET).cast())
  }
  #[doc = "source-name: UnkObjectId2"]
  pub unsafe fn set_unk_object_id2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_OBJECT_ID2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::ui::loot_members::LootVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::loot_members::LootVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 16;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::game::ui::LootItem; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::game::ui::LootItem; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Loot {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LootItem {
  #[doc = "source-name: ChestObjectId"]
  pub chest_object_id: u32,
  #[doc = "source-name: ChestItemIndex"]
  pub chest_item_index: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: ItemCount"]
  pub item_count: u16,
  #[doc = "source-name: _materia"]
  pub _materia: [crate::native::client::game::ui::LootItemMateria; 5],
  #[doc = "source-name: _glamourStainIds"]
  pub _glamour_stain_ids: [u8; 2],
  pub __pad_0: [u8; 2],
  #[doc = "source-name: GlamourItemId"]
  pub glamour_item_id: u32,
  #[doc = "source-name: RollState"]
  pub roll_state: crate::native::client::game::ui::RollState,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: RollResult"]
  pub roll_result: crate::native::client::game::ui::RollResult,
  #[doc = "source-name: RollValue"]
  pub roll_value: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: Time"]
  pub time: f32,
  #[doc = "source-name: MaxTime"]
  pub max_time: f32,
  #[doc = "source-name: WeeklyLootItem"]
  pub weekly_loot_item: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: LootMode"]
  pub loot_mode: crate::native::client::game::ui::LootMode,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct LootItemMateria {
  #[doc = "source-name: MateriaId"]
  pub materia_id: u8,
  #[doc = "source-name: MateriaGrade"]
  pub materia_grade: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LootMode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootMode {
  #[doc = "source-name: GreedOnly"]
  pub const GREED_ONLY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootMode {
  #[doc = "source-name: LootMasterGreedOnly"]
  pub const LOOT_MASTER_GREED_ONLY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootMode {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootMode {
  #[doc = "source-name: Unavailable"]
  pub const UNAVAILABLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootMode {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootMode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RollResult(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  #[doc = "source-name: Awarded"]
  pub const AWARDED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  #[doc = "source-name: Greeded"]
  pub const GREEDED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  #[doc = "source-name: Needed"]
  pub const NEEDED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  #[doc = "source-name: Passed"]
  pub const PASSED: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  #[doc = "source-name: UnAwarded"]
  pub const UN_AWARDED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollResult {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RollState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  #[doc = "source-name: Rolled"]
  pub const ROLLED: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  #[doc = "source-name: Unavailable"]
  pub const UNAVAILABLE: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  #[doc = "source-name: UpToGreed"]
  pub const UP_TO_GREED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  #[doc = "source-name: UpToNeed"]
  pub const UP_TO_NEED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  #[doc = "source-name: UpToPass"]
  pub const UP_TO_PASS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RollState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Loot {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_b76a788a78<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_b76a788a7875>()?;
    __andromeda_prepared.revalidate(context)
  }
}