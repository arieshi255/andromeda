// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BgObject {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: CachedTransform"]
  pub const CACHED_TRANSFORM_OFFSET: usize = 176;
  #[doc = "source-name: CachedTransform"]
  pub unsafe fn cached_transform(&self) -> *mut crate::native::client::graphics::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CACHED_TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: CachedTransform"]
  pub unsafe fn set_cached_transform(&mut self, value: *mut crate::native::client::graphics::Transform) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CACHED_TRANSFORM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: CachedTransformMatrices"]
  pub const CACHED_TRANSFORM_MATRICES_OFFSET: usize = 160;
  #[doc = "source-name: CachedTransformMatrices"]
  pub unsafe fn cached_transform_matrices(&self) -> *mut crate::native::common::math::Matrix4x4 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CACHED_TRANSFORM_MATRICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CachedTransformMatrices"]
  pub unsafe fn set_cached_transform_matrices(&mut self, value: *mut crate::native::common::math::Matrix4x4) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CACHED_TRANSFORM_MATRICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 208;
  #[doc = "source-name: Color"]
  pub unsafe fn color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_OFFSET).cast())
  }
  #[doc = "source-name: Color"]
  pub unsafe fn set_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: ColorIntensity"]
  pub const COLOR_INTENSITY_OFFSET: usize = 206;
  #[doc = "source-name: ColorIntensity"]
  pub unsafe fn color_intensity(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_INTENSITY_OFFSET).cast())
  }
  #[doc = "source-name: ColorIntensity"]
  pub unsafe fn set_color_intensity(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLOR_INTENSITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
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
impl BgObject {
  #[doc = "source-name: LoadedAnimationData"]
  pub const LOADED_ANIMATION_DATA_OFFSET: usize = 184;
  #[doc = "source-name: LoadedAnimationData"]
  pub unsafe fn loaded_animation_data(&self) -> *mut crate::native::client::graphics::scene::BgObjectAnimationData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOADED_ANIMATION_DATA_OFFSET).cast())
  }
  #[doc = "source-name: LoadedAnimationData"]
  pub unsafe fn set_loaded_animation_data(
    &mut self,
    value: *mut crate::native::client::graphics::scene::BgObjectAnimationData
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOADED_ANIMATION_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: ModelResourceHandle"]
  pub const MODEL_RESOURCE_HANDLE_OFFSET: usize = 144;
  #[doc = "source-name: ModelResourceHandle"]
  pub unsafe fn model_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ModelResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ModelResourceHandle"]
  pub unsafe fn set_model_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ModelResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODEL_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: StainBuffer"]
  pub const STAIN_BUFFER_OFFSET: usize = 168;
  #[doc = "source-name: StainBuffer"]
  pub unsafe fn stain_buffer(&self) -> *mut crate::native::client::graphics::scene::BgObjectStainBuffer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: StainBuffer"]
  pub unsafe fn set_stain_buffer(&mut self, value: *mut crate::native::client::graphics::scene::BgObjectStainBuffer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN_BUFFER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::bg_object_members::BgObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
impl BgObject {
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
#[repr(C, align(8))]
pub struct BgObjectAnimationData {
  #[doc = "source-name: SkeletonAnimationContainer"]
  pub skeleton_animation_container:
    crate::native::client::graphics::scene::character_base_members::SkeletonAnimationContainer,
  #[doc = "source-name: AsyncSkeletonResourceHandle"]
  pub async_skeleton_resource_handle: *mut crate::native::client::system::resource::handle::SkeletonResourceHandle,
  #[doc = "source-name: AsyncPapResourceHandle"]
  pub async_pap_resource_handle: *mut crate::native::client::system::resource::handle::ResourceHandle,
  #[doc = "source-name: RenderSkeleton"]
  pub render_skeleton: *mut crate::native::client::graphics::render::Skeleton,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct BgObjectStainBuffer {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObjectStainBuffer {
  #[doc = "source-name: LinearFloatColor"]
  pub const LINEAR_FLOAT_COLOR_OFFSET: usize = 4;
  #[doc = "source-name: LinearFloatColor"]
  pub unsafe fn linear_float_color(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINEAR_FLOAT_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: LinearFloatColor"]
  pub unsafe fn set_linear_float_color(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINEAR_FLOAT_COLOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObjectStainBuffer {
  #[doc = "source-name: LoadedResource"]
  pub const LOADED_RESOURCE_OFFSET: usize = 24;
  #[doc = "source-name: LoadedResource"]
  pub unsafe fn loaded_resource(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOADED_RESOURCE_OFFSET).cast())
  }
  #[doc = "source-name: LoadedResource"]
  pub unsafe fn set_loaded_resource(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOADED_RESOURCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObjectStainBuffer {
  #[doc = "source-name: LoadingResource"]
  pub const LOADING_RESOURCE_OFFSET: usize = 32;
  #[doc = "source-name: LoadingResource"]
  pub unsafe fn loading_resource(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOADING_RESOURCE_OFFSET).cast())
  }
  #[doc = "source-name: LoadingResource"]
  pub unsafe fn set_loading_resource(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOADING_RESOURCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObjectStainBuffer {
  #[doc = "source-name: SrgbByteColor"]
  pub const SRGB_BYTE_COLOR_OFFSET: usize = 0;
  #[doc = "source-name: SrgbByteColor"]
  pub unsafe fn srgb_byte_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SRGB_BYTE_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: SrgbByteColor"]
  pub unsafe fn set_srgb_byte_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SRGB_BYTE_COLOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgObjectStainBuffer {
  #[doc = "source-name: _flags"]
  pub const _FLAGS_OFFSET: usize = 48;
  #[doc = "source-name: _flags"]
  pub unsafe fn _flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _flags"]
  pub unsafe fn set__flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FLAGS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::BgObject {
  /// source-name: ResetFlags
  /// Generated native callable for ResetFlags.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_flags_b2761219a6<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2761219a6e3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::BgObjectStainBuffer {
  /// source-name: Initialize
  /// Generated native callable for Initialize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_c0925a2eef<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    model_resource: *mut crate::native::client::system::resource::handle::ModelResourceHandle
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c0925a2eefa7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::ModelResourceHandle
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, model_resource) });
    }
  }
}