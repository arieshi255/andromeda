// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct NamePlateNumberArray {
  pub __storage: [u8; 4224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: ActiveNamePlateCount"]
  pub const ACTIVE_NAME_PLATE_COUNT_OFFSET: usize = 0;
  #[doc = "source-name: ActiveNamePlateCount"]
  pub unsafe fn active_name_plate_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_NAME_PLATE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ActiveNamePlateCount"]
  pub unsafe fn set_active_name_plate_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_NAME_PLATE_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: DisableFixedFontResolution"]
  pub const DISABLE_FIXED_FONT_RESOLUTION_OFFSET: usize = 12;
  #[doc = "source-name: DisableFixedFontResolution"]
  pub unsafe fn disable_fixed_font_resolution(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DISABLE_FIXED_FONT_RESOLUTION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DisableFixedFontResolution"]
  pub unsafe fn set_disable_fixed_font_resolution(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISABLE_FIXED_FONT_RESOLUTION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: DoFullUpdate"]
  pub const DO_FULL_UPDATE_OFFSET: usize = 16;
  #[doc = "source-name: DoFullUpdate"]
  pub unsafe fn do_full_update(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DO_FULL_UPDATE_OFFSET).cast())
  }
  #[doc = "source-name: DoFullUpdate"]
  pub unsafe fn set_do_full_update(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DO_FULL_UPDATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: ForceNamePlateRebake"]
  pub const FORCE_NAME_PLATE_REBAKE_OFFSET: usize = 4;
  #[doc = "source-name: ForceNamePlateRebake"]
  pub unsafe fn force_name_plate_rebake(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FORCE_NAME_PLATE_REBAKE_OFFSET).cast())
  }
  #[doc = "source-name: ForceNamePlateRebake"]
  pub unsafe fn set_force_name_plate_rebake(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FORCE_NAME_PLATE_REBAKE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: IsInPvPArea"]
  pub const IS_IN_PV_P_AREA_OFFSET: usize = 16;
  #[doc = "source-name: IsInPvPArea"]
  pub unsafe fn is_in_pv_p_area(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_IN_PV_P_AREA_OFFSET).cast())
  }
  #[doc = "source-name: IsInPvPArea"]
  pub unsafe fn set_is_in_pv_p_area(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_IN_PV_P_AREA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: IsParticipatingInCustomMatchOrSpectating"]
  pub const IS_PARTICIPATING_IN_CUSTOM_MATCH_OR_SPECTATING_OFFSET: usize = 20;
  #[doc = "source-name: IsParticipatingInCustomMatchOrSpectating"]
  pub unsafe fn is_participating_in_custom_match_or_spectating(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_PARTICIPATING_IN_CUSTOM_MATCH_OR_SPECTATING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsParticipatingInCustomMatchOrSpectating"]
  pub unsafe fn set_is_participating_in_custom_match_or_spectating(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_PARTICIPATING_IN_CUSTOM_MATCH_OR_SPECTATING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: NamePlateSize"]
  pub const NAME_PLATE_SIZE_OFFSET: usize = 8;
  #[doc = "source-name: NamePlateSize"]
  pub unsafe fn name_plate_size(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_PLATE_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: NamePlateSize"]
  pub unsafe fn set_name_plate_size(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NAME_PLATE_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 1056] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 1056]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateNumberArray {
  #[doc = "source-name: _objectData"]
  pub const _OBJECT_DATA_OFFSET: usize = 24;
  #[doc = "source-name: _objectData"]
  pub unsafe fn _object_data(
    &self
  ) -> [crate::native::client::ui::arrays::name_plate_number_array_members::NamePlateObjectIntArrayData; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OBJECT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _objectData"]
  pub unsafe fn set__object_data(
    &mut self,
    value: [crate::native::client::ui::arrays::name_plate_number_array_members::NamePlateObjectIntArrayData; 50]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_OBJECT_DATA_OFFSET).cast(), value);
  }
}
