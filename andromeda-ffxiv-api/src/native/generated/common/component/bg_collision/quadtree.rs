// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Quadtree {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: LeafSizeX"]
  pub const LEAF_SIZE_X_OFFSET: usize = 16;
  #[doc = "source-name: LeafSizeX"]
  pub unsafe fn leaf_size_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEAF_SIZE_X_OFFSET).cast())
  }
  #[doc = "source-name: LeafSizeX"]
  pub unsafe fn set_leaf_size_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEAF_SIZE_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: LeafSizeZ"]
  pub const LEAF_SIZE_Z_OFFSET: usize = 28;
  #[doc = "source-name: LeafSizeZ"]
  pub unsafe fn leaf_size_z(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEAF_SIZE_Z_OFFSET).cast())
  }
  #[doc = "source-name: LeafSizeZ"]
  pub unsafe fn set_leaf_size_z(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEAF_SIZE_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: MaxX"]
  pub const MAX_X_OFFSET: usize = 12;
  #[doc = "source-name: MaxX"]
  pub unsafe fn max_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_X_OFFSET).cast())
  }
  #[doc = "source-name: MaxX"]
  pub unsafe fn set_max_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: MaxZ"]
  pub const MAX_Z_OFFSET: usize = 24;
  #[doc = "source-name: MaxZ"]
  pub unsafe fn max_z(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_Z_OFFSET).cast())
  }
  #[doc = "source-name: MaxZ"]
  pub unsafe fn set_max_z(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: MinX"]
  pub const MIN_X_OFFSET: usize = 8;
  #[doc = "source-name: MinX"]
  pub unsafe fn min_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_X_OFFSET).cast())
  }
  #[doc = "source-name: MinX"]
  pub unsafe fn set_min_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: MinZ"]
  pub const MIN_Z_OFFSET: usize = 20;
  #[doc = "source-name: MinZ"]
  pub unsafe fn min_z(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_Z_OFFSET).cast())
  }
  #[doc = "source-name: MinZ"]
  pub unsafe fn set_min_z(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_Z_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: Nodes"]
  pub const NODES_OFFSET: usize = 40;
  #[doc = "source-name: Nodes"]
  pub unsafe fn nodes(&self) -> *mut crate::native::common::component::bg_collision::QuadtreeNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODES_OFFSET).cast())
  }
  #[doc = "source-name: Nodes"]
  pub unsafe fn set_nodes(&mut self, value: *mut crate::native::common::component::bg_collision::QuadtreeNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: NumLevels"]
  pub const NUM_LEVELS_OFFSET: usize = 32;
  #[doc = "source-name: NumLevels"]
  pub unsafe fn num_levels(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_LEVELS_OFFSET).cast())
  }
  #[doc = "source-name: NumLevels"]
  pub unsafe fn set_num_levels(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_LEVELS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: NumNodes"]
  pub const NUM_NODES_OFFSET: usize = 48;
  #[doc = "source-name: NumNodes"]
  pub unsafe fn num_nodes(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_NODES_OFFSET).cast())
  }
  #[doc = "source-name: NumNodes"]
  pub unsafe fn set_num_nodes(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_NODES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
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
impl Quadtree {
  #[doc = "source-name: Owner"]
  pub const OWNER_OFFSET: usize = 56;
  #[doc = "source-name: Owner"]
  pub unsafe fn owner(&self) -> *mut crate::native::common::component::bg_collision::SceneManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_OFFSET).cast())
  }
  #[doc = "source-name: Owner"]
  pub unsafe fn set_owner(&mut self, value: *mut crate::native::common::component::bg_collision::SceneManager) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::bg_collision::quadtree_members::QuadtreeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::bg_collision::quadtree_members::QuadtreeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Quadtree {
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
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.QuadtreeNode: by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct QuadtreeNode;
pub struct QuadtreeNodeView<'a> {
  bytes: &'a [u8]
}
impl<'a> QuadtreeNodeView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.QuadtreeNode.Inheritance.InteropGenerator.g.cs
impl<'a> QuadtreeNodeView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Node at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.QuadtreeNode.Inheritance.InteropGenerator.g.cs
impl<'a> QuadtreeNodeView<'a> {
  pub fn node(&self) -> Option<crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(0..0 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.QuadtreeNode.Inheritance.InteropGenerator.g.cs
impl<'a> QuadtreeNodeView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.QuadtreeNode.Inheritance.InteropGenerator.g.cs
impl<'a> QuadtreeNodeView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::quadtree_node_members::QuadtreeNodeVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
