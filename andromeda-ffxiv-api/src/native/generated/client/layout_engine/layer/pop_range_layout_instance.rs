// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance: by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct PopRangeLayoutInstance;
pub struct PopRangeLayoutInstanceView<'a> {
  bytes: &'a [u8]
}
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Flags1 at source offset 41; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn flags1(&self) -> Option<u8> {
    let bytes = self.bytes.get(41..41 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags2 at source offset 42; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn flags2(&self) -> Option<u8> {
    let bytes = self.bytes.get(42..42 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags3 at source offset 43; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn flags3(&self) -> Option<u8> {
    let bytes = self.bytes.get(43..43 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Id at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn id(&self) -> Option<crate::native::client::layout_engine::i_layout_instance_members::Identifier> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IndexInPool at source offset 36; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn index_in_pool(&self) -> Option<i32> {
    let bytes = self.bytes.get(36..36 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IndexInPrefab at source offset 40; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn index_in_prefab(&self) -> Option<u8> {
    let bytes = self.bytes.get(40..40 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InnerRadiusRatio at source offset 120; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Layer/PopRangeLayoutInstance.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn inner_radius_ratio(&self) -> Option<f32> {
    let bytes = self.bytes.get(120..120 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Layer at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn layer(&self) -> Option<*mut crate::native::client::layout_engine::layer::LayerManager> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Layout at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn layout(&self) -> Option<*mut crate::native::client::layout_engine::LayoutManager> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PopType at source offset 112; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Layer/PopRangeLayoutInstance.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn pop_type(&self) -> Option<u32> {
    let bytes = self.bytes.get(112..112 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PositionCount at source offset 116; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Layer/PopRangeLayoutInstance.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn position_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(116..116 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Positions at source offset 128; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Layer/PopRangeLayoutInstance.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field RangeLayoutInstance at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn range_layout_instance(&self) -> Option<crate::native::client::layout_engine::layer::RangeLayoutInstance> {
    let bytes = self.bytes.get(0..0 + 112)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SubId at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn sub_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Transform at source offset 48; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn transform(&self) -> Option<crate::native::client::layout_engine::Transform> {
    let bytes = self.bytes.get(48..48 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Type at source offset 96; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.PopRangeLayoutInstance.Inheritance.InteropGenerator.g.cs
impl<'a> PopRangeLayoutInstanceView<'a> {
  pub fn virtual_table(&self) -> Option<*mut crate::native::client::layout_engine::layer::pop_range_layout_instance_members::PopRangeLayoutInstanceVirtualTable>{
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
