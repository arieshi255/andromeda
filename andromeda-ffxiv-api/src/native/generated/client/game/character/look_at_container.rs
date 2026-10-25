// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LookAtContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: Controller"]
  pub controller: crate::native::client::game::control::CharacterLookAtController,
  #[doc = "source-name: CameraVector"]
  pub camera_vector: crate::native::common::math::Vector3,
  #[doc = "source-name: FaceCameraFlag"]
  pub face_camera_flag: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: BannerHeadDirection"]
  pub banner_head_direction: crate::native::common::math::Vector2,
  #[doc = "source-name: BannerEyeDirection"]
  pub banner_eye_direction: crate::native::common::math::Vector2,
  #[doc = "source-name: BannerCameraFollowFlag"]
  pub banner_camera_follow_flag:
    crate::native::client::game::character::look_at_container_members::BannerCameraFollowFlags,
  pub __tail: [u8; 27]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LookAtContainer {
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
