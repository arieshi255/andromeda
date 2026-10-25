// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterBase {
  pub __storage: [u8; 2592]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: AgeGameSecondsLooping"]
  pub const AGE_GAME_SECONDS_LOOPING_OFFSET: usize = 2480;
  #[doc = "source-name: AgeGameSecondsLooping"]
  pub unsafe fn age_game_seconds_looping(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AGE_GAME_SECONDS_LOOPING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AgeGameSecondsLooping"]
  pub unsafe fn set_age_game_seconds_looping(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGE_GAME_SECONDS_LOOPING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: AnimationFlags"]
  pub const ANIMATION_FLAGS_OFFSET: usize = 2384;
  #[doc = "source-name: AnimationFlags"]
  pub unsafe fn animation_flags(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: AnimationFlags"]
  pub unsafe fn set_animation_flags(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATION_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: AnimationLoadDoneBits"]
  pub const ANIMATION_LOAD_DONE_BITS_OFFSET: usize = 756;
  #[doc = "source-name: AnimationLoadDoneBits"]
  pub unsafe fn animation_load_done_bits(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMATION_LOAD_DONE_BITS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimationLoadDoneBits"]
  pub unsafe fn set_animation_load_done_bits(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_LOAD_DONE_BITS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: AnimationLoadInProgressBits"]
  pub const ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET: usize = 752;
  #[doc = "source-name: AnimationLoadInProgressBits"]
  pub unsafe fn animation_load_in_progress_bits(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimationLoadInProgressBits"]
  pub unsafe fn set_animation_load_in_progress_bits(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: AnimationVariant"]
  pub const ANIMATION_VARIANT_OFFSET: usize = 2392;
  #[doc = "source-name: AnimationVariant"]
  pub unsafe fn animation_variant(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: AnimationVariant"]
  pub unsafe fn set_animation_variant(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATION_VARIANT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: AnimationsToLoad"]
  pub const ANIMATIONS_TO_LOAD_OFFSET: usize = 872;
  #[doc = "source-name: AnimationsToLoad"]
  pub unsafe fn animations_to_load(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_partialanimationpackresourceha_653fd9a9{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATIONS_TO_LOAD_OFFSET).cast())
  }
  #[doc = "source-name: AnimationsToLoad"]
  pub unsafe fn set_animations_to_load(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_partialanimationpackresourceha_653fd9a9
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATIONS_TO_LOAD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: Attach"]
  pub const ATTACH_OFFSET: usize = 216;
  #[doc = "source-name: Attach"]
  pub unsafe fn attach(&self) -> crate::native::client::graphics::scene::Attach {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACH_OFFSET).cast())
  }
  #[doc = "source-name: Attach"]
  pub unsafe fn set_attach(&mut self, value: crate::native::client::graphics::scene::Attach) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTACH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: BoneKineDriverModule"]
  pub const BONE_KINE_DRIVER_MODULE_OFFSET: usize = 352;
  #[doc = "source-name: BoneKineDriverModule"]
  pub unsafe fn bone_kine_driver_module(&self) -> *mut crate::native::client::graphics::physics::BoneKineDriverModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_KINE_DRIVER_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: BoneKineDriverModule"]
  pub unsafe fn set_bone_kine_driver_module(
    &mut self,
    value: *mut crate::native::client::graphics::physics::BoneKineDriverModule
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BONE_KINE_DRIVER_MODULE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: BonePhysicsModule"]
  pub const BONE_PHYSICS_MODULE_OFFSET: usize = 344;
  #[doc = "source-name: BonePhysicsModule"]
  pub unsafe fn bone_physics_module(&self) -> *mut crate::native::client::graphics::physics::BonePhysicsModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_PHYSICS_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: BonePhysicsModule"]
  pub unsafe fn set_bone_physics_module(
    &mut self,
    value: *mut crate::native::client::graphics::physics::BonePhysicsModule
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BONE_PHYSICS_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: CharacterDataCBuffer"]
  pub const CHARACTER_DATA_C_BUFFER_OFFSET: usize = 624;
  #[doc = "source-name: CharacterDataCBuffer"]
  pub unsafe fn character_data_c_buffer(&self) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_DATA_C_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: CharacterDataCBuffer"]
  pub unsafe fn set_character_data_c_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::ConstantBuffer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_DATA_C_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: ColorTableTextures"]
  pub const COLOR_TABLE_TEXTURES_OFFSET: usize = 648;
  #[doc = "source-name: ColorTableTextures"]
  pub unsafe fn color_table_textures(&self) -> *mut *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_TABLE_TEXTURES_OFFSET).cast())
  }
  #[doc = "source-name: ColorTableTextures"]
  pub unsafe fn set_color_table_textures(&mut self, value: *mut *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLOR_TABLE_TEXTURES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject"]
  pub const DRAW_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject"]
  pub unsafe fn draw_object(&self) -> crate::native::client::graphics::scene::DrawObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DrawObject"]
  pub unsafe fn set_draw_object(&mut self, value: crate::native::client::graphics::scene::DrawObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: EID"]
  pub const EID_OFFSET: usize = 856;
  #[doc = "source-name: EID"]
  pub unsafe fn eid(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EID_OFFSET).cast())
  }
  #[doc = "source-name: EID"]
  pub unsafe fn set_eid(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: FacePapHandle"]
  pub const FACE_PAP_HANDLE_OFFSET: usize = 976;
  #[doc = "source-name: FacePapHandle"]
  pub unsafe fn face_pap_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FACE_PAP_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: FacePapHandle"]
  pub unsafe fn set_face_pap_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FACE_PAP_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: ForcedWetness"]
  pub const FORCED_WETNESS_OFFSET: usize = 748;
  #[doc = "source-name: ForcedWetness"]
  pub unsafe fn forced_wetness(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FORCED_WETNESS_OFFSET).cast())
  }
  #[doc = "source-name: ForcedWetness"]
  pub unsafe fn set_forced_wetness(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FORCED_WETNESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: GlobalScale"]
  pub const GLOBAL_SCALE_OFFSET: usize = 672;
  #[doc = "source-name: GlobalScale"]
  pub unsafe fn global_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLOBAL_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: GlobalScale"]
  pub unsafe fn set_global_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GLOBAL_SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: HasModelFilesInSlotLoaded"]
  pub const HAS_MODEL_FILES_IN_SLOT_LOADED_OFFSET: usize = 764;
  #[doc = "source-name: HasModelFilesInSlotLoaded"]
  pub unsafe fn has_model_files_in_slot_loaded(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_MODEL_FILES_IN_SLOT_LOADED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasModelFilesInSlotLoaded"]
  pub unsafe fn set_has_model_files_in_slot_loaded(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_MODEL_FILES_IN_SLOT_LOADED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: HasModelInSlotLoaded"]
  pub const HAS_MODEL_IN_SLOT_LOADED_OFFSET: usize = 760;
  #[doc = "source-name: HasModelInSlotLoaded"]
  pub unsafe fn has_model_in_slot_loaded(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_MODEL_IN_SLOT_LOADED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasModelInSlotLoaded"]
  pub unsafe fn set_has_model_in_slot_loaded(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_MODEL_IN_SLOT_LOADED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: IMCArray"]
  pub const IMC_ARRAY_OFFSET: usize = 864;
  #[doc = "source-name: IMCArray"]
  pub unsafe fn imc_array(&self) -> *mut *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IMC_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: IMCArray"]
  pub unsafe fn set_imc_array(&mut self, value: *mut *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IMC_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: MaterialAnimationLoadInProgressBits"]
  pub const MATERIAL_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET: usize = 2336;
  #[doc = "source-name: MaterialAnimationLoadInProgressBits"]
  pub unsafe fn material_animation_load_in_progress_bits(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialAnimationLoadInProgressBits"]
  pub unsafe fn set_material_animation_load_in_progress_bits(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: MaterialAnimationPacks"]
  pub const MATERIAL_ANIMATION_PACKS_OFFSET: usize = 2376;
  #[doc = "source-name: MaterialAnimationPacks"]
  pub unsafe fn material_animation_packs(
    &self
  ) -> *mut *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_ANIMATION_PACKS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialAnimationPacks"]
  pub unsafe fn set_material_animation_packs(
    &mut self,
    value: *mut *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_ANIMATION_PACKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: MaterialAnimationSkeleton"]
  pub const MATERIAL_ANIMATION_SKELETON_OFFSET: usize = 2368;
  #[doc = "source-name: MaterialAnimationSkeleton"]
  pub unsafe fn material_animation_skeleton(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SkeletonResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_ANIMATION_SKELETON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialAnimationSkeleton"]
  pub unsafe fn set_material_animation_skeleton(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SkeletonResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_ANIMATION_SKELETON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: Materials"]
  pub const MATERIALS_OFFSET: usize = 848;
  #[doc = "source-name: Materials"]
  pub unsafe fn materials(&self) -> *mut *mut crate::native::client::system::resource::handle::MaterialResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIALS_OFFSET).cast())
  }
  #[doc = "source-name: Materials"]
  pub unsafe fn set_materials(
    &mut self,
    value: *mut *mut crate::native::client::system::resource::handle::MaterialResourceHandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIALS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: ModelScale"]
  pub const MODEL_SCALE_OFFSET: usize = 676;
  #[doc = "source-name: ModelScale"]
  pub unsafe fn model_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: ModelScale"]
  pub unsafe fn set_model_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODEL_SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: Models"]
  pub const MODELS_OFFSET: usize = 168;
  #[doc = "source-name: Models"]
  pub unsafe fn models(&self) -> *mut *mut crate::native::client::graphics::render::Model {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODELS_OFFSET).cast())
  }
  #[doc = "source-name: Models"]
  pub unsafe fn set_models(&mut self, value: *mut *mut crate::native::client::graphics::render::Model) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODELS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: PerSlotStagingArea"]
  pub const PER_SLOT_STAGING_AREA_OFFSET: usize = 776;
  #[doc = "source-name: PerSlotStagingArea"]
  pub unsafe fn per_slot_staging_area(
    &self
  ) -> *mut crate::native::client::graphics::scene::character_base_members::SlotStagingArea {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PER_SLOT_STAGING_AREA_OFFSET).cast())
  }
  #[doc = "source-name: PerSlotStagingArea"]
  pub unsafe fn set_per_slot_staging_area(
    &mut self,
    value: *mut crate::native::client::graphics::scene::character_base_members::SlotStagingArea
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PER_SLOT_STAGING_AREA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: PostBoneDeformer"]
  pub const POST_BONE_DEFORMER_OFFSET: usize = 336;
  #[doc = "source-name: PostBoneDeformer"]
  pub unsafe fn post_bone_deformer(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POST_BONE_DEFORMER_OFFSET).cast())
  }
  #[doc = "source-name: PostBoneDeformer"]
  pub unsafe fn set_post_bone_deformer(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POST_BONE_DEFORMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: RenderMaterialCallback"]
  pub const RENDER_MATERIAL_CALLBACK_OFFSET: usize = 408;
  #[doc = "source-name: RenderMaterialCallback"]
  pub unsafe fn render_material_callback(
    &self
  ) -> crate::native::client::graphics::render::model_renderer_members::Callback {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RENDER_MATERIAL_CALLBACK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RenderMaterialCallback"]
  pub unsafe fn set_render_material_callback(
    &mut self,
    value: crate::native::client::graphics::render::model_renderer_members::Callback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RENDER_MATERIAL_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: RenderModelCallback"]
  pub const RENDER_MODEL_CALLBACK_OFFSET: usize = 376;
  #[doc = "source-name: RenderModelCallback"]
  pub unsafe fn render_model_callback(
    &self
  ) -> crate::native::client::graphics::render::model_renderer_members::Callback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_MODEL_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: RenderModelCallback"]
  pub unsafe fn set_render_model_callback(
    &mut self,
    value: crate::native::client::graphics::render::model_renderer_members::Callback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RENDER_MODEL_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: Skeleton"]
  pub const SKELETON_OFFSET: usize = 160;
  #[doc = "source-name: Skeleton"]
  pub unsafe fn skeleton(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: Skeleton"]
  pub unsafe fn set_skeleton(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKELETON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: SlotCount"]
  pub const SLOT_COUNT_OFFSET: usize = 156;
  #[doc = "source-name: SlotCount"]
  pub unsafe fn slot_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SlotCount"]
  pub unsafe fn set_slot_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOT_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: StateFlags"]
  pub const STATE_FLAGS_OFFSET: usize = 144;
  #[doc = "source-name: StateFlags"]
  pub unsafe fn state_flags(&self) -> crate::native::client::graphics::scene::character_base_members::StateFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: StateFlags"]
  pub unsafe fn set_state_flags(
    &mut self,
    value: crate::native::client::graphics::scene::character_base_members::StateFlag
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: SwimmingWetness"]
  pub const SWIMMING_WETNESS_OFFSET: usize = 740;
  #[doc = "source-name: SwimmingWetness"]
  pub unsafe fn swimming_wetness(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWIMMING_WETNESS_OFFSET).cast())
  }
  #[doc = "source-name: SwimmingWetness"]
  pub unsafe fn set_swimming_wetness(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SWIMMING_WETNESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: TargetStatus"]
  pub const TARGET_STATUS_OFFSET: usize = 684;
  #[doc = "source-name: TargetStatus"]
  pub unsafe fn target_status(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: TargetStatus"]
  pub unsafe fn set_target_status(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: TempData"]
  pub const TEMP_DATA_OFFSET: usize = 768;
  #[doc = "source-name: TempData"]
  pub unsafe fn temp_data(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEMP_DATA_OFFSET).cast())
  }
  #[doc = "source-name: TempData"]
  pub unsafe fn set_temp_data(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEMP_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: Tint"]
  pub const TINT_OFFSET: usize = 656;
  #[doc = "source-name: Tint"]
  pub unsafe fn tint(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TINT_OFFSET).cast())
  }
  #[doc = "source-name: Tint"]
  pub unsafe fn set_tint(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TINT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: TransparencyDelta"]
  pub const TRANSPARENCY_DELTA_OFFSET: usize = 680;
  #[doc = "source-name: TransparencyDelta"]
  pub unsafe fn transparency_delta(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSPARENCY_DELTA_OFFSET).cast())
  }
  #[doc = "source-name: TransparencyDelta"]
  pub unsafe fn set_transparency_delta(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSPARENCY_DELTA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: UnkCBuffer"]
  pub const UNK_C_BUFFER_OFFSET: usize = 632;
  #[doc = "source-name: UnkCBuffer"]
  pub unsafe fn unk_c_buffer(&self) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: UnkCBuffer"]
  pub unsafe fn set_unk_c_buffer(&mut self, value: *mut crate::native::client::graphics::kernel::ConstantBuffer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C_BUFFER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: UnkCallback3"]
  pub const UNK_CALLBACK3_OFFSET: usize = 440;
  #[doc = "source-name: UnkCallback3"]
  pub unsafe fn unk_callback3(&self) -> crate::native::client::graphics::render::model_renderer_members::Callback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_CALLBACK3_OFFSET).cast())
  }
  #[doc = "source-name: UnkCallback3"]
  pub unsafe fn set_unk_callback3(
    &mut self,
    value: crate::native::client::graphics::render::model_renderer_members::Callback
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_CALLBACK3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: VfxResourceInstances"]
  pub const VFX_RESOURCE_INSTANCES_OFFSET: usize = 176;
  #[doc = "source-name: VfxResourceInstances"]
  pub unsafe fn vfx_resource_instances(&self) -> *mut *mut crate::native::client::graphics::vfx::VfxResourceInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_RESOURCE_INSTANCES_OFFSET).cast())
  }
  #[doc = "source-name: VfxResourceInstances"]
  pub unsafe fn set_vfx_resource_instances(
    &mut self,
    value: *mut *mut crate::native::client::graphics::vfx::VfxResourceInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VFX_RESOURCE_INSTANCES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: VfxScale"]
  pub const VFX_SCALE_OFFSET: usize = 548;
  #[doc = "source-name: VfxScale"]
  pub unsafe fn vfx_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: VfxScale"]
  pub unsafe fn set_vfx_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VFX_SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::character_base_members::CharacterBaseVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: WeatherWetness"]
  pub const WEATHER_WETNESS_OFFSET: usize = 736;
  #[doc = "source-name: WeatherWetness"]
  pub unsafe fn weather_wetness(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEATHER_WETNESS_OFFSET).cast())
  }
  #[doc = "source-name: WeatherWetness"]
  pub unsafe fn set_weather_wetness(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEATHER_WETNESS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: WetnessDepth"]
  pub const WETNESS_DEPTH_OFFSET: usize = 744;
  #[doc = "source-name: WetnessDepth"]
  pub unsafe fn wetness_depth(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WETNESS_DEPTH_OFFSET).cast())
  }
  #[doc = "source-name: WetnessDepth"]
  pub unsafe fn set_wetness_depth(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WETNESS_DEPTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: _skeletonAnimationContainers"]
  pub const _SKELETON_ANIMATION_CONTAINERS_OFFSET: usize = 984;
  #[doc = "source-name: _skeletonAnimationContainers"]
  pub unsafe fn _skeleton_animation_containers(
    &self
  ) -> [crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer; 5] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_SKELETON_ANIMATION_CONTAINERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _skeletonAnimationContainers"]
  pub unsafe fn set__skeleton_animation_containers(
    &mut self,
    value: [crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer; 5]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SKELETON_ANIMATION_CONTAINERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.ChildObject"]
  pub const BASE_DRAW_OBJECT_CHILD_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: DrawObject.ChildObject"]
  pub unsafe fn base_draw_object_child_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.Flags"]
  pub const BASE_DRAW_OBJECT_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: DrawObject.Flags"]
  pub unsafe fn base_draw_object_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.NextSiblingObject"]
  pub const BASE_DRAW_OBJECT_NEXT_SIBLING_OBJECT_OFFSET: usize = 40;
  #[doc = "source-name: DrawObject.NextSiblingObject"]
  pub unsafe fn base_draw_object_next_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_NEXT_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.Object"]
  pub const BASE_DRAW_OBJECT_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject.Object"]
  pub unsafe fn base_draw_object_object_ptr(&self) -> *const crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.ObjectFlags"]
  pub const BASE_DRAW_OBJECT_OBJECT_FLAGS_OFFSET: usize = 56;
  #[doc = "source-name: DrawObject.ObjectFlags"]
  pub unsafe fn base_draw_object_object_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.OutlineFlags"]
  pub const BASE_DRAW_OBJECT_OUTLINE_FLAGS_OFFSET: usize = 137;
  #[doc = "source-name: DrawObject.OutlineFlags"]
  pub unsafe fn base_draw_object_outline_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OUTLINE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.ParentObject"]
  pub const BASE_DRAW_OBJECT_PARENT_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: DrawObject.ParentObject"]
  pub unsafe fn base_draw_object_parent_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_PARENT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.Position"]
  pub const BASE_DRAW_OBJECT_POSITION_OFFSET: usize = 80;
  #[doc = "source-name: DrawObject.Position"]
  pub unsafe fn base_draw_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.PreviousSiblingObject"]
  pub const BASE_DRAW_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: DrawObject.PreviousSiblingObject"]
  pub unsafe fn base_draw_object_previous_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.Rotation"]
  pub const BASE_DRAW_OBJECT_ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: DrawObject.Rotation"]
  pub unsafe fn base_draw_object_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.Scale"]
  pub const BASE_DRAW_OBJECT_SCALE_OFFSET: usize = 112;
  #[doc = "source-name: DrawObject.Scale"]
  pub unsafe fn base_draw_object_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterBase {
  #[doc = "source-name: DrawObject.VirtualTable"]
  pub const BASE_DRAW_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject.VirtualTable"]
  pub unsafe fn base_draw_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: Create
  /// Generated native callable for Create.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_09471c71c8<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    model_id: u32,
    customize: *mut crate::native::client::game::character::CustomizeData,
    equip_data: *mut crate::native::client::game::character::EquipmentModelId,
    character_usage: u8
  ) -> Result<*mut crate::native::client::graphics::scene::CharacterBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_09471c71c8aa>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::client::game::character::CustomizeData,
        *mut crate::native::client::game::character::EquipmentModelId,
        u8
      )
        -> *mut crate::native::client::graphics::scene::CharacterBase =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(model_id, customize, equip_data, character_usage) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: CreateDeformer
  /// Generated native callable for CreateDeformer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_deformer_5ae5e12681<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_index: u32
  ) -> Result<isize, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5ae5e126819b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> isize =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: CreateRenderModel
  /// Generated native callable for CreateRenderModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_render_model_da23291b08<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    model_resource_handle: *mut crate::native::client::system::resource::handle::ModelResourceHandle,
    deformer: isize
  ) -> Result<*mut crate::native::client::graphics::render::Model, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_da23291b08d3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::ModelResourceHandle,
        isize
      ) -> *mut crate::native::client::graphics::render::Model =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          model_resource_handle,
          deformer
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: Destroy
  /// Generated native callable for Destroy.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn destroy_6adb9b363f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6adb9b363fac>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: GetDyeForSlot
  /// Generated native callable for GetDyeForSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_dye_for_slot_0a5aeee6d4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_index: u32,
    dye_index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a5aeee6d415>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot_index, dye_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: GetEquipmentSlotModel
  /// Generated native callable for GetEquipmentSlotModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_equipment_slot_model_a2778e577b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_slot_data: *mut crate::native::client::game::character::EquipmentModelId,
    slot: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a2778e577ba4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::EquipmentModelId,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_slot_data, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: GetGlassesSlotModel
  /// Generated native callable for GetGlassesSlotModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_glasses_slot_model_c3f029bbbc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_slot_data: *mut crate::native::client::game::character::EquipmentModelId,
    slot: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3f029bbbce1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::EquipmentModelId,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_slot_data, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: IsFreeCompanyCrestVisibleOnSlot
  /// Generated native callable for IsFreeCompanyCrestVisibleOnSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_free_company_crest_visible_on_slot_4c1716b468<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4c1716b46852>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: LoadSlot
  /// Generated native callable for LoadSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_slot_411d6f9873<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_411d6f98730e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: OnRenderMaterial
  /// Generated native callable for OnRenderMaterial.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_render_material_8256ed90a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    param: *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8256ed90a125>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, param) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: OnRenderModel
  /// Generated native callable for OnRenderModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_render_model_ba05a687cc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    model: *mut crate::native::client::graphics::render::Model
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ba05a687cc8c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::render::Model
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, model) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: PopulateAnimationsFromStaging
  /// Generated native callable for PopulateAnimationsFromStaging.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn populate_animations_from_staging_6130f79ab8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6130f79ab847>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: SetEquipmentSlotModel
  /// Generated native callable for SetEquipmentSlotModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_equipment_slot_model_64272c0637<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u32,
    slot_data: *mut crate::native::client::game::character::EquipmentModelId
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_64272c063730>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::character::EquipmentModelId
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot, slot_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: SetFreeCompanyCrest
  /// Generated native callable for SetFreeCompanyCrest.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_free_company_crest_94722321d3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_company_crest: *mut crate::native::client::graphics::kernel::Texture
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_94722321d3ab>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::kernel::Texture
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_company_crest) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: SetFreeCompanyCrestVisibleOnSlot
  /// Generated native callable for SetFreeCompanyCrestVisibleOnSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_free_company_crest_visible_on_slot_878e5a5c0f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u8,
    is_visible: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_878e5a5c0fae>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, slot, is_visible) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: SetGlassesSlotModel
  /// Generated native callable for SetGlassesSlotModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_glasses_slot_model_68395dcb1a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    glasses_slot: u32,
    slot_data: *mut crate::native::client::game::character::EquipmentModelId
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_68395dcb1aa0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::character::EquipmentModelId
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, glasses_slot, slot_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::CharacterBase {
  /// source-name: SetupSlotModel
  /// Generated native callable for SetupSlotModel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_slot_model_565d224e33<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot: u32
  ) -> Result<isize, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_565d224e3386>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> isize =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot) });
    }
  }
}