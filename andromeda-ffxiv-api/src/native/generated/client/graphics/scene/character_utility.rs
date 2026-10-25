// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterUtility {
  pub __storage: [u8; 1424]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: AnimationExchangeTableResourceHandle"]
  pub const ANIMATION_EXCHANGE_TABLE_RESOURCE_HANDLE_OFFSET: usize = 712;
  #[doc = "source-name: AnimationExchangeTableResourceHandle"]
  pub unsafe fn animation_exchange_table_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::AnimationExchangeTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMATION_EXCHANGE_TABLE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimationExchangeTableResourceHandle"]
  pub unsafe fn set_animation_exchange_table_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::AnimationExchangeTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_EXCHANGE_TABLE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: AttachOffsetExistResourceHandle"]
  pub const ATTACH_OFFSET_EXIST_RESOURCE_HANDLE_OFFSET: usize = 480;
  #[doc = "source-name: AttachOffsetExistResourceHandle"]
  pub unsafe fn attach_offset_exist_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::WeaponAttachOffsetExistResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ATTACH_OFFSET_EXIST_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AttachOffsetExistResourceHandle"]
  pub unsafe fn set_attach_offset_exist_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::WeaponAttachOffsetExistResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATTACH_OFFSET_EXIST_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: BlackTextureResourceHandle"]
  pub const BLACK_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 624;
  #[doc = "source-name: BlackTextureResourceHandle"]
  pub unsafe fn black_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::BLACK_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: BlackTextureResourceHandle"]
  pub unsafe fn set_black_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BLACK_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: BodySkeletonTemplateResourceHandle"]
  pub const BODY_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET: usize = 608;
  #[doc = "source-name: BodySkeletonTemplateResourceHandle"]
  pub unsafe fn body_skeleton_template_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::BODY_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: BodySkeletonTemplateResourceHandle"]
  pub unsafe fn set_body_skeleton_template_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BODY_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: DummyTextureResourceHandle"]
  pub const DUMMY_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 616;
  #[doc = "source-name: DummyTextureResourceHandle"]
  pub unsafe fn dummy_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DUMMY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DummyTextureResourceHandle"]
  pub unsafe fn set_dummy_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DUMMY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: EquipmentParameterResourceHandle"]
  pub const EQUIPMENT_PARAMETER_RESOURCE_HANDLE_OFFSET: usize = 8;
  #[doc = "source-name: EquipmentParameterResourceHandle"]
  pub unsafe fn equipment_parameter_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::EquipmentParameterResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EQUIPMENT_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EquipmentParameterResourceHandle"]
  pub unsafe fn set_equipment_parameter_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::EquipmentParameterResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EQUIPMENT_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: EquipmentVfxParameterResourceHandle"]
  pub const EQUIPMENT_VFX_PARAMETER_RESOURCE_HANDLE_OFFSET: usize = 16;
  #[doc = "source-name: EquipmentVfxParameterResourceHandle"]
  pub unsafe fn equipment_vfx_parameter_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::EquipmentVfxParameterResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EQUIPMENT_VFX_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EquipmentVfxParameterResourceHandle"]
  pub unsafe fn set_equipment_vfx_parameter_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::EquipmentVfxParameterResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EQUIPMENT_VFX_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: EyeAnimationResourceHandle"]
  pub const EYE_ANIMATION_RESOURCE_HANDLE_OFFSET: usize = 808;
  #[doc = "source-name: EyeAnimationResourceHandle"]
  pub unsafe fn eye_animation_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::EyeAnimationResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EYE_ANIMATION_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EyeAnimationResourceHandle"]
  pub unsafe fn set_eye_animation_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::EyeAnimationResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EYE_ANIMATION_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: FaceSkeletonTemplateResourceHandle"]
  pub const FACE_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET: usize = 584;
  #[doc = "source-name: FaceSkeletonTemplateResourceHandle"]
  pub unsafe fn face_skeleton_template_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FACE_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FaceSkeletonTemplateResourceHandle"]
  pub unsafe fn set_face_skeleton_template_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FACE_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: FacialParameterEditResourceHandle"]
  pub const FACIAL_PARAMETER_EDIT_RESOURCE_HANDLE_OFFSET: usize = 800;
  #[doc = "source-name: FacialParameterEditResourceHandle"]
  pub unsafe fn facial_parameter_edit_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::FacialParameterEditResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FACIAL_PARAMETER_EDIT_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FacialParameterEditResourceHandle"]
  pub unsafe fn set_facial_parameter_edit_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::FacialParameterEditResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FACIAL_PARAMETER_EDIT_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: FreeCompanyCrestColorCBuffer"]
  pub const FREE_COMPANY_CREST_COLOR_C_BUFFER_OFFSET: usize = 1024;
  #[doc = "source-name: FreeCompanyCrestColorCBuffer"]
  pub unsafe fn free_company_crest_color_c_buffer(
    &self
  ) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FREE_COMPANY_CREST_COLOR_C_BUFFER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FreeCompanyCrestColorCBuffer"]
  pub unsafe fn set_free_company_crest_color_c_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::ConstantBuffer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FREE_COMPANY_CREST_COLOR_C_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: GimmickParameterResourceHandle"]
  pub const GIMMICK_PARAMETER_RESOURCE_HANDLE_OFFSET: usize = 24;
  #[doc = "source-name: GimmickParameterResourceHandle"]
  pub unsafe fn gimmick_parameter_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::GimmickParameterResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GIMMICK_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GimmickParameterResourceHandle"]
  pub unsafe fn set_gimmick_parameter_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::GimmickParameterResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GIMMICK_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: HairSkeletonTemplateResourceHandle"]
  pub const HAIR_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET: usize = 592;
  #[doc = "source-name: HairSkeletonTemplateResourceHandle"]
  pub unsafe fn hair_skeleton_template_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAIR_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HairSkeletonTemplateResourceHandle"]
  pub unsafe fn set_hair_skeleton_template_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAIR_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: HeadSkeletonTemplateResourceHandle"]
  pub const HEAD_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET: usize = 600;
  #[doc = "source-name: HeadSkeletonTemplateResourceHandle"]
  pub unsafe fn head_skeleton_template_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HEAD_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HeadSkeletonTemplateResourceHandle"]
  pub unsafe fn set_head_skeleton_template_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ExSkeletonTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HEAD_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: HumanBoneDeformerResourceHandle"]
  pub const HUMAN_BONE_DEFORMER_RESOURCE_HANDLE_OFFSET: usize = 512;
  #[doc = "source-name: HumanBoneDeformerResourceHandle"]
  pub unsafe fn human_bone_deformer_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::PreBoneDeformerResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HUMAN_BONE_DEFORMER_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HumanBoneDeformerResourceHandle"]
  pub unsafe fn set_human_bone_deformer_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::PreBoneDeformerResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HUMAN_BONE_DEFORMER_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: HumanParameterResourceHandle"]
  pub const HUMAN_PARAMETER_RESOURCE_HANDLE_OFFSET: usize = 576;
  #[doc = "source-name: HumanParameterResourceHandle"]
  pub unsafe fn human_parameter_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::CharaMakeParameterResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HUMAN_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HumanParameterResourceHandle"]
  pub unsafe fn set_human_parameter_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::CharaMakeParameterResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HUMAN_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: IrisShaderPackageResourceHandle"]
  pub const IRIS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET: usize = 672;
  #[doc = "source-name: IrisShaderPackageResourceHandle"]
  pub unsafe fn iris_shader_package_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IRIS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IrisShaderPackageResourceHandle"]
  pub unsafe fn set_iris_shader_package_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IRIS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: LegacyBodyDecalColorCBuffer"]
  pub const LEGACY_BODY_DECAL_COLOR_C_BUFFER_OFFSET: usize = 1016;
  #[doc = "source-name: LegacyBodyDecalColorCBuffer"]
  pub unsafe fn legacy_body_decal_color_c_buffer(
    &self
  ) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LEGACY_BODY_DECAL_COLOR_C_BUFFER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LegacyBodyDecalColorCBuffer"]
  pub unsafe fn set_legacy_body_decal_color_c_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::ConstantBuffer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LEGACY_BODY_DECAL_COLOR_C_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: LegacyCharacterShaderPackageResourceHandle"]
  pub const LEGACY_CHARACTER_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET: usize = 696;
  #[doc = "source-name: LegacyCharacterShaderPackageResourceHandle"]
  pub unsafe fn legacy_character_shader_package_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LEGACY_CHARACTER_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LegacyCharacterShaderPackageResourceHandle"]
  pub unsafe fn set_legacy_character_shader_package_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LEGACY_CHARACTER_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: LegacyTattooTextureResourceHandle"]
  pub const LEGACY_TATTOO_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 648;
  #[doc = "source-name: LegacyTattooTextureResourceHandle"]
  pub unsafe fn legacy_tattoo_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LEGACY_TATTOO_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LegacyTattooTextureResourceHandle"]
  pub unsafe fn set_legacy_tattoo_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LEGACY_TATTOO_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: MaterialAnimationSkeletonResourceHandle"]
  pub const MATERIAL_ANIMATION_SKELETON_RESOURCE_HANDLE_OFFSET: usize = 728;
  #[doc = "source-name: MaterialAnimationSkeletonResourceHandle"]
  pub unsafe fn material_animation_skeleton_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SkeletonResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_ANIMATION_SKELETON_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialAnimationSkeletonResourceHandle"]
  pub unsafe fn set_material_animation_skeleton_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SkeletonResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_ANIMATION_SKELETON_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: MotionLineTableResourceHandle"]
  pub const MOTION_LINE_TABLE_RESOURCE_HANDLE_OFFSET: usize = 720;
  #[doc = "source-name: MotionLineTableResourceHandle"]
  pub unsafe fn motion_line_table_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::MotionLineTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MOTION_LINE_TABLE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MotionLineTableResourceHandle"]
  pub unsafe fn set_motion_line_table_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::MotionLineTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOTION_LINE_TABLE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: PapLoadTableResourceHandle"]
  pub const PAP_LOAD_TABLE_RESOURCE_HANDLE_OFFSET: usize = 704;
  #[doc = "source-name: PapLoadTableResourceHandle"]
  pub unsafe fn pap_load_table_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::PapLoadTableResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PAP_LOAD_TABLE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PapLoadTableResourceHandle"]
  pub unsafe fn set_pap_load_table_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::PapLoadTableResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PAP_LOAD_TABLE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: ReaperEyeMaterial"]
  pub const REAPER_EYE_MATERIAL_OFFSET: usize = 1000;
  #[doc = "source-name: ReaperEyeMaterial"]
  pub unsafe fn reaper_eye_material(&self) -> *mut crate::native::client::graphics::render::Material {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REAPER_EYE_MATERIAL_OFFSET).cast())
  }
  #[doc = "source-name: ReaperEyeMaterial"]
  pub unsafe fn set_reaper_eye_material(&mut self, value: *mut crate::native::client::graphics::render::Material) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REAPER_EYE_MATERIAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: ReaperEyeMaterialResourceHandle"]
  pub const REAPER_EYE_MATERIAL_RESOURCE_HANDLE_OFFSET: usize = 992;
  #[doc = "source-name: ReaperEyeMaterialResourceHandle"]
  pub unsafe fn reaper_eye_material_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::MaterialResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REAPER_EYE_MATERIAL_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ReaperEyeMaterialResourceHandle"]
  pub unsafe fn set_reaper_eye_material_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::MaterialResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REAPER_EYE_MATERIAL_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: SkinShaderPackageResourceHandle"]
  pub const SKIN_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET: usize = 680;
  #[doc = "source-name: SkinShaderPackageResourceHandle"]
  pub unsafe fn skin_shader_package_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKIN_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkinShaderPackageResourceHandle"]
  pub unsafe fn set_skin_shader_package_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKIN_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: SphereMapArrayTextureResourceHandle"]
  pub const SPHERE_MAP_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 784;
  #[doc = "source-name: SphereMapArrayTextureResourceHandle"]
  pub unsafe fn sphere_map_array_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SPHERE_MAP_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SphereMapArrayTextureResourceHandle"]
  pub unsafe fn set_sphere_map_array_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SPHERE_MAP_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: StainingTemplateGudResourceHandle"]
  pub const STAINING_TEMPLATE_GUD_RESOURCE_HANDLE_OFFSET: usize = 768;
  #[doc = "source-name: StainingTemplateGudResourceHandle"]
  pub unsafe fn staining_template_gud_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::StainingTemplateResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::STAINING_TEMPLATE_GUD_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: StainingTemplateGudResourceHandle"]
  pub unsafe fn set_staining_template_gud_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::StainingTemplateResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STAINING_TEMPLATE_GUD_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: StainingTemplateResourceHandle"]
  pub const STAINING_TEMPLATE_RESOURCE_HANDLE_OFFSET: usize = 776;
  #[doc = "source-name: StainingTemplateResourceHandle"]
  pub unsafe fn staining_template_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::StainingTemplateResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::STAINING_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: StainingTemplateResourceHandle"]
  pub unsafe fn set_staining_template_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::StainingTemplateResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STAINING_TEMPLATE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: StockingsShaderPackageResourceHandle"]
  pub const STOCKINGS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET: usize = 688;
  #[doc = "source-name: StockingsShaderPackageResourceHandle"]
  pub unsafe fn stockings_shader_package_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::STOCKINGS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: StockingsShaderPackageResourceHandle"]
  pub unsafe fn set_stockings_shader_package_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STOCKINGS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: TileNormArrayTextureResourceHandle"]
  pub const TILE_NORM_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 664;
  #[doc = "source-name: TileNormArrayTextureResourceHandle"]
  pub unsafe fn tile_norm_array_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TILE_NORM_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TileNormArrayTextureResourceHandle"]
  pub unsafe fn set_tile_norm_array_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TILE_NORM_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: TileOrbArrayTextureResourceHandle"]
  pub const TILE_ORB_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 656;
  #[doc = "source-name: TileOrbArrayTextureResourceHandle"]
  pub unsafe fn tile_orb_array_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TILE_ORB_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TileOrbArrayTextureResourceHandle"]
  pub unsafe fn set_tile_orb_array_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TILE_ORB_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: TransparentTextureResourceHandle"]
  pub const TRANSPARENT_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 640;
  #[doc = "source-name: TransparentTextureResourceHandle"]
  pub unsafe fn transparent_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TRANSPARENT_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TransparentTextureResourceHandle"]
  pub unsafe fn set_transparent_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRANSPARENT_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: WeaponTypeAttachResourceHandle"]
  pub const WEAPON_TYPE_ATTACH_RESOURCE_HANDLE_OFFSET: usize = 488;
  #[doc = "source-name: WeaponTypeAttachResourceHandle"]
  pub unsafe fn weapon_type_attach_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::WeaponTypeDataResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEAPON_TYPE_ATTACH_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeaponTypeAttachResourceHandle"]
  pub unsafe fn set_weapon_type_attach_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::WeaponTypeDataResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEAPON_TYPE_ATTACH_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: WeaponTypeMotionResourceHandle"]
  pub const WEAPON_TYPE_MOTION_RESOURCE_HANDLE_OFFSET: usize = 496;
  #[doc = "source-name: WeaponTypeMotionResourceHandle"]
  pub unsafe fn weapon_type_motion_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::WeaponTypeDataResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEAPON_TYPE_MOTION_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeaponTypeMotionResourceHandle"]
  pub unsafe fn set_weapon_type_motion_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::WeaponTypeDataResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEAPON_TYPE_MOTION_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: WeaponTypeSeResourceHandle"]
  pub const WEAPON_TYPE_SE_RESOURCE_HANDLE_OFFSET: usize = 504;
  #[doc = "source-name: WeaponTypeSeResourceHandle"]
  pub unsafe fn weapon_type_se_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::WeaponTypeDataResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEAPON_TYPE_SE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeaponTypeSeResourceHandle"]
  pub unsafe fn set_weapon_type_se_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::WeaponTypeDataResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEAPON_TYPE_SE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: WhiteTextureResourceHandle"]
  pub const WHITE_TEXTURE_RESOURCE_HANDLE_OFFSET: usize = 632;
  #[doc = "source-name: WhiteTextureResourceHandle"]
  pub unsafe fn white_texture_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WHITE_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WhiteTextureResourceHandle"]
  pub unsafe fn set_white_texture_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WHITE_TEXTURE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _accessoryDeformerParameterResourceHandles"]
  pub const _ACCESSORY_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET: usize = 256;
  #[doc = "source-name: _accessoryDeformerParameterResourceHandles"]
  pub unsafe fn _accessory_deformer_parameter_resource_handles(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterresourcehandle; 28]{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_ACCESSORY_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _accessoryDeformerParameterResourceHandles"]
  pub unsafe fn set__accessory_deformer_parameter_resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterresourcehandle; 28]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ACCESSORY_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _animationWorkTables"]
  pub const _ANIMATION_WORK_TABLES_OFFSET: usize = 736;
  #[doc = "source-name: _animationWorkTables"]
  pub unsafe fn _animation_work_tables(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_animationworktableresourcehandle; 4]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ANIMATION_WORK_TABLES_OFFSET).cast())
  }
  #[doc = "source-name: _animationWorkTables"]
  pub unsafe fn set__animation_work_tables(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_animationworktableresourcehandle; 4]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ANIMATION_WORK_TABLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _bonamikLoadResourceHandles"]
  pub const _BONAMIK_LOAD_RESOURCE_HANDLES_OFFSET: usize = 872;
  #[doc = "source-name: _bonamikLoadResourceHandles"]
  pub unsafe fn _bonamik_load_resource_handles(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_bonamikloadresourcehandle; 7]{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_BONAMIK_LOAD_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _bonamikLoadResourceHandles"]
  pub unsafe fn set__bonamik_load_resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_bonamikloadresourcehandle;
      7]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_BONAMIK_LOAD_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _equipmentDeformerParameterResourceHandles"]
  pub const _EQUIPMENT_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET: usize = 32;
  #[doc = "source-name: _equipmentDeformerParameterResourceHandles"]
  pub unsafe fn _equipment_deformer_parameter_resource_handles(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterresourcehandle; 28]{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_EQUIPMENT_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _equipmentDeformerParameterResourceHandles"]
  pub unsafe fn set__equipment_deformer_parameter_resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterresourcehandle; 28]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_EQUIPMENT_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _extraSkeletonLoadResourceHandles"]
  pub const _EXTRA_SKELETON_LOAD_RESOURCE_HANDLES_OFFSET: usize = 792;
  #[doc = "source-name: _extraSkeletonLoadResourceHandles"]
  pub unsafe fn _extra_skeleton_load_resource_handles(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_extraskeletonloadresourcehandle; 1]{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_EXTRA_SKELETON_LOAD_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _extraSkeletonLoadResourceHandles"]
  pub unsafe fn set__extra_skeleton_load_resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_extraskeletonloadresourcehandle; 1]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_EXTRA_SKELETON_LOAD_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _kineDriverLoadResourceHandles"]
  pub const _KINE_DRIVER_LOAD_RESOURCE_HANDLES_OFFSET: usize = 816;
  #[doc = "source-name: _kineDriverLoadResourceHandles"]
  pub unsafe fn _kine_driver_load_resource_handles(&self) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_kinedriverloadresourcehandle; 7]{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_KINE_DRIVER_LOAD_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _kineDriverLoadResourceHandles"]
  pub unsafe fn set__kine_driver_load_resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_kinedriverloadresourcehandle; 7]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_KINE_DRIVER_LOAD_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _resourceHandles"]
  pub const _RESOURCE_HANDLES_OFFSET: usize = 8;
  #[doc = "source-name: _resourceHandles"]
  pub unsafe fn _resource_handles(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle; 115] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RESOURCE_HANDLES_OFFSET).cast())
  }
  #[doc = "source-name: _resourceHandles"]
  pub unsafe fn set__resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle;
      115]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_RESOURCE_HANDLES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterUtility {
  #[doc = "source-name: _retargetSkeletonResourceHandles"]
  pub const _RETARGET_SKELETON_RESOURCE_HANDLES_OFFSET: usize = 520;
  #[doc = "source-name: _retargetSkeletonResourceHandles"]
  pub unsafe fn _retarget_skeleton_resource_handles(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_skeletonresourcehandle; 7]
  {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_RETARGET_SKELETON_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _retargetSkeletonResourceHandles"]
  pub unsafe fn set__retarget_skeleton_resource_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_skeletonresourcehandle;
      7]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_RETARGET_SKELETON_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterUtility {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_9af6a753dd<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_9af6a753ddfe>()?;
    __andromeda_prepared.revalidate(context)
  }
}