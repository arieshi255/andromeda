// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Camera {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 240;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: LookAtVector"]
  pub const LOOK_AT_VECTOR_OFFSET: usize = 128;
  #[doc = "source-name: LookAtVector"]
  pub unsafe fn look_at_vector(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOOK_AT_VECTOR_OFFSET).cast())
  }
  #[doc = "source-name: LookAtVector"]
  pub unsafe fn set_look_at_vector(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOOK_AT_VECTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object"]
  pub const OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: Object"]
  pub unsafe fn object(&self) -> crate::native::client::graphics::scene::Object {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: Object"]
  pub unsafe fn set_object(&mut self, value: crate::native::client::graphics::scene::Object) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: RenderCamera"]
  pub const RENDER_CAMERA_OFFSET: usize = 224;
  #[doc = "source-name: RenderCamera"]
  pub unsafe fn render_camera(&self) -> *mut crate::native::client::graphics::render::Camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RENDER_CAMERA_OFFSET).cast())
  }
  #[doc = "source-name: RenderCamera"]
  pub unsafe fn set_render_camera(&mut self, value: *mut crate::native::client::graphics::render::Camera) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RENDER_CAMERA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Vector_1"]
  pub const VECTOR_1_OFFSET: usize = 144;
  #[doc = "source-name: Vector_1"]
  pub unsafe fn vector_1(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VECTOR_1_OFFSET).cast())
  }
  #[doc = "source-name: Vector_1"]
  pub unsafe fn set_vector_1(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VECTOR_1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: ViewMatrix"]
  pub const VIEW_MATRIX_OFFSET: usize = 160;
  #[doc = "source-name: ViewMatrix"]
  pub unsafe fn view_matrix(&self) -> crate::native::common::math::Matrix4x4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEW_MATRIX_OFFSET).cast())
  }
  #[doc = "source-name: ViewMatrix"]
  pub unsafe fn set_view_matrix(&mut self, value: crate::native::common::math::Matrix4x4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VIEW_MATRIX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::camera_members::CameraVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::camera_members::CameraVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.ChildObject"]
  pub const BASE_OBJECT_CHILD_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: Object.ChildObject"]
  pub unsafe fn base_object_child_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.NextSiblingObject"]
  pub const BASE_OBJECT_NEXT_SIBLING_OBJECT_OFFSET: usize = 40;
  #[doc = "source-name: Object.NextSiblingObject"]
  pub unsafe fn base_object_next_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_NEXT_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.ObjectFlags"]
  pub const BASE_OBJECT_OBJECT_FLAGS_OFFSET: usize = 56;
  #[doc = "source-name: Object.ObjectFlags"]
  pub unsafe fn base_object_object_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.ParentObject"]
  pub const BASE_OBJECT_PARENT_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: Object.ParentObject"]
  pub unsafe fn base_object_parent_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_PARENT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.Position"]
  pub const BASE_OBJECT_POSITION_OFFSET: usize = 80;
  #[doc = "source-name: Object.Position"]
  pub unsafe fn base_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.PreviousSiblingObject"]
  pub const BASE_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: Object.PreviousSiblingObject"]
  pub unsafe fn base_object_previous_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.Rotation"]
  pub const BASE_OBJECT_ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: Object.Rotation"]
  pub unsafe fn base_object_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.Scale"]
  pub const BASE_OBJECT_SCALE_OFFSET: usize = 112;
  #[doc = "source-name: Object.Scale"]
  pub unsafe fn base_object_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Camera {
  #[doc = "source-name: Object.VirtualTable"]
  pub const BASE_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Object.VirtualTable"]
  pub unsafe fn base_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::object_members::ObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Camera {
  /// source-name: ScreenPointToRay
  /// Generated native callable for ScreenPointToRay.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn screen_point_to_ray_c83fd479ed<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    ray: *mut crate::native::client::graphics::Ray,
    x: i32,
    y: i32
  ) -> Result<*mut crate::native::client::graphics::Ray, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c83fd479edec>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::Ray,
        i32,
        i32
      ) -> *mut crate::native::client::graphics::Ray = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, ray, x, y) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Camera {
  /// source-name: WorldToScreenPoint
  /// Generated native callable for WorldToScreenPoint.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn world_to_screen_point_95edb80877<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    screen_point: *mut crate::native::common::math::Vector2,
    world_point: *mut crate::native::common::math::Vector3
  ) -> Result<*mut crate::native::common::math::Vector2, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_95edb80877a9>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::common::math::Vector2,
        *mut crate::native::common::math::Vector3
      ) -> *mut crate::native::common::math::Vector2 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(screen_point, world_point) });
    }
  }
}