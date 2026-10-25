// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Demihuman {
  pub __storage: [u8; 2768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: ArmsDecal"]
  pub const ARMS_DECAL_OFFSET: usize = 2688;
  #[doc = "source-name: ArmsDecal"]
  pub unsafe fn arms_decal(&self) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMS_DECAL_OFFSET).cast())
  }
  #[doc = "source-name: ArmsDecal"]
  pub unsafe fn set_arms_decal(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ARMS_DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase"]
  pub const CHARACTER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterBase"]
  pub unsafe fn character_base(&self) -> crate::native::client::graphics::scene::CharacterBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_BASE_OFFSET).cast())
  }
  #[doc = "source-name: CharacterBase"]
  pub unsafe fn set_character_base(&mut self, value: crate::native::client::graphics::scene::CharacterBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHARACTER_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: FeetDecal"]
  pub const FEET_DECAL_OFFSET: usize = 2704;
  #[doc = "source-name: FeetDecal"]
  pub unsafe fn feet_decal(&self) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FEET_DECAL_OFFSET).cast())
  }
  #[doc = "source-name: FeetDecal"]
  pub unsafe fn set_feet_decal(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FEET_DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: FreeCompanyCrest"]
  pub const FREE_COMPANY_CREST_OFFSET: usize = 2720;
  #[doc = "source-name: FreeCompanyCrest"]
  pub unsafe fn free_company_crest(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FREE_COMPANY_CREST_OFFSET).cast())
  }
  #[doc = "source-name: FreeCompanyCrest"]
  pub unsafe fn set_free_company_crest(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FREE_COMPANY_CREST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: HeadDecal"]
  pub const HEAD_DECAL_OFFSET: usize = 2672;
  #[doc = "source-name: HeadDecal"]
  pub unsafe fn head_decal(&self) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEAD_DECAL_OFFSET).cast())
  }
  #[doc = "source-name: HeadDecal"]
  pub unsafe fn set_head_decal(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEAD_DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: LegsDecal"]
  pub const LEGS_DECAL_OFFSET: usize = 2696;
  #[doc = "source-name: LegsDecal"]
  pub unsafe fn legs_decal(&self) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEGS_DECAL_OFFSET).cast())
  }
  #[doc = "source-name: LegsDecal"]
  pub unsafe fn set_legs_decal(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEGS_DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: SlotFreeCompanyCrestBitfield"]
  pub const SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 2728;
  #[doc = "source-name: SlotFreeCompanyCrestBitfield"]
  pub unsafe fn slot_free_company_crest_bitfield(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SlotFreeCompanyCrestBitfield"]
  pub unsafe fn set_slot_free_company_crest_bitfield(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: TopDecal"]
  pub const TOP_DECAL_OFFSET: usize = 2680;
  #[doc = "source-name: TopDecal"]
  pub unsafe fn top_decal(&self) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOP_DECAL_OFFSET).cast())
  }
  #[doc = "source-name: TopDecal"]
  pub unsafe fn set_top_decal(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOP_DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::demihuman_members::DemihumanVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: _slotDecals"]
  pub const _SLOT_DECALS_OFFSET: usize = 2672;
  #[doc = "source-name: _slotDecals"]
  pub unsafe fn _slot_decals(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle; 5]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOT_DECALS_OFFSET).cast())
  }
  #[doc = "source-name: _slotDecals"]
  pub unsafe fn set__slot_decals(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle;
      5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOT_DECALS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.AgeGameSecondsLooping"]
  pub const BASE_CHARACTER_BASE_AGE_GAME_SECONDS_LOOPING_OFFSET: usize = 2480;
  #[doc = "source-name: CharacterBase.AgeGameSecondsLooping"]
  pub unsafe fn base_character_base_age_game_seconds_looping_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_AGE_GAME_SECONDS_LOOPING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.AnimationFlags"]
  pub const BASE_CHARACTER_BASE_ANIMATION_FLAGS_OFFSET: usize = 2384;
  #[doc = "source-name: CharacterBase.AnimationFlags"]
  pub unsafe fn base_character_base_animation_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ANIMATION_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.AnimationLoadDoneBits"]
  pub const BASE_CHARACTER_BASE_ANIMATION_LOAD_DONE_BITS_OFFSET: usize = 756;
  #[doc = "source-name: CharacterBase.AnimationLoadDoneBits"]
  pub unsafe fn base_character_base_animation_load_done_bits_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ANIMATION_LOAD_DONE_BITS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.AnimationLoadInProgressBits"]
  pub const BASE_CHARACTER_BASE_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET: usize = 752;
  #[doc = "source-name: CharacterBase.AnimationLoadInProgressBits"]
  pub unsafe fn base_character_base_animation_load_in_progress_bits_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.AnimationVariant"]
  pub const BASE_CHARACTER_BASE_ANIMATION_VARIANT_OFFSET: usize = 2392;
  #[doc = "source-name: CharacterBase.AnimationVariant"]
  pub unsafe fn base_character_base_animation_variant_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ANIMATION_VARIANT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.AnimationsToLoad"]
  pub const BASE_CHARACTER_BASE_ANIMATIONS_TO_LOAD_OFFSET: usize = 872;
  #[doc = "source-name: CharacterBase.AnimationsToLoad"]  pub unsafe fn base_character_base_animations_to_load_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_partialanimationpackresourceha_653fd9a9{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ANIMATIONS_TO_LOAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Attach"]
  pub const BASE_CHARACTER_BASE_ATTACH_OFFSET: usize = 216;
  #[doc = "source-name: CharacterBase.Attach"]
  pub unsafe fn base_character_base_attach_ptr(&self) -> *const crate::native::client::graphics::scene::Attach {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ATTACH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.BoneKineDriverModule"]
  pub const BASE_CHARACTER_BASE_BONE_KINE_DRIVER_MODULE_OFFSET: usize = 352;
  #[doc = "source-name: CharacterBase.BoneKineDriverModule"]
  pub unsafe fn base_character_base_bone_kine_driver_module_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::physics::BoneKineDriverModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_BONE_KINE_DRIVER_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.BonePhysicsModule"]
  pub const BASE_CHARACTER_BASE_BONE_PHYSICS_MODULE_OFFSET: usize = 344;
  #[doc = "source-name: CharacterBase.BonePhysicsModule"]
  pub unsafe fn base_character_base_bone_physics_module_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::physics::BonePhysicsModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_BONE_PHYSICS_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.CharacterDataCBuffer"]
  pub const BASE_CHARACTER_BASE_CHARACTER_DATA_C_BUFFER_OFFSET: usize = 624;
  #[doc = "source-name: CharacterBase.CharacterDataCBuffer"]
  pub unsafe fn base_character_base_character_data_c_buffer_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::ConstantBuffer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_CHARACTER_DATA_C_BUFFER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.ChildObject"]
  pub const BASE_CHARACTER_BASE_CHILD_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: CharacterBase.ChildObject"]
  pub unsafe fn base_character_base_child_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.ColorTableTextures"]
  pub const BASE_CHARACTER_BASE_COLOR_TABLE_TEXTURES_OFFSET: usize = 648;
  #[doc = "source-name: CharacterBase.ColorTableTextures"]
  pub unsafe fn base_character_base_color_table_textures_ptr(
    &self
  ) -> *const *mut *mut crate::native::client::graphics::kernel::Texture {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_COLOR_TABLE_TEXTURES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.DrawObject"]
  pub const BASE_CHARACTER_BASE_DRAW_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: CharacterBase.DrawObject"]
  pub unsafe fn base_character_base_draw_object_ptr(
    &self
  ) -> *const crate::native::client::graphics::scene::DrawObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_DRAW_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.EID"]
  pub const BASE_CHARACTER_BASE_EID_OFFSET: usize = 856;
  #[doc = "source-name: CharacterBase.EID"]
  pub unsafe fn base_character_base_eid_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_EID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.FacePapHandle"]
  pub const BASE_CHARACTER_BASE_FACE_PAP_HANDLE_OFFSET: usize = 976;
  #[doc = "source-name: CharacterBase.FacePapHandle"]
  pub unsafe fn base_character_base_face_pap_handle_ptr(
    &self
  ) -> *const *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_FACE_PAP_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Flags"]
  pub const BASE_CHARACTER_BASE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: CharacterBase.Flags"]
  pub unsafe fn base_character_base_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.ForcedWetness"]
  pub const BASE_CHARACTER_BASE_FORCED_WETNESS_OFFSET: usize = 748;
  #[doc = "source-name: CharacterBase.ForcedWetness"]
  pub unsafe fn base_character_base_forced_wetness_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_FORCED_WETNESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.GlobalScale"]
  pub const BASE_CHARACTER_BASE_GLOBAL_SCALE_OFFSET: usize = 672;
  #[doc = "source-name: CharacterBase.GlobalScale"]
  pub unsafe fn base_character_base_global_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_GLOBAL_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.HasModelFilesInSlotLoaded"]
  pub const BASE_CHARACTER_BASE_HAS_MODEL_FILES_IN_SLOT_LOADED_OFFSET: usize = 764;
  #[doc = "source-name: CharacterBase.HasModelFilesInSlotLoaded"]
  pub unsafe fn base_character_base_has_model_files_in_slot_loaded_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_HAS_MODEL_FILES_IN_SLOT_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.HasModelInSlotLoaded"]
  pub const BASE_CHARACTER_BASE_HAS_MODEL_IN_SLOT_LOADED_OFFSET: usize = 760;
  #[doc = "source-name: CharacterBase.HasModelInSlotLoaded"]
  pub unsafe fn base_character_base_has_model_in_slot_loaded_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_HAS_MODEL_IN_SLOT_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.IMCArray"]
  pub const BASE_CHARACTER_BASE_IMC_ARRAY_OFFSET: usize = 864;
  #[doc = "source-name: CharacterBase.IMCArray"]
  pub unsafe fn base_character_base_imc_array_ptr(&self) -> *const *mut *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_IMC_ARRAY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.MaterialAnimationLoadInProgressBits"]
  pub const BASE_CHARACTER_BASE_MATERIAL_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET: usize = 2336;
  #[doc = "source-name: CharacterBase.MaterialAnimationLoadInProgressBits"]
  pub unsafe fn base_character_base_material_animation_load_in_progress_bits_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_MATERIAL_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.MaterialAnimationPacks"]
  pub const BASE_CHARACTER_BASE_MATERIAL_ANIMATION_PACKS_OFFSET: usize = 2376;
  #[doc = "source-name: CharacterBase.MaterialAnimationPacks"]
  pub unsafe fn base_character_base_material_animation_packs_ptr(
    &self
  ) -> *const *mut *mut crate::native::client::system::resource::handle::ResourceHandle {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_MATERIAL_ANIMATION_PACKS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.MaterialAnimationSkeleton"]
  pub const BASE_CHARACTER_BASE_MATERIAL_ANIMATION_SKELETON_OFFSET: usize = 2368;
  #[doc = "source-name: CharacterBase.MaterialAnimationSkeleton"]
  pub unsafe fn base_character_base_material_animation_skeleton_ptr(
    &self
  ) -> *const *mut crate::native::client::system::resource::handle::SkeletonResourceHandle {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_MATERIAL_ANIMATION_SKELETON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Materials"]
  pub const BASE_CHARACTER_BASE_MATERIALS_OFFSET: usize = 848;
  #[doc = "source-name: CharacterBase.Materials"]
  pub unsafe fn base_character_base_materials_ptr(
    &self
  ) -> *const *mut *mut crate::native::client::system::resource::handle::MaterialResourceHandle {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_MATERIALS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.ModelScale"]
  pub const BASE_CHARACTER_BASE_MODEL_SCALE_OFFSET: usize = 676;
  #[doc = "source-name: CharacterBase.ModelScale"]
  pub unsafe fn base_character_base_model_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_MODEL_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Models"]
  pub const BASE_CHARACTER_BASE_MODELS_OFFSET: usize = 168;
  #[doc = "source-name: CharacterBase.Models"]
  pub unsafe fn base_character_base_models_ptr(
    &self
  ) -> *const *mut *mut crate::native::client::graphics::render::Model {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_MODELS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.NextSiblingObject"]
  pub const BASE_CHARACTER_BASE_NEXT_SIBLING_OBJECT_OFFSET: usize = 40;
  #[doc = "source-name: CharacterBase.NextSiblingObject"]
  pub unsafe fn base_character_base_next_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_NEXT_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.ObjectFlags"]
  pub const BASE_CHARACTER_BASE_OBJECT_FLAGS_OFFSET: usize = 56;
  #[doc = "source-name: CharacterBase.ObjectFlags"]
  pub unsafe fn base_character_base_object_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.OutlineFlags"]
  pub const BASE_CHARACTER_BASE_OUTLINE_FLAGS_OFFSET: usize = 137;
  #[doc = "source-name: CharacterBase.OutlineFlags"]
  pub unsafe fn base_character_base_outline_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_OUTLINE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.ParentObject"]
  pub const BASE_CHARACTER_BASE_PARENT_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: CharacterBase.ParentObject"]
  pub unsafe fn base_character_base_parent_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_PARENT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.PerSlotStagingArea"]
  pub const BASE_CHARACTER_BASE_PER_SLOT_STAGING_AREA_OFFSET: usize = 776;
  #[doc = "source-name: CharacterBase.PerSlotStagingArea"]
  pub unsafe fn base_character_base_per_slot_staging_area_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::character_base_members::SlotStagingArea {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_PER_SLOT_STAGING_AREA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Position"]
  pub const BASE_CHARACTER_BASE_POSITION_OFFSET: usize = 80;
  #[doc = "source-name: CharacterBase.Position"]
  pub unsafe fn base_character_base_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.PostBoneDeformer"]
  pub const BASE_CHARACTER_BASE_POST_BONE_DEFORMER_OFFSET: usize = 336;
  #[doc = "source-name: CharacterBase.PostBoneDeformer"]
  pub unsafe fn base_character_base_post_bone_deformer_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_POST_BONE_DEFORMER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.PreviousSiblingObject"]
  pub const BASE_CHARACTER_BASE_PREVIOUS_SIBLING_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: CharacterBase.PreviousSiblingObject"]
  pub unsafe fn base_character_base_previous_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_PREVIOUS_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.RenderMaterialCallback"]
  pub const BASE_CHARACTER_BASE_RENDER_MATERIAL_CALLBACK_OFFSET: usize = 408;
  #[doc = "source-name: CharacterBase.RenderMaterialCallback"]
  pub unsafe fn base_character_base_render_material_callback_ptr(
    &self
  ) -> *const crate::native::client::graphics::render::model_renderer_members::Callback {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_RENDER_MATERIAL_CALLBACK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.RenderModelCallback"]
  pub const BASE_CHARACTER_BASE_RENDER_MODEL_CALLBACK_OFFSET: usize = 376;
  #[doc = "source-name: CharacterBase.RenderModelCallback"]
  pub unsafe fn base_character_base_render_model_callback_ptr(
    &self
  ) -> *const crate::native::client::graphics::render::model_renderer_members::Callback {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_RENDER_MODEL_CALLBACK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Rotation"]
  pub const BASE_CHARACTER_BASE_ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: CharacterBase.Rotation"]
  pub unsafe fn base_character_base_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Scale"]
  pub const BASE_CHARACTER_BASE_SCALE_OFFSET: usize = 112;
  #[doc = "source-name: CharacterBase.Scale"]
  pub unsafe fn base_character_base_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Skeleton"]
  pub const BASE_CHARACTER_BASE_SKELETON_OFFSET: usize = 160;
  #[doc = "source-name: CharacterBase.Skeleton"]
  pub unsafe fn base_character_base_skeleton_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::render::Skeleton {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_SKELETON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.SlotCount"]
  pub const BASE_CHARACTER_BASE_SLOT_COUNT_OFFSET: usize = 156;
  #[doc = "source-name: CharacterBase.SlotCount"]
  pub unsafe fn base_character_base_slot_count_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_SLOT_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.StateFlags"]
  pub const BASE_CHARACTER_BASE_STATE_FLAGS_OFFSET: usize = 144;
  #[doc = "source-name: CharacterBase.StateFlags"]
  pub unsafe fn base_character_base_state_flags_ptr(
    &self
  ) -> *const crate::native::client::graphics::scene::character_base_members::StateFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_STATE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.SwimmingWetness"]
  pub const BASE_CHARACTER_BASE_SWIMMING_WETNESS_OFFSET: usize = 740;
  #[doc = "source-name: CharacterBase.SwimmingWetness"]
  pub unsafe fn base_character_base_swimming_wetness_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_SWIMMING_WETNESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.TargetStatus"]
  pub const BASE_CHARACTER_BASE_TARGET_STATUS_OFFSET: usize = 684;
  #[doc = "source-name: CharacterBase.TargetStatus"]
  pub unsafe fn base_character_base_target_status_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_TARGET_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.TempData"]
  pub const BASE_CHARACTER_BASE_TEMP_DATA_OFFSET: usize = 768;
  #[doc = "source-name: CharacterBase.TempData"]
  pub unsafe fn base_character_base_temp_data_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_TEMP_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.Tint"]
  pub const BASE_CHARACTER_BASE_TINT_OFFSET: usize = 656;
  #[doc = "source-name: CharacterBase.Tint"]
  pub unsafe fn base_character_base_tint_ptr(&self) -> *const crate::native::common::math::Vector4 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_TINT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.TransparencyDelta"]
  pub const BASE_CHARACTER_BASE_TRANSPARENCY_DELTA_OFFSET: usize = 680;
  #[doc = "source-name: CharacterBase.TransparencyDelta"]
  pub unsafe fn base_character_base_transparency_delta_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_TRANSPARENCY_DELTA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.UnkCBuffer"]
  pub const BASE_CHARACTER_BASE_UNK_C_BUFFER_OFFSET: usize = 632;
  #[doc = "source-name: CharacterBase.UnkCBuffer"]
  pub unsafe fn base_character_base_unk_c_buffer_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::ConstantBuffer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_UNK_C_BUFFER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.UnkCallback3"]
  pub const BASE_CHARACTER_BASE_UNK_CALLBACK3_OFFSET: usize = 440;
  #[doc = "source-name: CharacterBase.UnkCallback3"]
  pub unsafe fn base_character_base_unk_callback3_ptr(
    &self
  ) -> *const crate::native::client::graphics::render::model_renderer_members::Callback {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_UNK_CALLBACK3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.VfxResourceInstances"]
  pub const BASE_CHARACTER_BASE_VFX_RESOURCE_INSTANCES_OFFSET: usize = 176;
  #[doc = "source-name: CharacterBase.VfxResourceInstances"]
  pub unsafe fn base_character_base_vfx_resource_instances_ptr(
    &self
  ) -> *const *mut *mut crate::native::client::graphics::vfx::VfxResourceInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_VFX_RESOURCE_INSTANCES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.VfxScale"]
  pub const BASE_CHARACTER_BASE_VFX_SCALE_OFFSET: usize = 548;
  #[doc = "source-name: CharacterBase.VfxScale"]
  pub unsafe fn base_character_base_vfx_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_VFX_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.VirtualTable"]
  pub const BASE_CHARACTER_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharacterBase.VirtualTable"]
  pub unsafe fn base_character_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.WeatherWetness"]
  pub const BASE_CHARACTER_BASE_WEATHER_WETNESS_OFFSET: usize = 736;
  #[doc = "source-name: CharacterBase.WeatherWetness"]
  pub unsafe fn base_character_base_weather_wetness_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_WEATHER_WETNESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase.WetnessDepth"]
  pub const BASE_CHARACTER_BASE_WETNESS_DEPTH_OFFSET: usize = 744;
  #[doc = "source-name: CharacterBase.WetnessDepth"]
  pub unsafe fn base_character_base_wetness_depth_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_WETNESS_DEPTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Demihuman {
  #[doc = "source-name: CharacterBase._skeletonAnimationContainers"]
  pub const BASE_CHARACTER_BASE__SKELETON_ANIMATION_CONTAINERS_OFFSET: usize = 984;
  #[doc = "source-name: CharacterBase._skeletonAnimationContainers"]
  pub unsafe fn base_character_base__skeleton_animation_containers_ptr(
    &self
  ) -> *const [crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer; 5] {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE__SKELETON_ANIMATION_CONTAINERS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Demihuman {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_e55bf0928d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::Demihuman, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e55bf0928d8b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::graphics::scene::Demihuman =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Demihuman {
  /// source-name: SetupFromData
  /// Generated native callable for SetupFromData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_from_data_7cf5f27aad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data: *mut u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7cf5f27aad4c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, data) });
    }
  }
}