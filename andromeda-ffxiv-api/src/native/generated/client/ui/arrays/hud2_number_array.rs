// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Hud2NumberArray {
  pub __storage: [u8; 768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetBarBackdropColor"]
  pub const FOCUS_TARGET_BAR_BACKDROP_COLOR_OFFSET: usize = 348;
  #[doc = "source-name: FocusTargetBarBackdropColor"]
  pub unsafe fn focus_target_bar_backdrop_color(
    &self
  ) -> crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FOCUS_TARGET_BAR_BACKDROP_COLOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FocusTargetBarBackdropColor"]
  pub unsafe fn set_focus_target_bar_backdrop_color(
    &mut self,
    value: crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUS_TARGET_BAR_BACKDROP_COLOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetBarFillColor"]
  pub const FOCUS_TARGET_BAR_FILL_COLOR_OFFSET: usize = 344;
  #[doc = "source-name: FocusTargetBarFillColor"]
  pub unsafe fn focus_target_bar_fill_color(
    &self
  ) -> crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FOCUS_TARGET_BAR_FILL_COLOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FocusTargetBarFillColor"]
  pub unsafe fn set_focus_target_bar_fill_color(
    &mut self,
    value: crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUS_TARGET_BAR_FILL_COLOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetCastPercent"]
  pub const FOCUS_TARGET_CAST_PERCENT_OFFSET: usize = 352;
  #[doc = "source-name: FocusTargetCastPercent"]
  pub unsafe fn focus_target_cast_percent(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FOCUS_TARGET_CAST_PERCENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FocusTargetCastPercent"]
  pub unsafe fn set_focus_target_cast_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUS_TARGET_CAST_PERCENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetCount"]
  pub const FOCUS_TARGET_COUNT_OFFSET: usize = 320;
  #[doc = "source-name: FocusTargetCount"]
  pub unsafe fn focus_target_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_TARGET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: FocusTargetCount"]
  pub unsafe fn set_focus_target_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUS_TARGET_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetCurrentHealth"]
  pub const FOCUS_TARGET_CURRENT_HEALTH_OFFSET: usize = 340;
  #[doc = "source-name: FocusTargetCurrentHealth"]
  pub unsafe fn focus_target_current_health(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FOCUS_TARGET_CURRENT_HEALTH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FocusTargetCurrentHealth"]
  pub unsafe fn set_focus_target_current_health(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUS_TARGET_CURRENT_HEALTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetLevel"]
  pub const FOCUS_TARGET_LEVEL_OFFSET: usize = 324;
  #[doc = "source-name: FocusTargetLevel"]
  pub unsafe fn focus_target_level(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_TARGET_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: FocusTargetLevel"]
  pub unsafe fn set_focus_target_level(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUS_TARGET_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetMaxHealth"]
  pub const FOCUS_TARGET_MAX_HEALTH_OFFSET: usize = 336;
  #[doc = "source-name: FocusTargetMaxHealth"]
  pub unsafe fn focus_target_max_health(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_TARGET_MAX_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: FocusTargetMaxHealth"]
  pub unsafe fn set_focus_target_max_health(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUS_TARGET_MAX_HEALTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: FocusTargetStatusCount"]
  pub const FOCUS_TARGET_STATUS_COUNT_OFFSET: usize = 364;
  #[doc = "source-name: FocusTargetStatusCount"]
  pub unsafe fn focus_target_status_count(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FOCUS_TARGET_STATUS_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FocusTargetStatusCount"]
  pub unsafe fn set_focus_target_status_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOCUS_TARGET_STATUS_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetBarBackdropColor"]
  pub const TARGET_BAR_BACKDROP_COLOR_OFFSET: usize = 264;
  #[doc = "source-name: TargetBarBackdropColor"]
  pub unsafe fn target_bar_backdrop_color(
    &self
  ) -> crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TARGET_BAR_BACKDROP_COLOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TargetBarBackdropColor"]
  pub unsafe fn set_target_bar_backdrop_color(
    &mut self,
    value: crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_BAR_BACKDROP_COLOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetBarFillColor"]
  pub const TARGET_BAR_FILL_COLOR_OFFSET: usize = 260;
  #[doc = "source-name: TargetBarFillColor"]
  pub unsafe fn target_bar_fill_color(
    &self
  ) -> crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_BAR_FILL_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: TargetBarFillColor"]
  pub unsafe fn set_target_bar_fill_color(
    &mut self,
    value: crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_BAR_FILL_COLOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetCastPercent"]
  pub const TARGET_CAST_PERCENT_OFFSET: usize = 276;
  #[doc = "source-name: TargetCastPercent"]
  pub unsafe fn target_cast_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_CAST_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: TargetCastPercent"]
  pub unsafe fn set_target_cast_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_CAST_PERCENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetCount"]
  pub const TARGET_COUNT_OFFSET: usize = 4;
  #[doc = "source-name: TargetCount"]
  pub unsafe fn target_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TargetCount"]
  pub unsafe fn set_target_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetCurrentHealth"]
  pub const TARGET_CURRENT_HEALTH_OFFSET: usize = 12;
  #[doc = "source-name: TargetCurrentHealth"]
  pub unsafe fn target_current_health(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_CURRENT_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: TargetCurrentHealth"]
  pub unsafe fn set_target_current_health(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_CURRENT_HEALTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetHasTarget"]
  pub const TARGET_HAS_TARGET_OFFSET: usize = 288;
  #[doc = "source-name: TargetHasTarget"]
  pub unsafe fn target_has_target(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_HAS_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: TargetHasTarget"]
  pub unsafe fn set_target_has_target(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_HAS_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetInfoUICombined"]
  pub const TARGET_INFO_UI_COMBINED_OFFSET: usize = 0;
  #[doc = "source-name: TargetInfoUICombined"]
  pub unsafe fn target_info_ui_combined(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_INFO_UI_COMBINED_OFFSET).cast())
  }
  #[doc = "source-name: TargetInfoUICombined"]
  pub unsafe fn set_target_info_ui_combined(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_INFO_UI_COMBINED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetObjectKind"]
  pub const TARGET_OBJECT_KIND_OFFSET: usize = 8;
  #[doc = "source-name: TargetObjectKind"]
  pub unsafe fn target_object_kind(&self) -> crate::native::client::game::object::ObjectKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_OBJECT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: TargetObjectKind"]
  pub unsafe fn set_target_object_kind(&mut self, value: crate::native::client::game::object::ObjectKind) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_OBJECT_KIND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetOfTargetBarBackdropColor"]
  pub const TARGET_OF_TARGET_BAR_BACKDROP_COLOR_OFFSET: usize = 316;
  #[doc = "source-name: TargetOfTargetBarBackdropColor"]
  pub unsafe fn target_of_target_bar_backdrop_color(
    &self
  ) -> crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TARGET_OF_TARGET_BAR_BACKDROP_COLOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TargetOfTargetBarBackdropColor"]
  pub unsafe fn set_target_of_target_bar_backdrop_color(
    &mut self,
    value: crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_OF_TARGET_BAR_BACKDROP_COLOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetOfTargetBarFillColor"]
  pub const TARGET_OF_TARGET_BAR_FILL_COLOR_OFFSET: usize = 312;
  #[doc = "source-name: TargetOfTargetBarFillColor"]
  pub unsafe fn target_of_target_bar_fill_color(
    &self
  ) -> crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TARGET_OF_TARGET_BAR_FILL_COLOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TargetOfTargetBarFillColor"]
  pub unsafe fn set_target_of_target_bar_fill_color(
    &mut self,
    value: crate::native::client::ui::arrays::hud2_number_array_members::Hud2ColorNumberArray
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_OF_TARGET_BAR_FILL_COLOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetOfTargetCount"]
  pub const TARGET_OF_TARGET_COUNT_OFFSET: usize = 296;
  #[doc = "source-name: TargetOfTargetCount"]
  pub unsafe fn target_of_target_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_OF_TARGET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TargetOfTargetCount"]
  pub unsafe fn set_target_of_target_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_OF_TARGET_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetOfTargetEntityId"]
  pub const TARGET_OF_TARGET_ENTITY_ID_OFFSET: usize = 308;
  #[doc = "source-name: TargetOfTargetEntityId"]
  pub unsafe fn target_of_target_entity_id(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TARGET_OF_TARGET_ENTITY_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TargetOfTargetEntityId"]
  pub unsafe fn set_target_of_target_entity_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_OF_TARGET_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: TargetStatusCount"]
  pub const TARGET_STATUS_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: TargetStatusCount"]
  pub unsafe fn target_status_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_STATUS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TargetStatusCount"]
  pub unsafe fn set_target_status_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_STATUS_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: UnkFlag1"]
  pub const UNK_FLAG1_OFFSET: usize = 268;
  #[doc = "source-name: UnkFlag1"]
  pub unsafe fn unk_flag1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FLAG1_OFFSET).cast())
  }
  #[doc = "source-name: UnkFlag1"]
  pub unsafe fn set_unk_flag1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FLAG1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: UnkFlag2"]
  pub const UNK_FLAG2_OFFSET: usize = 304;
  #[doc = "source-name: UnkFlag2"]
  pub unsafe fn unk_flag2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FLAG2_OFFSET).cast())
  }
  #[doc = "source-name: UnkFlag2"]
  pub unsafe fn set_unk_flag2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FLAG2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 192] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 192]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: _focusTargetStatusDispellable"]
  pub const _FOCUS_TARGET_STATUS_DISPELLABLE_OFFSET: usize = 388;
  #[doc = "source-name: _focusTargetStatusDispellable"]
  pub unsafe fn _focus_target_status_dispellable(&self) -> [u8; 5] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_FOCUS_TARGET_STATUS_DISPELLABLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _focusTargetStatusDispellable"]
  pub unsafe fn set__focus_target_status_dispellable(&mut self, value: [u8; 5]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_FOCUS_TARGET_STATUS_DISPELLABLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: _focusTargetStatusIconIds"]
  pub const _FOCUS_TARGET_STATUS_ICON_IDS_OFFSET: usize = 368;
  #[doc = "source-name: _focusTargetStatusIconIds"]
  pub unsafe fn _focus_target_status_icon_ids(&self) -> [u32; 5] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_FOCUS_TARGET_STATUS_ICON_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _focusTargetStatusIconIds"]
  pub unsafe fn set__focus_target_status_icon_ids(&mut self, value: [u32; 5]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_FOCUS_TARGET_STATUS_ICON_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: _targetStatusDispellable"]
  pub const _TARGET_STATUS_DISPELLABLE_OFFSET: usize = 140;
  #[doc = "source-name: _targetStatusDispellable"]
  pub unsafe fn _target_status_dispellable(&self) -> [u8; 30] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_TARGET_STATUS_DISPELLABLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _targetStatusDispellable"]
  pub unsafe fn set__target_status_dispellable(&mut self, value: [u8; 30]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TARGET_STATUS_DISPELLABLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hud2NumberArray {
  #[doc = "source-name: _targetStatusIconIds"]
  pub const _TARGET_STATUS_ICON_IDS_OFFSET: usize = 20;
  #[doc = "source-name: _targetStatusIconIds"]
  pub unsafe fn _target_status_icon_ids(&self) -> [u32; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TARGET_STATUS_ICON_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _targetStatusIconIds"]
  pub unsafe fn set__target_status_icon_ids(&mut self, value: [u32; 30]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TARGET_STATUS_ICON_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
