// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExtendArrayData {
  #[doc = "source-name: AtkArrayData"]
  pub atk_array_data: crate::native::component::gui::AtkArrayData,
  #[doc = "source-name: DataArray"]
  pub data_array: *mut *mut core::ffi::c_void
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData.RefCount"]
  pub const BASE_ATK_ARRAY_DATA_REF_COUNT_OFFSET: usize = 32;
  #[doc = "source-name: AtkArrayData.RefCount"]
  pub unsafe fn base_atk_array_data_ref_count_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData.Size"]
  pub const BASE_ATK_ARRAY_DATA_SIZE_OFFSET: usize = 8;
  #[doc = "source-name: AtkArrayData.Size"]
  pub unsafe fn base_atk_array_data_size_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData.SubscribedAddonsCount"]
  pub const BASE_ATK_ARRAY_DATA_SUBSCRIBED_ADDONS_COUNT_OFFSET: usize = 30;
  #[doc = "source-name: AtkArrayData.SubscribedAddonsCount"]
  pub unsafe fn base_atk_array_data_subscribed_addons_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_SUBSCRIBED_ADDONS_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData.Unk1C"]
  pub const BASE_ATK_ARRAY_DATA_UNK1C_OFFSET: usize = 28;
  #[doc = "source-name: AtkArrayData.Unk1C"]
  pub unsafe fn base_atk_array_data_unk1c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_UNK1C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData.Unk1D"]
  pub const BASE_ATK_ARRAY_DATA_UNK1D_OFFSET: usize = 29;
  #[doc = "source-name: AtkArrayData.Unk1D"]
  pub unsafe fn base_atk_array_data_unk1d_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_UNK1D_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData.UpdateState"]
  pub const BASE_ATK_ARRAY_DATA_UPDATE_STATE_OFFSET: usize = 31;
  #[doc = "source-name: AtkArrayData.UpdateState"]
  pub unsafe fn base_atk_array_data_update_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_UPDATE_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayData {
  #[doc = "source-name: AtkArrayData._subscribedAddons"]
  pub const BASE_ATK_ARRAY_DATA__SUBSCRIBED_ADDONS_OFFSET: usize = 12;
  #[doc = "source-name: AtkArrayData._subscribedAddons"]
  pub unsafe fn base_atk_array_data__subscribed_addons_ptr(&self) -> *const [u8; 16] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA__SUBSCRIBED_ADDONS_OFFSET)
      .cast()
  }
}
