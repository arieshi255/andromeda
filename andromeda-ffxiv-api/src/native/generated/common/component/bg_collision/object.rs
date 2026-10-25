// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Node {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Node {
  #[doc = "source-name: NodeLink"]
  pub const NODE_LINK_OFFSET: usize = 8;
  #[doc = "source-name: NodeLink"]
  pub unsafe fn node_link(&self) -> crate::native::common::component::bg_collision::NodeLink {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_LINK_OFFSET).cast())
  }
  #[doc = "source-name: NodeLink"]
  pub unsafe fn set_node_link(&mut self, value: crate::native::common::component::bg_collision::NodeLink) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_LINK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Node {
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
impl Node {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::bg_collision::node_members::NodeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::node_members::NodeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Node {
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
impl Node {
  #[doc = "source-name: NodeLink.Next"]
  pub const BASE_NODE_LINK_NEXT_OFFSET: usize = 24;
  #[doc = "source-name: NodeLink.Next"]
  pub unsafe fn base_node_link_next_ptr(&self) -> *const *mut crate::native::common::component::bg_collision::Node {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_LINK_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Node {
  #[doc = "source-name: NodeLink.Prev"]
  pub const BASE_NODE_LINK_PREV_OFFSET: usize = 16;
  #[doc = "source-name: NodeLink.Prev"]
  pub unsafe fn base_node_link_prev_ptr(&self) -> *const *mut crate::native::common::component::bg_collision::Node {
    (self as *const Self as *const u8)
      .add(Self::BASE_NODE_LINK_PREV_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.NodeEnumerator`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum NodeEnumerator {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NodeLink {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Prev"]
  pub prev: *mut crate::native::common::component::bg_collision::Node,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::common::component::bg_collision::Node
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Object {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::common::component::bg_collision::object_members::ObjectVirtualTable
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::bg_collision::Object {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_28af7e1950<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::common::component::bg_collision::Object, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_28af7e1950ca>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::common::component::bg_collision::Object = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}