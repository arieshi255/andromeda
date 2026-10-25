// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkAddonControlData {
  #[doc = "source-name: UnitBase"]
  pub unit_base: *mut crate::native::component::gui::AtkUnitBase,
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkDragDropData {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: ComponentNode"]
  pub const COMPONENT_NODE_OFFSET: usize = 8;
  #[doc = "source-name: ComponentNode"]
  pub unsafe fn component_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPONENT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ComponentNode"]
  pub unsafe fn set_component_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPONENT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: DragDropInterface"]
  pub const DRAG_DROP_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: DragDropInterface"]
  pub unsafe fn drag_drop_interface(&self) -> *mut crate::native::component::gui::AtkDragDropInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: DragDropInterface"]
  pub unsafe fn set_drag_drop_interface(&mut self, value: *mut crate::native::component::gui::AtkDragDropInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_DROP_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: MouseButtonId"]
  pub const MOUSE_BUTTON_ID_OFFSET: usize = 16;
  #[doc = "source-name: MouseButtonId"]
  pub unsafe fn mouse_button_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_BUTTON_ID_OFFSET).cast())
  }
  #[doc = "source-name: MouseButtonId"]
  pub unsafe fn set_mouse_button_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_BUTTON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: MouseModifier"]
  pub const MOUSE_MODIFIER_OFFSET: usize = 17;
  #[doc = "source-name: MouseModifier"]
  pub unsafe fn mouse_modifier(&self) -> crate::native::component::gui::ModifierFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_MODIFIER_OFFSET).cast())
  }
  #[doc = "source-name: MouseModifier"]
  pub unsafe fn set_mouse_modifier(&mut self, value: crate::native::component::gui::ModifierFlag) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_MODIFIER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: Unk12"]
  pub const UNK12_OFFSET: usize = 18;
  #[doc = "source-name: Unk12"]
  pub unsafe fn unk12(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK12_OFFSET).cast())
  }
  #[doc = "source-name: Unk12"]
  pub unsafe fn set_unk12(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK12_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: Unk16"]
  pub const UNK16_OFFSET: usize = 22;
  #[doc = "source-name: Unk16"]
  pub unsafe fn unk16(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK16_OFFSET).cast())
  }
  #[doc = "source-name: Unk16"]
  pub unsafe fn set_unk16(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK16_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: Unk18"]
  pub const UNK18_OFFSET: usize = 24;
  #[doc = "source-name: Unk18"]
  pub unsafe fn unk18(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK18_OFFSET).cast())
  }
  #[doc = "source-name: Unk18"]
  pub unsafe fn set_unk18(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK18_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropData {
  #[doc = "source-name: Unk20"]
  pub const UNK20_OFFSET: usize = 32;
  #[doc = "source-name: Unk20"]
  pub unsafe fn unk20(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK20_OFFSET).cast())
  }
  #[doc = "source-name: Unk20"]
  pub unsafe fn set_unk20(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK20_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkFocusData {
  #[doc = "source-name: ResNode"]
  pub res_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CollisionNode"]
  pub collision_node: *mut crate::native::component::gui::AtkCollisionNode,
  #[doc = "source-name: FocusParam"]
  pub focus_param: i32,
  pub __tail: [u8; 20]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkInputData {
  #[doc = "source-name: InputId"]
  pub input_id: i32,
  #[doc = "source-name: State"]
  pub state: crate::native::component::gui::InputState,
  #[doc = "source-name: Modifier"]
  pub modifier: crate::native::component::gui::ModifierFlag,
  pub __tail: [u8; 34]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkListItemData {
  #[doc = "source-name: ListItemRenderer"]
  pub list_item_renderer: *mut crate::native::component::gui::AtkComponentListItemRenderer,
  #[doc = "source-name: ListItem"]
  pub list_item: *mut crate::native::component::gui::AtkComponentTreeListItem,
  #[doc = "source-name: SelectedIndex"]
  pub selected_index: i32,
  #[doc = "source-name: UnkListField15C"]
  pub unk_list_field15c: i16,
  #[doc = "source-name: HoveredItemIndex3"]
  pub hovered_item_index3: i16,
  #[doc = "source-name: MouseButtonId"]
  pub mouse_button_id: u8,
  #[doc = "source-name: MouseModifier"]
  pub mouse_modifier: crate::native::component::gui::ModifierFlag,
  pub __tail: [u8; 14]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkMouseData {
  #[doc = "source-name: PosX"]
  pub pos_x: i16,
  #[doc = "source-name: PosY"]
  pub pos_y: i16,
  #[doc = "source-name: WheelDirection"]
  pub wheel_direction: i16,
  #[doc = "source-name: ButtonId"]
  pub button_id: u8,
  #[doc = "source-name: Modifier"]
  pub modifier: crate::native::component::gui::ModifierFlag,
  #[doc = "source-name: Unk8"]
  pub unk8: i32,
  #[doc = "source-name: UnkC"]
  pub unk_c: i16,
  #[doc = "source-name: Unk0E"]
  pub unk0e: i16,
  #[doc = "source-name: Unk10"]
  pub unk10: i16,
  pub __tail: [u8; 22]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct AtkTimelineData {
  #[doc = "source-name: LabelId"]
  pub label_id: u16,
  #[doc = "source-name: JumpBehavior"]
  pub jump_behavior: crate::native::component::gui::AtkTimelineJumpBehavior,
  pub __tail: [u8; 37]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkValueData {
  #[doc = "source-name: NewValue"]
  pub new_value: i32,
  #[doc = "source-name: LastValue"]
  pub last_value: i32,
  pub __tail: [u8; 32]
}
