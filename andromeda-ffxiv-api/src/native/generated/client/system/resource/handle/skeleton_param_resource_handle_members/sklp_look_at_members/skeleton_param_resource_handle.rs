// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct LookAtElement {
  #[doc = "source-name: Priority"]
  pub priority: u8,
  #[doc = "source-name: SetupParameterIndex"]
  pub setup_parameter_index: u8,
  #[doc = "source-name: _boneName"]
  pub _bone_name: [u8; 14],
  pub __pad_0: [u8; 18],
  #[doc = "source-name: _parentBoneName"]
  pub _parent_bone_name: [u8; 14],
  pub __tail: [u8; 18]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LookAtGroup {
    #[doc = "source-name: _groupId"]
    pub _group_id: [u8; 8],
    pub __pad_0: [u8; 24],
    #[doc = "source-name: ElementCount"]
    pub element_count: u8,
    pub __pad_1: [u8; 7],
    #[doc = "source-name: Elements"]
    pub elements: *mut crate::native::client::system::resource::handle::skeleton_param_resource_handle_members::sklp_look_at_members::LookAtElement,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LookAtParam {
  #[doc = "source-name: ForwardLookAtVector"]
  pub forward_look_at_vector: crate::native::havok::common::base::math::vector::hkVector4f,
  #[doc = "source-name: ForwardRotationX"]
  pub forward_rotation_x: f32,
  #[doc = "source-name: ForwardRotationY"]
  pub forward_rotation_y: f32,
  #[doc = "source-name: ForwardRotationZ"]
  pub forward_rotation_z: f32,
  #[doc = "source-name: LimitAngle"]
  pub limit_angle: f32,
  #[doc = "source-name: EyePositionX"]
  pub eye_position_x: f32,
  #[doc = "source-name: EyePositionY"]
  pub eye_position_y: f32,
  #[doc = "source-name: EyePositionZ"]
  pub eye_position_z: f32,
  #[doc = "source-name: Flags"]
  pub flags: u32,
  #[doc = "source-name: Gain"]
  pub gain: f32,
  #[doc = "source-name: Index"]
  pub index: u32
}
