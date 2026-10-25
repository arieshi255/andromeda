// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VfxObject {
  pub __storage: [u8; 912]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: ActorCaster"]
  pub const ACTOR_CASTER_OFFSET: usize = 296;
  #[doc = "source-name: ActorCaster"]
  pub unsafe fn actor_caster(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTOR_CASTER_OFFSET).cast())
  }
  #[doc = "source-name: ActorCaster"]
  pub unsafe fn set_actor_caster(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTOR_CASTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: ActorTarget"]
  pub const ACTOR_TARGET_OFFSET: usize = 304;
  #[doc = "source-name: ActorTarget"]
  pub unsafe fn actor_target(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTOR_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: ActorTarget"]
  pub unsafe fn set_actor_target(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTOR_TARGET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 608;
  #[doc = "source-name: Color"]
  pub unsafe fn color(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_OFFSET).cast())
  }
  #[doc = "source-name: Color"]
  pub unsafe fn set_color(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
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
impl VfxObject {
  #[doc = "source-name: FadeFarEnd"]
  pub const FADE_FAR_END_OFFSET: usize = 656;
  #[doc = "source-name: FadeFarEnd"]
  pub unsafe fn fade_far_end(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_FAR_END_OFFSET).cast())
  }
  #[doc = "source-name: FadeFarEnd"]
  pub unsafe fn set_fade_far_end(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FADE_FAR_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: FadeFarStart"]
  pub const FADE_FAR_START_OFFSET: usize = 648;
  #[doc = "source-name: FadeFarStart"]
  pub unsafe fn fade_far_start(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_FAR_START_OFFSET).cast())
  }
  #[doc = "source-name: FadeFarStart"]
  pub unsafe fn set_fade_far_start(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_FAR_START_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: FadeNearEnd"]
  pub const FADE_NEAR_END_OFFSET: usize = 640;
  #[doc = "source-name: FadeNearEnd"]
  pub unsafe fn fade_near_end(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_NEAR_END_OFFSET).cast())
  }
  #[doc = "source-name: FadeNearEnd"]
  pub unsafe fn set_fade_near_end(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_NEAR_END_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: FadeNearStart"]
  pub const FADE_NEAR_START_OFFSET: usize = 644;
  #[doc = "source-name: FadeNearStart"]
  pub unsafe fn fade_near_start(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_NEAR_START_OFFSET).cast())
  }
  #[doc = "source-name: FadeNearStart"]
  pub unsafe fn set_fade_near_start(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_NEAR_START_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: FadeOutFrames"]
  pub const FADE_OUT_FRAMES_OFFSET: usize = 600;
  #[doc = "source-name: FadeOutFrames"]
  pub unsafe fn fade_out_frames(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_OUT_FRAMES_OFFSET).cast())
  }
  #[doc = "source-name: FadeOutFrames"]
  pub unsafe fn set_fade_out_frames(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_OUT_FRAMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: SoftParticleFadeRange"]
  pub const SOFT_PARTICLE_FADE_RANGE_OFFSET: usize = 664;
  #[doc = "source-name: SoftParticleFadeRange"]
  pub unsafe fn soft_particle_fade_range(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SOFT_PARTICLE_FADE_RANGE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SoftParticleFadeRange"]
  pub unsafe fn set_soft_particle_fade_range(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_PARTICLE_FADE_RANGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: SomeFlags"]
  pub const SOME_FLAGS_OFFSET: usize = 584;
  #[doc = "source-name: SomeFlags"]
  pub unsafe fn some_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOME_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: SomeFlags"]
  pub unsafe fn set_some_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOME_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: Speed"]
  pub const SPEED_OFFSET: usize = 592;
  #[doc = "source-name: Speed"]
  pub unsafe fn speed(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPEED_OFFSET).cast())
  }
  #[doc = "source-name: Speed"]
  pub unsafe fn set_speed(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPEED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: StaticCaster"]
  pub const STATIC_CASTER_OFFSET: usize = 440;
  #[doc = "source-name: StaticCaster"]
  pub unsafe fn static_caster(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATIC_CASTER_OFFSET).cast())
  }
  #[doc = "source-name: StaticCaster"]
  pub unsafe fn set_static_caster(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATIC_CASTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: StaticTarget"]
  pub const STATIC_TARGET_OFFSET: usize = 448;
  #[doc = "source-name: StaticTarget"]
  pub unsafe fn static_target(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATIC_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: StaticTarget"]
  pub unsafe fn set_static_target(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATIC_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: Unk28C"]
  pub const UNK28C_OFFSET: usize = 652;
  #[doc = "source-name: Unk28C"]
  pub unsafe fn unk28c(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK28C_OFFSET).cast())
  }
  #[doc = "source-name: Unk28C"]
  pub unsafe fn set_unk28c(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK28C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: VfxResourceInstance"]
  pub const VFX_RESOURCE_INSTANCE_OFFSET: usize = 672;
  #[doc = "source-name: VfxResourceInstance"]
  pub unsafe fn vfx_resource_instance(&self) -> *mut crate::native::client::graphics::vfx::VfxResourceInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VFX_RESOURCE_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: VfxResourceInstance"]
  pub unsafe fn set_vfx_resource_instance(
    &mut self,
    value: *mut crate::native::client::graphics::vfx::VfxResourceInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VFX_RESOURCE_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::vfx_object_members::VfxObjectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::vfx_object_members::VfxObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
  #[doc = "source-name: ZCorrect"]
  pub const Z_CORRECT_OFFSET: usize = 660;
  #[doc = "source-name: ZCorrect"]
  pub unsafe fn z_correct(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::Z_CORRECT_OFFSET).cast())
  }
  #[doc = "source-name: ZCorrect"]
  pub unsafe fn set_z_correct(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::Z_CORRECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl VfxObject {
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
impl crate::native::client::graphics::scene::VfxObject {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_e0444e6fe5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta_seconds: f32,
    flags: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e0444e6fe597>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, delta_seconds, flags) });
    }
  }
}