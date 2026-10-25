// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct IMesh {
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Mesh {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Mesh {
  #[doc = "source-name: IMesh"]
  pub const I_MESH_OFFSET: usize = 8;
  #[doc = "source-name: IMesh"]
  pub unsafe fn i_mesh(&self) -> crate::native::common::component::bg_collision::IMesh {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_MESH_OFFSET).cast())
  }
  #[doc = "source-name: IMesh"]
  pub unsafe fn set_i_mesh(&mut self, value: crate::native::common::component::bg_collision::IMesh) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::I_MESH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Mesh {
  #[doc = "source-name: Object"]
  pub const OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: Object"]
  pub unsafe fn object(&self) -> crate::native::common::component::bg_collision::Object {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: Object"]
  pub unsafe fn set_object(&mut self, value: crate::native::common::component::bg_collision::Object) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Mesh {
  #[doc = "source-name: OwnerCollider"]
  pub const OWNER_COLLIDER_OFFSET: usize = 16;
  #[doc = "source-name: OwnerCollider"]
  pub unsafe fn owner_collider(&self) -> *mut crate::native::common::component::bg_collision::ColliderMesh {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_COLLIDER_OFFSET).cast())
  }
  #[doc = "source-name: OwnerCollider"]
  pub unsafe fn set_owner_collider(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::ColliderMesh
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWNER_COLLIDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Mesh {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::bg_collision::mesh_members::MeshVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::mesh_members::MeshVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Mesh {
  #[doc = "source-name: Object.VirtualTable"]
  pub const BASE_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Object.VirtualTable"]
  pub unsafe fn base_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::bg_collision::object_members::ObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MeshPCB {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: Mesh"]
  pub const MESH_OFFSET: usize = 0;
  #[doc = "source-name: Mesh"]
  pub unsafe fn mesh(&self) -> crate::native::common::component::bg_collision::Mesh {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MESH_OFFSET).cast())
  }
  #[doc = "source-name: Mesh"]
  pub unsafe fn set_mesh(&mut self, value: crate::native::common::component::bg_collision::Mesh) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MESH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: RootNode"]
  pub const ROOT_NODE_OFFSET: usize = 24;
  #[doc = "source-name: RootNode"]
  pub unsafe fn root_node(&self) -> *mut crate::native::common::component::bg_collision::mesh_pcb_members::FileNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROOT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: RootNode"]
  pub unsafe fn set_root_node(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::mesh_pcb_members::FileNode
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROOT_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::bg_collision::mesh_pcb_members::MeshPCBVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::mesh_pcb_members::MeshPCBVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: Mesh.IMesh"]
  pub const BASE_MESH_I_MESH_OFFSET: usize = 8;
  #[doc = "source-name: Mesh.IMesh"]
  pub unsafe fn base_mesh_i_mesh_ptr(&self) -> *const crate::native::common::component::bg_collision::IMesh {
    (self as *const Self as *const u8)
      .add(Self::BASE_MESH_I_MESH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: Mesh.Object"]
  pub const BASE_MESH_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: Mesh.Object"]
  pub unsafe fn base_mesh_object_ptr(&self) -> *const crate::native::common::component::bg_collision::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_MESH_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: Mesh.OwnerCollider"]
  pub const BASE_MESH_OWNER_COLLIDER_OFFSET: usize = 16;
  #[doc = "source-name: Mesh.OwnerCollider"]
  pub unsafe fn base_mesh_owner_collider_ptr(
    &self
  ) -> *const *mut crate::native::common::component::bg_collision::ColliderMesh {
    (self as *const Self as *const u8)
      .add(Self::BASE_MESH_OWNER_COLLIDER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MeshPCB {
  #[doc = "source-name: Mesh.VirtualTable"]
  pub const BASE_MESH_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Mesh.VirtualTable"]
  pub unsafe fn base_mesh_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::bg_collision::mesh_members::MeshVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_MESH_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GatherVertices
  /// Generated native callable for GatherVertices.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn gather_vertices_2bbb8b775f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    world_transform: *mut crate::native::interop::framework::Matrix4x4,
    out_vertices_world: *mut crate::native::interop::framework::Vector3
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2bbb8b775f7c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Matrix4x4,
        *mut crate::native::interop::framework::Vector3
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          world_transform,
          out_vertices_world
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GetAABB
  /// Generated native callable for GetAABB.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_aabb_7bdd8da173<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::common::component::bg_collision::math::AABB
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7bdd8da17370>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::math::AABB
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GetBoundsMax
  /// Generated native callable for GetBoundsMax.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_bounds_max_2916dfa257<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2916dfa25747>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::interop::framework::Vector3 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GetBoundsMin
  /// Generated native callable for GetBoundsMin.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_bounds_min_054cceb379<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_054cceb379a6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::interop::framework::Vector3 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GetNumPrimitives
  /// Generated native callable for GetNumPrimitives.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_num_primitives_a12356001d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u16, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a12356001d8c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u16 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GetNumVertices
  /// Generated native callable for GetNumVertices.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_num_vertices_e95810abd1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e95810abd1ad>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: GetPrimitives
  /// Generated native callable for GetPrimitives.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_primitives_e024378de4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::common::component::bg_collision::mesh_members::Primitive,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e024378de42b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::common::component::bg_collision::mesh_members::Primitive = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Mesh {
  /// source-name: Intersect
  /// Generated native callable for Intersect.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn intersect_4cccd9e8eb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    world_transform: *mut crate::native::interop::framework::Matrix4x4,
    result: *mut crate::native::common::component::bg_collision::RaycastHit,
    params_local: *mut crate::native::common::component::bg_collision::RaycastParams
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4cccd9e8ebb8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Matrix4x4,
        *mut crate::native::common::component::bg_collision::RaycastHit,
        *mut crate::native::common::component::bg_collision::RaycastParams
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          world_transform,
          result,
          params_local
        )
      });
    }
  }
}