// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MateriaTrade {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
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
impl MateriaTrade {
  #[doc = "source-name: Container1"]
  pub const CONTAINER1_OFFSET: usize = 16;
  #[doc = "source-name: Container1"]
  pub unsafe fn container1(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER1_OFFSET).cast())
  }
  #[doc = "source-name: Container1"]
  pub unsafe fn set_container1(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Container2"]
  pub const CONTAINER2_OFFSET: usize = 20;
  #[doc = "source-name: Container2"]
  pub unsafe fn container2(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER2_OFFSET).cast())
  }
  #[doc = "source-name: Container2"]
  pub unsafe fn set_container2(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Container3"]
  pub const CONTAINER3_OFFSET: usize = 24;
  #[doc = "source-name: Container3"]
  pub unsafe fn container3(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER3_OFFSET).cast())
  }
  #[doc = "source-name: Container3"]
  pub unsafe fn set_container3(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Container4"]
  pub const CONTAINER4_OFFSET: usize = 28;
  #[doc = "source-name: Container4"]
  pub unsafe fn container4(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER4_OFFSET).cast())
  }
  #[doc = "source-name: Container4"]
  pub unsafe fn set_container4(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Container5"]
  pub const CONTAINER5_OFFSET: usize = 32;
  #[doc = "source-name: Container5"]
  pub unsafe fn container5(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER5_OFFSET).cast())
  }
  #[doc = "source-name: Container5"]
  pub unsafe fn set_container5(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: MateriaId1"]
  pub const MATERIA_ID1_OFFSET: usize = 36;
  #[doc = "source-name: MateriaId1"]
  pub unsafe fn materia_id1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_ID1_OFFSET).cast())
  }
  #[doc = "source-name: MateriaId1"]
  pub unsafe fn set_materia_id1(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIA_ID1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: MateriaId2"]
  pub const MATERIA_ID2_OFFSET: usize = 38;
  #[doc = "source-name: MateriaId2"]
  pub unsafe fn materia_id2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_ID2_OFFSET).cast())
  }
  #[doc = "source-name: MateriaId2"]
  pub unsafe fn set_materia_id2(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIA_ID2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: MateriaId3"]
  pub const MATERIA_ID3_OFFSET: usize = 40;
  #[doc = "source-name: MateriaId3"]
  pub unsafe fn materia_id3(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_ID3_OFFSET).cast())
  }
  #[doc = "source-name: MateriaId3"]
  pub unsafe fn set_materia_id3(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIA_ID3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: MateriaId4"]
  pub const MATERIA_ID4_OFFSET: usize = 42;
  #[doc = "source-name: MateriaId4"]
  pub unsafe fn materia_id4(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_ID4_OFFSET).cast())
  }
  #[doc = "source-name: MateriaId4"]
  pub unsafe fn set_materia_id4(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIA_ID4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: MateriaId5"]
  pub const MATERIA_ID5_OFFSET: usize = 44;
  #[doc = "source-name: MateriaId5"]
  pub unsafe fn materia_id5(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_ID5_OFFSET).cast())
  }
  #[doc = "source-name: MateriaId5"]
  pub unsafe fn set_materia_id5(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIA_ID5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Quantity1"]
  pub const QUANTITY1_OFFSET: usize = 48;
  #[doc = "source-name: Quantity1"]
  pub unsafe fn quantity1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY1_OFFSET).cast())
  }
  #[doc = "source-name: Quantity1"]
  pub unsafe fn set_quantity1(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUANTITY1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Quantity2"]
  pub const QUANTITY2_OFFSET: usize = 52;
  #[doc = "source-name: Quantity2"]
  pub unsafe fn quantity2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY2_OFFSET).cast())
  }
  #[doc = "source-name: Quantity2"]
  pub unsafe fn set_quantity2(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUANTITY2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Quantity3"]
  pub const QUANTITY3_OFFSET: usize = 56;
  #[doc = "source-name: Quantity3"]
  pub unsafe fn quantity3(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY3_OFFSET).cast())
  }
  #[doc = "source-name: Quantity3"]
  pub unsafe fn set_quantity3(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUANTITY3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Quantity4"]
  pub const QUANTITY4_OFFSET: usize = 60;
  #[doc = "source-name: Quantity4"]
  pub unsafe fn quantity4(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY4_OFFSET).cast())
  }
  #[doc = "source-name: Quantity4"]
  pub unsafe fn set_quantity4(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUANTITY4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: Quantity5"]
  pub const QUANTITY5_OFFSET: usize = 64;
  #[doc = "source-name: Quantity5"]
  pub unsafe fn quantity5(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY5_OFFSET).cast())
  }
  #[doc = "source-name: Quantity5"]
  pub unsafe fn set_quantity5(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUANTITY5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::ui::materia_trade_members::MateriaTradeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::materia_trade_members::MateriaTradeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: _containers"]
  pub const _CONTAINERS_OFFSET: usize = 16;
  #[doc = "source-name: _containers"]
  pub unsafe fn _containers(&self) -> [crate::native::client::game::InventoryType; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CONTAINERS_OFFSET).cast())
  }
  #[doc = "source-name: _containers"]
  pub unsafe fn set__containers(&mut self, value: [crate::native::client::game::InventoryType; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_CONTAINERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: _quantities"]
  pub const _QUANTITIES_OFFSET: usize = 48;
  #[doc = "source-name: _quantities"]
  pub unsafe fn _quantities(&self) -> [u32; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUANTITIES_OFFSET).cast())
  }
  #[doc = "source-name: _quantities"]
  pub unsafe fn set__quantities(&mut self, value: [u32; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_QUANTITIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 36;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(&self) -> [u16; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(&mut self, value: [u16; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MateriaTrade {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
