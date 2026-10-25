// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider: by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Collider;
pub struct ColliderView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Node at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn node(&self) -> Option<crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(0..0 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuadtreeNode at source offset 32; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn quadtree_node(&self) -> Option<crate::native::common::component::bg_collision::QuadtreeNode> {
    let bytes = self.bytes.get(32..32 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn quadtree_node_node_node_link_next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn quadtree_node_node_node_link_prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider.InteropGenerator.g.cs
impl<'a> ColliderView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_members::ColliderVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox: by-value-dependency:by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ColliderBox;
pub struct ColliderBoxView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderBoxView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Collider at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn collider(&self) -> Option<crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(0..0 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn collider_quadtree_node_node_node_link_next(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn collider_quadtree_node_node_node_link_prev(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvWorld at source offset 276; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn inv_world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(276..276 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Rotation at source offset 192; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn rotation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(192..192 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RotationPrev at source offset 204; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn rotation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(204..204 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scale at source offset 216; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn scale(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(216..216 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Translation at source offset 168; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn translation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(168..168 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TranslationPrev at source offset 180; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn translation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(180..180 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_box_members::ColliderBoxVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderBoxView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field World at source offset 228; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderBoxView<'a> {
  pub fn world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(228..228 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder: by-value-dependency:by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ColliderCylinder;
pub struct ColliderCylinderView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderCylinderView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Collider at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn collider(&self) -> Option<crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(0..0 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn collider_quadtree_node_node_node_link_next(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn collider_quadtree_node_node_node_link_prev(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvWorld at source offset 280; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn inv_world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(280..280 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Radius at source offset 228; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn radius(&self) -> Option<f32> {
    let bytes = self.bytes.get(228..228 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Rotation at source offset 192; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn rotation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(192..192 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RotationPrev at source offset 204; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn rotation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(204..204 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scale at source offset 216; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn scale(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(216..216 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Translation at source offset 168; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn translation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(168..168 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TranslationPrev at source offset 180; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn translation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(180..180 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<
    *mut crate::native::common::component::bg_collision::collider_cylinder_members::ColliderCylinderVirtualTable
  > {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field World at source offset 232; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderCylinderView<'a> {
  pub fn world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(232..232 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh: by-value-dependency:by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ColliderMesh;
pub struct ColliderMeshView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderMeshView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field BoundingSphere at source offset 376; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn bounding_sphere(&self) -> Option<crate::native::interop::framework::Vector4> {
    let bytes = self.bytes.get(376..376 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn collider(&self) -> Option<crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(0..0 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn collider_quadtree_node_node_node_link_next(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn collider_quadtree_node_node_node_link_prev(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvScaleX at source offset 200; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn inv_scale_x(&self) -> Option<f32> {
    let bytes = self.bytes.get(200..200 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvWorld at source offset 328; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn inv_world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(328..328 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Loaded at source offset 197; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn loaded(&self) -> Option<u8> {
    let bytes = self.bytes.get(197..197 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MemoryData at source offset 184; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn memory_data(&self) -> Option<*mut u8> {
    let bytes = self.bytes.get(184..184 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Mesh at source offset 208; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn mesh(&self) -> Option<*mut crate::native::common::component::bg_collision::Mesh> {
    let bytes = self.bytes.get(208..208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MeshIsSimple at source offset 196; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn mesh_is_simple(&self) -> Option<u8> {
    let bytes = self.bytes.get(196..196 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Resource at source offset 176; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn resource(&self) -> Option<*mut crate::native::common::component::bg_collision::Resource> {
    let bytes = self.bytes.get(176..176 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Rotation at source offset 232; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn rotation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(232..232 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RotationPrev at source offset 268; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn rotation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(268..268 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scale at source offset 244; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn scale(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(244..244 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TotalChildren at source offset 216; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn total_children(&self) -> Option<i32> {
    let bytes = self.bytes.get(216..216 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TotalPrimitives at source offset 192; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn total_primitives(&self) -> Option<i32> {
    let bytes = self.bytes.get(192..192 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Translation at source offset 220; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn translation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(220..220 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TranslationPrev at source offset 256; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn translation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(256..256 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_mesh_members::ColliderMeshVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderMeshView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field World at source offset 280; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(280..280 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WorldBoundingBox at source offset 392; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderMeshView<'a> {
  pub fn world_bounding_box(&self) -> Option<crate::native::common::component::bg_collision::math::AABB> {
    let bytes = self.bytes.get(392..392 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane: by-value-dependency:by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ColliderPlane;
pub struct ColliderPlaneView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderPlaneView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Collider at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn collider(&self) -> Option<crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(0..0 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn collider_quadtree_node_node_node_link_next(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn collider_quadtree_node_node_node_link_prev(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvWorld at source offset 276; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn inv_world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(276..276 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Rotation at source offset 192; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn rotation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(192..192 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RotationPrev at source offset 204; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn rotation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(204..204 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scale at source offset 216; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn scale(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(216..216 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Translation at source offset 168; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn translation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(168..168 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TranslationPrev at source offset 180; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn translation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(180..180 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TwoSided at source offset 324; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn two_sided(&self) -> Option<u8> {
    let bytes = self.bytes.get(324..324 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_plane_members::ColliderPlaneVirtualTable>
  {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field World at source offset 228; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderPlaneView<'a> {
  pub fn world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(228..228 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere: by-value-dependency:by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ColliderSphere;
pub struct ColliderSphereView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderSphereView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Collider at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn collider(&self) -> Option<crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(0..0 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn collider_quadtree_node_node_node_link_next(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn collider_quadtree_node_node_node_link_prev(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvWorld at source offset 288; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn inv_world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(288..288 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Rotation at source offset 192; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn rotation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(192..192 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RotationPrev at source offset 204; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn rotation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(204..204 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scale at source offset 216; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn scale(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(216..216 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScalePrev at source offset 228; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn scale_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(228..228 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Translation at source offset 168; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn translation(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(168..168 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TranslationPrev at source offset 180; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn translation_prev(&self) -> Option<crate::native::interop::framework::Vector3> {
    let bytes = self.bytes.get(180..180 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_sphere_members::ColliderSphereVirtualTable>
  {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderSphereView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field World at source offset 240; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderSphereView<'a> {
  pub fn world(&self) -> Option<crate::native::common::component::bg_collision::math::Matrix4x3> {
    let bytes = self.bytes.get(240..240 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed: by-value-dependency:by-value-dependency:by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ColliderStreamed;
pub struct ColliderStreamedView<'a> {
  bytes: &'a [u8]
}
impl<'a> ColliderStreamedView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Collider at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn collider(&self) -> Option<crate::native::common::component::bg_collision::Collider> {
    let bytes = self.bytes.get(0..0 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Next at source offset 56; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn collider_quadtree_node_node_node_link_next(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collider_QuadtreeNode_Node_NodeLink_Prev at source offset 48; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn collider_quadtree_node_node_node_link_prev(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dirty at source offset 160; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn dirty(&self) -> Option<u8> {
    let bytes = self.bytes.get(160..160 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Elements at source offset 480; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn elements(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_streamed_members::Element> {
    let bytes = self.bytes.get(480..480 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Entries at source offset 472; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn entries(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_streamed_members::FileEntry> {
    let bytes = self.bytes.get(472..472 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Header at source offset 464; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn header(
    &self
  ) -> Option<*mut crate::native::common::component::bg_collision::collider_streamed_members::FileHeader> {
    let bytes = self.bytes.get(464..464 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTranslationDeltaY at source offset 128; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn last_translation_delta_y(&self) -> Option<f32> {
    let bytes = self.bytes.get(128..128 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayerMask at source offset 104; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn layer_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LayoutObjectId at source offset 88; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn layout_object_id(&self) -> Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Loaded at source offset 444; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn loaded(&self) -> Option<u8> {
    let bytes = self.bytes.get(444..444 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Next at source offset 24; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn next(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumMeshesLoading at source offset 440; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn num_meshes_loading(&self) -> Option<i32> {
    let bytes = self.bytes.get(440..440 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumRefs at source offset 68; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn num_refs(&self) -> Option<u32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialMask at source offset 120; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn object_material_mask(&self) -> Option<u64> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ObjectMaterialValue at source offset 112; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn object_material_value(&self) -> Option<u64> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Prev at source offset 16; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn prev(&self) -> Option<*mut crate::native::common::component::bg_collision::Node> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Resource at source offset 432; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn resource(&self) -> Option<*mut crate::native::common::component::bg_collision::Resource> {
    let bytes = self.bytes.get(432..432 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 72; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn scene(&self) -> Option<*mut crate::native::common::component::bg_collision::Scene> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StreamedMaxX at source offset 456; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn streamed_max_x(&self) -> Option<f32> {
    let bytes = self.bytes.get(456..456 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StreamedMaxZ at source offset 460; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn streamed_max_z(&self) -> Option<f32> {
    let bytes = self.bytes.get(460..460 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StreamedMinX at source offset 448; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn streamed_min_x(&self) -> Option<f32> {
    let bytes = self.bytes.get(448..448 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StreamedMinZ at source offset 452; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn streamed_min_z(&self) -> Option<f32> {
    let bytes = self.bytes.get(452..452 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<
    *mut crate::native::common::component::bg_collision::collider_streamed_members::ColliderStreamedVirtualTable
  > {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 132; provenance: FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed.Inheritance.InteropGenerator.g.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn visibility_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(132..132 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _pathBase at source offset 176; provenance: FFXIVClientStructs/FFXIV/Common/Component/BGCollision/Collider.cs
impl<'a> ColliderStreamedView<'a> {
  pub fn _path_base(&self) -> Option<[u8; 256]> {
    let bytes = self.bytes.get(176..176 + 256)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ColliderType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: Box"]
  pub const BOX: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: Cylinder"]
  pub const CYLINDER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: Mesh"]
  pub const MESH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: Plane"]
  pub const PLANE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: PlaneTwoSided"]
  pub const PLANE_TWO_SIDED: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: Sphere"]
  pub const SPHERE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  #[doc = "source-name: Streamed"]
  pub const STREAMED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColliderType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
