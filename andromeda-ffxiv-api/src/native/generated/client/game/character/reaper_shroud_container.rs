// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ReaperShroudContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: StanceChangeId"]
  pub stance_change_id: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: StanceChangeState"]
  pub stance_change_state: u32,
  #[doc = "source-name: Timer"]
  pub timer: f32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: CopyObject"]
  pub copy_object: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::character::reaper_shroud_container_members::ShroudFlags,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: NpcEquipId"]
  pub npc_equip_id: u16,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: Vfx"]
  pub vfx: *mut crate::native::client::graphics::vfx::VfxData,
  pub __tail: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperShroudContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}
