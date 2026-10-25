// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Scene {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: FirstCollider"]
  pub const FIRST_COLLIDER_OFFSET: usize = 16;
  #[doc = "source-name: FirstCollider"]
  pub unsafe fn first_collider(&self) -> *mut crate::native::common::component::bg_collision::Collider {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIRST_COLLIDER_OFFSET).cast())
  }
  #[doc = "source-name: FirstCollider"]
  pub unsafe fn set_first_collider(&mut self, value: *mut crate::native::common::component::bg_collision::Collider) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FIRST_COLLIDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: Manager"]
  pub const MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: Manager"]
  pub unsafe fn manager(&self) -> *mut crate::native::common::component::bg_collision::SceneManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: Manager"]
  pub unsafe fn set_manager(&mut self, value: *mut crate::native::common::component::bg_collision::SceneManager) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MANAGER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: NumColliders"]
  pub const NUM_COLLIDERS_OFFSET: usize = 24;
  #[doc = "source-name: NumColliders"]
  pub unsafe fn num_colliders(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_COLLIDERS_OFFSET).cast())
  }
  #[doc = "source-name: NumColliders"]
  pub unsafe fn set_num_colliders(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_COLLIDERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: NumLoading"]
  pub const NUM_LOADING_OFFSET: usize = 48;
  #[doc = "source-name: NumLoading"]
  pub unsafe fn num_loading(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_LOADING_OFFSET).cast())
  }
  #[doc = "source-name: NumLoading"]
  pub unsafe fn set_num_loading(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_LOADING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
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
impl Scene {
  #[doc = "source-name: PoolColliderBox"]
  pub const POOL_COLLIDER_BOX_OFFSET: usize = 96;
  #[doc = "source-name: PoolColliderBox"]
  pub unsafe fn pool_collider_box(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_COLLIDER_BOX_OFFSET).cast())
  }
  #[doc = "source-name: PoolColliderBox"]
  pub unsafe fn set_pool_collider_box(&mut self, value: crate::native::common::component::bg_collision::MemoryPool) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POOL_COLLIDER_BOX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolColliderCylinder"]
  pub const POOL_COLLIDER_CYLINDER_OFFSET: usize = 112;
  #[doc = "source-name: PoolColliderCylinder"]
  pub unsafe fn pool_collider_cylinder(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_COLLIDER_CYLINDER_OFFSET).cast())
  }
  #[doc = "source-name: PoolColliderCylinder"]
  pub unsafe fn set_pool_collider_cylinder(
    &mut self,
    value: crate::native::common::component::bg_collision::MemoryPool
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::POOL_COLLIDER_CYLINDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolColliderMesh"]
  pub const POOL_COLLIDER_MESH_OFFSET: usize = 80;
  #[doc = "source-name: PoolColliderMesh"]
  pub unsafe fn pool_collider_mesh(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_COLLIDER_MESH_OFFSET).cast())
  }
  #[doc = "source-name: PoolColliderMesh"]
  pub unsafe fn set_pool_collider_mesh(&mut self, value: crate::native::common::component::bg_collision::MemoryPool) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POOL_COLLIDER_MESH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolColliderPlane"]
  pub const POOL_COLLIDER_PLANE_OFFSET: usize = 144;
  #[doc = "source-name: PoolColliderPlane"]
  pub unsafe fn pool_collider_plane(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_COLLIDER_PLANE_OFFSET).cast())
  }
  #[doc = "source-name: PoolColliderPlane"]
  pub unsafe fn set_pool_collider_plane(&mut self, value: crate::native::common::component::bg_collision::MemoryPool) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POOL_COLLIDER_PLANE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolColliderPlaneTwoSided"]
  pub const POOL_COLLIDER_PLANE_TWO_SIDED_OFFSET: usize = 160;
  #[doc = "source-name: PoolColliderPlaneTwoSided"]
  pub unsafe fn pool_collider_plane_two_sided(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::POOL_COLLIDER_PLANE_TWO_SIDED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PoolColliderPlaneTwoSided"]
  pub unsafe fn set_pool_collider_plane_two_sided(
    &mut self,
    value: crate::native::common::component::bg_collision::MemoryPool
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::POOL_COLLIDER_PLANE_TWO_SIDED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolColliderSphere"]
  pub const POOL_COLLIDER_SPHERE_OFFSET: usize = 128;
  #[doc = "source-name: PoolColliderSphere"]
  pub unsafe fn pool_collider_sphere(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_COLLIDER_SPHERE_OFFSET).cast())
  }
  #[doc = "source-name: PoolColliderSphere"]
  pub unsafe fn set_pool_collider_sphere(&mut self, value: crate::native::common::component::bg_collision::MemoryPool) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::POOL_COLLIDER_SPHERE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolColliderStreamed"]
  pub const POOL_COLLIDER_STREAMED_OFFSET: usize = 64;
  #[doc = "source-name: PoolColliderStreamed"]
  pub unsafe fn pool_collider_streamed(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_COLLIDER_STREAMED_OFFSET).cast())
  }
  #[doc = "source-name: PoolColliderStreamed"]
  pub unsafe fn set_pool_collider_streamed(
    &mut self,
    value: crate::native::common::component::bg_collision::MemoryPool
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::POOL_COLLIDER_STREAMED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: PoolMeshPCB"]
  pub const POOL_MESH_PCB_OFFSET: usize = 176;
  #[doc = "source-name: PoolMeshPCB"]
  pub unsafe fn pool_mesh_pcb(&self) -> crate::native::common::component::bg_collision::MemoryPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_MESH_PCB_OFFSET).cast())
  }
  #[doc = "source-name: PoolMeshPCB"]
  pub unsafe fn set_pool_mesh_pcb(&mut self, value: crate::native::common::component::bg_collision::MemoryPool) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POOL_MESH_PCB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: Quadtree"]
  pub const QUADTREE_OFFSET: usize = 56;
  #[doc = "source-name: Quadtree"]
  pub unsafe fn quadtree(&self) -> *mut crate::native::common::component::bg_collision::Quadtree {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUADTREE_OFFSET).cast())
  }
  #[doc = "source-name: Quadtree"]
  pub unsafe fn set_quadtree(&mut self, value: *mut crate::native::common::component::bg_collision::Quadtree) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUADTREE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: StreamingSphere"]
  pub const STREAMING_SPHERE_OFFSET: usize = 32;
  #[doc = "source-name: StreamingSphere"]
  pub unsafe fn streaming_sphere(&self) -> crate::native::interop::framework::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STREAMING_SPHERE_OFFSET).cast())
  }
  #[doc = "source-name: StreamingSphere"]
  pub unsafe fn set_streaming_sphere(&mut self, value: crate::native::interop::framework::Vector4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STREAMING_SPHERE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::bg_collision::scene_members::SceneVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::scene_members::SceneVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Scene {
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
pub struct SceneManager {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table:
    *mut crate::native::common::component::bg_collision::scene_manager_members::SceneManagerVirtualTable,
  #[doc = "source-name: ResourceManager"]
  pub resource_manager: *mut core::ffi::c_void,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: FirstScene"]
  pub first_scene: *mut crate::native::common::component::bg_collision::SceneWrapper,
  #[doc = "source-name: NumScenes"]
  pub num_scenes: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: StreamingSphere"]
  pub streaming_sphere: crate::native::interop::framework::Vector4
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SceneWrapper {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Manager"]
  pub const MANAGER_OFFSET: usize = 32;
  #[doc = "source-name: Manager"]
  pub unsafe fn manager(&self) -> *mut crate::native::common::component::bg_collision::SceneManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: Manager"]
  pub unsafe fn set_manager(&mut self, value: *mut crate::native::common::component::bg_collision::SceneManager) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MANAGER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Node"]
  pub const NODE_OFFSET: usize = 0;
  #[doc = "source-name: Node"]
  pub unsafe fn node(&self) -> crate::native::common::component::bg_collision::Node {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_OFFSET).cast())
  }
  #[doc = "source-name: Node"]
  pub unsafe fn set_node(&mut self, value: crate::native::common::component::bg_collision::Node) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Scene"]
  pub const SCENE_OFFSET: usize = 40;
  #[doc = "source-name: Scene"]
  pub unsafe fn scene(&self) -> *mut crate::native::common::component::bg_collision::Scene {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_OFFSET).cast())
  }
  #[doc = "source-name: Scene"]
  pub unsafe fn set_scene(&mut self, value: *mut crate::native::common::component::bg_collision::Scene) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCENE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::bg_collision::scene_wrapper_members::SceneWrapperVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::scene_wrapper_members::SceneWrapperVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Node.Next"]
  pub const BASE_NODE_NEXT_OFFSET: usize = 24;
  #[doc = "source-name: Node.Next"]
  pub unsafe fn base_node_next_ptr(&self) -> *const *mut crate::native::common::component::bg_collision::Node {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Node.NodeLink"]
  pub const BASE_NODE_NODE_LINK_OFFSET: usize = 8;
  #[doc = "source-name: Node.NodeLink"]
  pub unsafe fn base_node_node_link_ptr(&self) -> *const crate::native::common::component::bg_collision::NodeLink {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_NODE_LINK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Node.Object"]
  pub const BASE_NODE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: Node.Object"]
  pub unsafe fn base_node_object_ptr(&self) -> *const crate::native::common::component::bg_collision::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Node.Prev"]
  pub const BASE_NODE_PREV_OFFSET: usize = 16;
  #[doc = "source-name: Node.Prev"]
  pub unsafe fn base_node_prev_ptr(&self) -> *const *mut crate::native::common::component::bg_collision::Node {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_PREV_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneWrapper {
  #[doc = "source-name: Node.VirtualTable"]
  pub const BASE_NODE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Node.VirtualTable"]
  pub unsafe fn base_node_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::bg_collision::node_members::NodeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneManager {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_909fbf0ab3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::common::component::bg_collision::SceneManager, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_909fbf0ab35f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::common::component::bg_collision::SceneManager = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderBox
  /// Generated native callable for AddColliderBox.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_box_277bd88c16<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderBox, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_277bd88c1699>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderBox = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderCylinder
  /// Generated native callable for AddColliderCylinder.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_cylinder_09b28b62ac<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderCylinder, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_09b28b62acd2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderCylinder = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderMesh
  /// Generated native callable for AddColliderMesh.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_mesh_cea4d491a8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    path: *mut u8,
    a3: u8,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderMesh, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cea4d491a890>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut u8, u8, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderMesh = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          path,
          a3,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderMeshCylinder
  /// Generated native callable for AddColliderMeshCylinder.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_mesh_cylinder_0bb8fdc307<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderMesh, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0bb8fdc30777>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderMesh = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderPlane
  /// Generated native callable for AddColliderPlane.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_plane_94c1a0bf20<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderPlane, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_94c1a0bf203e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderPlane = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderPlaneTwoSided
  /// Generated native callable for AddColliderPlaneTwoSided.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_plane_two_sided_076bd70669<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderPlane, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_076bd7066994>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderPlane = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderSphere
  /// Generated native callable for AddColliderSphere.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_sphere_b52efc2856<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    translation: *mut crate::native::interop::framework::Vector3,
    rotation: *mut crate::native::interop::framework::Vector3,
    scale: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderSphere, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b52efc285635>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3, *mut crate::native::interop::framework::Vector3) -> *mut crate::native::common::component::bg_collision::ColliderSphere = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          layer_mask,
          translation,
          rotation,
          scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: AddColliderStreamed
  /// Generated native callable for AddColliderStreamed.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_collider_streamed_cd89716978<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer_mask: u64,
    path_base: *mut u8,
    a3: u8
  ) -> Result<*mut crate::native::common::component::bg_collision::ColliderStreamed, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cd897169789e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, *mut u8, u8) -> *mut crate::native::common::component::bg_collision::ColliderStreamed = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, layer_mask, path_base, a3)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: Clear
  /// Generated native callable for Clear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_2752bd9898<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2752bd989857>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: ExecuteForEachIntersecting
  /// Generated native callable for ExecuteForEachIntersecting.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_for_each_intersecting_82da705de9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    visitor: *mut core::ffi::c_void,
    layer_mask: u64,
    material_filter: *mut crate::native::common::component::bg_collision::RaycastMaterialFilter,
    ray_origin: *mut crate::native::interop::framework::Vector3,
    ray_direction: *mut crate::native::interop::framework::Vector3,
    max_distance: f32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_82da705de974>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut core::ffi::c_void,
        u64,
        *mut crate::native::common::component::bg_collision::RaycastMaterialFilter,
        *mut crate::native::interop::framework::Vector3,
        *mut crate::native::interop::framework::Vector3,
        f32
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          visitor,
          layer_mask,
          material_filter,
          ray_origin,
          ray_direction,
          max_distance
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: FindContainingColliders
  /// Generated native callable for FindContainingColliders.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn find_containing_colliders_84dd94b08e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
    pos: *mut crate::native::interop::framework::Vector3
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_84dd94b08e4c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
        *mut crate::native::interop::framework::Vector3
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result, pos) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: FindContainingCollidersCheckLayer
  /// Generated native callable for FindContainingCollidersCheckLayer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn find_containing_colliders_check_layer_f7b7225f44<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
    layer_mask: u64,
    pos: *mut crate::native::interop::framework::Vector3
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f7b7225f4441>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
        u64,
        *mut crate::native::interop::framework::Vector3
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result, layer_mask, pos) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: HasLoadingColliders
  /// Generated native callable for HasLoadingColliders.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_loading_colliders_a9dce6c5ab<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a9dce6c5aba3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: Raycast
  /// Generated native callable for Raycast.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn raycast_cc5f7d43b0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hit_info: *mut crate::native::common::component::bg_collision::RaycastHit,
    layer_mask: u64,
    args: *mut crate::native::common::component::bg_collision::RaycastParams
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cc5f7d43b01d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::RaycastHit,
        u64,
        *mut crate::native::common::component::bg_collision::RaycastParams
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, hit_info, layer_mask, args)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: RemoveCollider
  /// Generated native callable for RemoveCollider.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_collider_acc51c13db<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    collider: *mut crate::native::common::component::bg_collision::Collider
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_acc51c13db85>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::bg_collision::Collider
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, collider) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: SetStreamingSphere
  /// Generated native callable for SetStreamingSphere.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_streaming_sphere_1c0e58eddd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: f32,
    y: f32,
    z: f32,
    radius: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1c0e58edddbd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, x, y, z, radius) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::SceneWrapper {
  /// source-name: UpdateColliders
  /// Generated native callable for UpdateColliders.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_colliders_6cc923504f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6cc923504f38>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}