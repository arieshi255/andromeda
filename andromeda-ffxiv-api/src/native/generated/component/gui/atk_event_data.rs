// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkEventData {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: AddonControlData"]
  pub const ADDON_CONTROL_DATA_OFFSET: usize = 0;
  #[doc = "source-name: AddonControlData"]
  pub unsafe fn addon_control_data(
    &self
  ) -> crate::native::component::gui::atk_event_data_members::AtkAddonControlData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_CONTROL_DATA_OFFSET).cast())
  }
  #[doc = "source-name: AddonControlData"]
  pub unsafe fn set_addon_control_data(
    &mut self,
    value: crate::native::component::gui::atk_event_data_members::AtkAddonControlData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_CONTROL_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: DragDropData"]
  pub const DRAG_DROP_DATA_OFFSET: usize = 0;
  #[doc = "source-name: DragDropData"]
  pub unsafe fn drag_drop_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkDragDropData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_DATA_OFFSET).cast())
  }
  #[doc = "source-name: DragDropData"]
  pub unsafe fn set_drag_drop_data(
    &mut self,
    value: crate::native::component::gui::atk_event_data_members::AtkDragDropData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_DROP_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: FocusData"]
  pub const FOCUS_DATA_OFFSET: usize = 0;
  #[doc = "source-name: FocusData"]
  pub unsafe fn focus_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkFocusData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_DATA_OFFSET).cast())
  }
  #[doc = "source-name: FocusData"]
  pub unsafe fn set_focus_data(&mut self, value: crate::native::component::gui::atk_event_data_members::AtkFocusData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FOCUS_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: InputData"]
  pub const INPUT_DATA_OFFSET: usize = 0;
  #[doc = "source-name: InputData"]
  pub unsafe fn input_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkInputData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: InputData"]
  pub unsafe fn set_input_data(&mut self, value: crate::native::component::gui::atk_event_data_members::AtkInputData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INPUT_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: LinkData"]
  pub const LINK_DATA_OFFSET: usize = 0;
  #[doc = "source-name: LinkData"]
  pub unsafe fn link_data(&self) -> *mut crate::native::component::gui::LinkData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_DATA_OFFSET).cast())
  }
  #[doc = "source-name: LinkData"]
  pub unsafe fn set_link_data(&mut self, value: *mut crate::native::component::gui::LinkData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: ListItemData"]
  pub const LIST_ITEM_DATA_OFFSET: usize = 0;
  #[doc = "source-name: ListItemData"]
  pub unsafe fn list_item_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkListItemData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_ITEM_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ListItemData"]
  pub unsafe fn set_list_item_data(
    &mut self,
    value: crate::native::component::gui::atk_event_data_members::AtkListItemData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIST_ITEM_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: MouseData"]
  pub const MOUSE_DATA_OFFSET: usize = 0;
  #[doc = "source-name: MouseData"]
  pub unsafe fn mouse_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkMouseData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: MouseData"]
  pub unsafe fn set_mouse_data(&mut self, value: crate::native::component::gui::atk_event_data_members::AtkMouseData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MOUSE_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: RawInputData"]
  pub const RAW_INPUT_DATA_OFFSET: usize = 0;
  #[doc = "source-name: RawInputData"]
  pub unsafe fn raw_input_data(&self) -> *mut crate::native::component::gui::AtkInputData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAW_INPUT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: RawInputData"]
  pub unsafe fn set_raw_input_data(&mut self, value: *mut crate::native::component::gui::AtkInputData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RAW_INPUT_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: TimelineData"]
  pub const TIMELINE_DATA_OFFSET: usize = 0;
  #[doc = "source-name: TimelineData"]
  pub unsafe fn timeline_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkTimelineData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELINE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: TimelineData"]
  pub unsafe fn set_timeline_data(
    &mut self,
    value: crate::native::component::gui::atk_event_data_members::AtkTimelineData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TIMELINE_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventData {
  #[doc = "source-name: ValueData"]
  pub const VALUE_DATA_OFFSET: usize = 0;
  #[doc = "source-name: ValueData"]
  pub unsafe fn value_data(&self) -> crate::native::component::gui::atk_event_data_members::AtkValueData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ValueData"]
  pub unsafe fn set_value_data(&mut self, value: crate::native::component::gui::atk_event_data_members::AtkValueData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VALUE_DATA_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InputState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputState {
  #[doc = "source-name: Down"]
  pub const DOWN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputState {
  #[doc = "source-name: Held"]
  pub const HELD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputState {
  #[doc = "source-name: Repeat"]
  pub const REPEAT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputState {
  #[doc = "source-name: Up"]
  pub const UP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ModifierFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModifierFlag {
  #[doc = "source-name: Alt"]
  pub const ALT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModifierFlag {
  #[doc = "source-name: Ctrl"]
  pub const CTRL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModifierFlag {
  #[doc = "source-name: Dragging"]
  pub const DRAGGING: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModifierFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModifierFlag {
  #[doc = "source-name: Shift"]
  pub const SHIFT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModifierFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
