// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Object {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::graphics::scene::object_members::ObjectVirtualTable,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: ParentObject"]
  pub parent_object: *mut crate::native::client::graphics::scene::Object,
  #[doc = "source-name: PreviousSiblingObject"]
  pub previous_sibling_object: *mut crate::native::client::graphics::scene::Object,
  #[doc = "source-name: NextSiblingObject"]
  pub next_sibling_object: *mut crate::native::client::graphics::scene::Object,
  #[doc = "source-name: ChildObject"]
  pub child_object: *mut crate::native::client::graphics::scene::Object,
  #[doc = "source-name: ObjectFlags"]
  pub object_flags: u64,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: Position"]
  pub position: crate::native::common::math::Vector3,
  #[doc = "source-name: Rotation"]
  pub rotation: crate::native::common::math::Quaternion,
  #[doc = "source-name: Scale"]
  pub scale: crate::native::common::math::Vector3
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ObjectType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: BgObject"]
  pub const BG_OBJECT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: CharacterBase"]
  pub const CHARACTER_BASE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: CullingBox"]
  pub const CULLING_BOX: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: Decal"]
  pub const DECAL: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: EnvLocation"]
  pub const ENV_LOCATION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: EnvSpace"]
  pub const ENV_SPACE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: Light"]
  pub const LIGHT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: Object"]
  pub const OBJECT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: Terrain"]
  pub const TERRAIN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: UnkType10"]
  pub const UNK_TYPE10: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: UnkType6"]
  pub const UNK_TYPE6: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  #[doc = "source-name: VfxObject"]
  pub const VFX_OBJECT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Object {
  /// source-name: AddChild
  /// Generated native callable for AddChild.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_child_32b950512e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    child: *mut crate::native::client::graphics::scene::Object
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_32b950512e65>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::Object
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, child) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Object {
  /// source-name: CleanupRender
  /// Generated native callable for CleanupRender.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cleanup_render_7261b62b84<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7261b62b84bb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Object {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_08f4fe292b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::graphics::scene::Object, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_08f4fe292b27>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      ) -> *mut crate::native::client::graphics::scene::Object =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Object {
  /// source-name: OnAddedToWorld
  /// Generated native callable for OnAddedToWorld.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_added_to_world_235d452ceb<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_235d452cebf5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Object {
  /// source-name: UpdateRender
  /// Generated native callable for UpdateRender.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_render_acb7ae298d<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_acb7ae298d56>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}