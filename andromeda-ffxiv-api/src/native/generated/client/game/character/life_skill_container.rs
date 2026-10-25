// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LifeSkillContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: UnkActionTimelineId1"]
  pub unk_action_timeline_id1: i32,
  #[doc = "source-name: UnkActionTimelineId2"]
  pub unk_action_timeline_id2: i32,
  #[doc = "source-name: UnkActionTimelineId3"]
  pub unk_action_timeline_id3: i32,
  #[doc = "source-name: VfxType1"]
  pub vfx_type1: u8,
  #[doc = "source-name: VfxType2"]
  pub vfx_type2: u8,
  #[doc = "source-name: VfxType3"]
  pub vfx_type3: u8,
  #[doc = "source-name: Unk1F"]
  pub unk1f: u8,
  #[doc = "source-name: WeaponFlags"]
  pub weapon_flags: u8,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LifeSkillContainer {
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
