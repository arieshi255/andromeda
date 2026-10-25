// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GatheringPointObjectImpl {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase"]
  pub const GATHERING_POINT_OBJECT_IMPL_BASE_OFFSET: usize = 0;
  #[doc = "source-name: GatheringPointObjectImplBase"]
  pub unsafe fn gathering_point_object_impl_base(
    &self
  ) -> crate::native::client::game::object::gathering_point_object_members::GatheringPointObjectImplBase {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GATHERING_POINT_OBJECT_IMPL_BASE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GatheringPointObjectImplBase"]
  pub unsafe fn set_gathering_point_object_impl_base(
    &mut self,
    value: crate::native::client::game::object::gathering_point_object_members::GatheringPointObjectImplBase
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GATHERING_POINT_OBJECT_IMPL_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::object::gathering_point_object_members::gathering_point_object_impl_members::GatheringPointObjectImplVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::object::gathering_point_object_members::gathering_point_object_impl_members::GatheringPointObjectImplVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.EventHandler"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_EVENT_HANDLER_OFFSET: usize = 8;
  #[doc = "source-name: GatheringPointObjectImplBase.EventHandler"]
  pub unsafe fn base_gathering_point_object_impl_base_event_handler_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::GatheringPointEventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Object"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: GatheringPointObjectImplBase.Object"]
  pub unsafe fn base_gathering_point_object_impl_base_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GatheringPointObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.RemainingCount"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_REMAINING_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: GatheringPointObjectImplBase.RemainingCount"]
  pub unsafe fn base_gathering_point_object_impl_base_remaining_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_REMAINING_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk11"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK11_OFFSET: usize = 17;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk11"]
  pub unsafe fn base_gathering_point_object_impl_base_unk11_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK11_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk12"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK12_OFFSET: usize = 18;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk12"]
  pub unsafe fn base_gathering_point_object_impl_base_unk12_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK12_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk13"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK13_OFFSET: usize = 19;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk13"]
  pub unsafe fn base_gathering_point_object_impl_base_unk13_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK13_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk14"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK14_OFFSET: usize = 20;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk14"]
  pub unsafe fn base_gathering_point_object_impl_base_unk14_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK14_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk15"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK15_OFFSET: usize = 21;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk15"]
  pub unsafe fn base_gathering_point_object_impl_base_unk15_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK15_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk16"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK16_OFFSET: usize = 22;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk16"]
  pub unsafe fn base_gathering_point_object_impl_base_unk16_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK16_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.Unk17"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK17_OFFSET: usize = 23;
  #[doc = "source-name: GatheringPointObjectImplBase.Unk17"]
  pub unsafe fn base_gathering_point_object_impl_base_unk17_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_UNK17_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointObjectImpl {
  #[doc = "source-name: GatheringPointObjectImplBase.VirtualTable"]
  pub const BASE_GATHERING_POINT_OBJECT_IMPL_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: GatheringPointObjectImplBase.VirtualTable"]  pub unsafe fn base_gathering_point_object_impl_base_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::object::gathering_point_object_members::gathering_point_object_impl_base_members::GatheringPointObjectImplBaseVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_POINT_OBJECT_IMPL_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GatheringPointObjectImplBase {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::object::gathering_point_object_members::gathering_point_object_impl_base_members::GatheringPointObjectImplBaseVirtualTable,
    #[doc = "source-name: EventHandler"]
    pub event_handler: *mut crate::native::client::game::event::GatheringPointEventHandler,
    #[doc = "source-name: RemainingCount"]
    pub remaining_count: u8,
    #[doc = "source-name: Unk11"]
    pub unk11: u8,
    #[doc = "source-name: Unk12"]
    pub unk12: u8,
    #[doc = "source-name: Unk13"]
    pub unk13: u8,
    #[doc = "source-name: Unk14"]
    pub unk14: u8,
    #[doc = "source-name: Unk15"]
    pub unk15: u8,
    #[doc = "source-name: Unk16"]
    pub unk16: u8,
    #[doc = "source-name: Unk17"]
    pub unk17: u8,
    #[doc = "source-name: Object"]
    pub object: *mut crate::native::client::game::object::GatheringPointObject,
}
