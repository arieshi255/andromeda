// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SklpFeet {
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SklpHeader {
  #[doc = "source-name: _magic"]
  pub _magic: [u8; 4],
  #[doc = "source-name: _version"]
  pub _version: [u8; 4],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::system::resource::handle::SkpFlag,
  #[doc = "source-name: HeaderSize"]
  pub header_size: u32,
  #[doc = "source-name: LookAtOffset"]
  pub look_at_offset: u32,
  #[doc = "source-name: CCDOffset"]
  pub ccd_offset: u32,
  #[doc = "source-name: FeetOffset"]
  pub feet_offset: u32,
  #[doc = "source-name: SlopeOffset"]
  pub slope_offset: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SklpLookAt {
    #[doc = "source-name: ParameterCount"]
    pub parameter_count: u8,
    #[doc = "source-name: GroupCount"]
    pub group_count: u8,
    pub __pad_0: [u8; 6],
    #[doc = "source-name: GroupElementCount"]
    pub group_element_count: *mut u8,
    #[doc = "source-name: Parameters"]
    pub parameters: *mut crate::native::client::system::resource::handle::skeleton_param_resource_handle_members::sklp_look_at_members::LookAtParam,
    #[doc = "source-name: Groups"]
    pub groups: *mut crate::native::client::system::resource::handle::skeleton_param_resource_handle_members::sklp_look_at_members::LookAtGroup,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SklpSlope {
  pub __tail: [u8; 40]
}
