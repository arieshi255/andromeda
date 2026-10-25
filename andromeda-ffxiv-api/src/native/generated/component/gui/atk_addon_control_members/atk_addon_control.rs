// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ChildAddonInfo {
  #[doc = "source-name: Unk0"]
  pub unk0: *const core::ffi::c_char,
  #[doc = "source-name: AtkUnitBase"]
  pub atk_unit_base: *mut crate::native::component::gui::AtkUnitBase,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: CollisionNode"]
  pub collision_node: *mut crate::native::component::gui::AtkCollisionNode,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: TabIndex"]
  pub tab_index: i32,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: PositionX"]
  pub position_x: i16,
  #[doc = "source-name: PositionY"]
  pub position_y: i16,
  #[doc = "source-name: Flags1"]
  pub flags1: u8,
  #[doc = "source-name: Flags2"]
  pub flags2: u8,
  pub __tail: [u8; 6]
}
