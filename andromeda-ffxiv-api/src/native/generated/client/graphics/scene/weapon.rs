// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Weapon {
  pub __storage: [u8; 2656]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: AttachTarget"]
  pub const ATTACH_TARGET_OFFSET: usize = 2648;
  #[doc = "source-name: AttachTarget"]
  pub unsafe fn attach_target(&self) -> *mut crate::native::client::graphics::scene::CharacterBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACH_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: AttachTarget"]
  pub unsafe fn set_attach_target(&mut self, value: *mut crate::native::client::graphics::scene::CharacterBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACH_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: ChangedData"]
  pub const CHANGED_DATA_OFFSET: usize = 2640;
  #[doc = "source-name: ChangedData"]
  pub unsafe fn changed_data(&self) -> *mut crate::native::client::graphics::scene::weapon_members::ChangedWeaponData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGED_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ChangedData"]
  pub unsafe fn set_changed_data(
    &mut self,
    value: *mut crate::native::client::graphics::scene::weapon_members::ChangedWeaponData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHANGED_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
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
impl Weapon {
  #[doc = "source-name: Decal"]
  pub const DECAL_OFFSET: usize = 2616;
  #[doc = "source-name: Decal"]
  pub unsafe fn decal(&self) -> *mut crate::native::client::system::resource::handle::TextureResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DECAL_OFFSET).cast())
  }
  #[doc = "source-name: Decal"]
  pub unsafe fn set_decal(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DECAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: DecalId"]
  pub const DECAL_ID_OFFSET: usize = 2603;
  #[doc = "source-name: DecalId"]
  pub unsafe fn decal_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DECAL_ID_OFFSET).cast())
  }
  #[doc = "source-name: DecalId"]
  pub unsafe fn set_decal_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DECAL_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: FreeCompanyCrest"]
  pub const FREE_COMPANY_CREST_OFFSET: usize = 2624;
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
impl Weapon {
  #[doc = "source-name: MaterialId"]
  pub const MATERIAL_ID_OFFSET: usize = 2602;
  #[doc = "source-name: MaterialId"]
  pub unsafe fn material_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_ID_OFFSET).cast())
  }
  #[doc = "source-name: MaterialId"]
  pub unsafe fn set_material_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIAL_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: ModelSetId"]
  pub const MODEL_SET_ID_OFFSET: usize = 2592;
  #[doc = "source-name: ModelSetId"]
  pub unsafe fn model_set_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_SET_ID_OFFSET).cast())
  }
  #[doc = "source-name: ModelSetId"]
  pub unsafe fn set_model_set_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODEL_SET_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: SecondaryId"]
  pub const SECONDARY_ID_OFFSET: usize = 2594;
  #[doc = "source-name: SecondaryId"]
  pub unsafe fn secondary_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECONDARY_ID_OFFSET).cast())
  }
  #[doc = "source-name: SecondaryId"]
  pub unsafe fn set_secondary_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SECONDARY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: SlotFreeCompanyCrestBitfield"]
  pub const SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 2632;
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
impl Weapon {
  #[doc = "source-name: Stain0"]
  pub const STAIN0_OFFSET: usize = 2598;
  #[doc = "source-name: Stain0"]
  pub unsafe fn stain0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN0_OFFSET).cast())
  }
  #[doc = "source-name: Stain0"]
  pub unsafe fn set_stain0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: Stain1"]
  pub const STAIN1_OFFSET: usize = 2599;
  #[doc = "source-name: Stain1"]
  pub unsafe fn stain1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN1_OFFSET).cast())
  }
  #[doc = "source-name: Stain1"]
  pub unsafe fn set_stain1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: Variant"]
  pub const VARIANT_OFFSET: usize = 2596;
  #[doc = "source-name: Variant"]
  pub unsafe fn variant(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: Variant"]
  pub unsafe fn set_variant(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VARIANT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: VfxId"]
  pub const VFX_ID_OFFSET: usize = 2606;
  #[doc = "source-name: VfxId"]
  pub unsafe fn vfx_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_ID_OFFSET).cast())
  }
  #[doc = "source-name: VfxId"]
  pub unsafe fn set_vfx_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VFX_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::weapon_members::WeaponVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::weapon_members::WeaponVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
  #[doc = "source-name: CharacterBase.AnimationsToLoad"]
  pub const BASE_CHARACTER_BASE_ANIMATIONS_TO_LOAD_OFFSET: usize = 872;
  #[doc = "source-name: CharacterBase.AnimationsToLoad"]  pub unsafe fn base_character_base_animations_to_load_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_partialanimationpackresourceha_653fd9a9{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARACTER_BASE_ANIMATIONS_TO_LOAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
impl Weapon {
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
#[repr(C)]
pub struct WeaponCreateInfo {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponCreateInfo {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WeaponCreateInfoBytes {
  pub __storage: [u8; 9]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponCreateInfoBytes {
  pub const SOURCE_EXTENT: usize = 9;
  pub const SOURCE_STRIDE: usize = 9;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponCreateInfoBytes {
  #[doc = "source-name: AnimationVariant"]
  pub const ANIMATION_VARIANT_OFFSET: usize = 8;
  #[doc = "source-name: AnimationVariant"]
  pub fn animation_variant(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ANIMATION_VARIANT_OFFSET..Self::ANIMATION_VARIANT_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AnimationVariant"]
  pub fn set_animation_variant(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ANIMATION_VARIANT_OFFSET..Self::ANIMATION_VARIANT_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponCreateInfoBytes {
  #[doc = "source-name: WeaponModelId"]
  pub const WEAPON_MODEL_ID_OFFSET: usize = 0;
  #[doc = "source-name: WeaponModelId"]
  pub fn weapon_model_id(&self) -> Option<crate::native::client::game::character::WeaponModelId> {
    let bytes = self
      .__storage
      .get(Self::WEAPON_MODEL_ID_OFFSET..Self::WEAPON_MODEL_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: WeaponModelId"]
  pub fn set_weapon_model_id(&mut self, value: crate::native::client::game::character::WeaponModelId) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::WEAPON_MODEL_ID_OFFSET..Self::WEAPON_MODEL_ID_OFFSET + 8)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Weapon {
  /// source-name: Create
  /// Generated native callable for Create.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_dfe12f8517<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    weapon_data: *mut crate::native::client::graphics::scene::WeaponCreateInfo
  ) -> Result<*mut crate::native::client::graphics::scene::Weapon, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dfe12f8517eb>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::client::graphics::scene::WeaponCreateInfo
      ) -> *mut crate::native::client::graphics::scene::Weapon =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(weapon_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Weapon {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_458a747cec<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::Weapon, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_458a747cec18>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::client::graphics::scene::Weapon =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Weapon {
  /// source-name: Initialize
  /// Generated native callable for Initialize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_a855f6568f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    weapon_data: *mut crate::native::client::graphics::scene::WeaponCreateInfo
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a855f6568f3a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::WeaponCreateInfo
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, weapon_data) });
    }
  }
}