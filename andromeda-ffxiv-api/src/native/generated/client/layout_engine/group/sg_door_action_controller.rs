// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGDoorActionController: by-value-target-layout-evidence-missing
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct SGDoorActionController;
pub struct SGDoorActionControllerView<'a> {
  bytes: &'a [u8]
}
impl<'a> SGDoorActionControllerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AnimationType at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGDoorActionController.Inheritance.InteropGenerator.g.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn animation_type(&self) -> Option<u32> {
    let bytes = self.bytes.get(24..24 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Collision at source offset 136; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn collision(&self) -> Option<*mut crate::native::client::layout_engine::layer::CollisionBoxLayoutInstance> {
    let bytes = self.bytes.get(136..136 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DoorType at source offset 44; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn door_type(&self) -> Option<i32> {
    let bytes = self.bytes.get(44..44 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MaxRotation at source offset 64; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn max_rotation(&self) -> Option<f32> {
    let bytes = self.bytes.get(64..64 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MaxTranslation at source offset 68; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn max_translation(&self) -> Option<f32> {
    let bytes = self.bytes.get(68..68 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Owner at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGDoorActionController.Inheritance.InteropGenerator.g.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn owner(&self) -> Option<*mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Range at source offset 104; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn range(&self) -> Option<*mut crate::native::client::layout_engine::layer::DoorRangeLayoutInstance> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SGActionController at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGDoorActionController.Inheritance.InteropGenerator.g.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn sg_action_controller(&self) -> Option<crate::native::client::layout_engine::group::SGActionController> {
    let bytes = self.bytes.get(0..0 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Sound1 at source offset 112; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn sound1(&self) -> Option<*mut crate::native::client::layout_engine::layer::SoundLayoutInstance> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Sound2 at source offset 120; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn sound2(&self) -> Option<*mut crate::native::client::layout_engine::layer::SoundLayoutInstance> {
    let bytes = self.bytes.get(120..120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Sound3 at source offset 128; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn sound3(&self) -> Option<*mut crate::native::client::layout_engine::layer::SoundLayoutInstance> {
    let bytes = self.bytes.get(128..128 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SpeedFactor at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGDoorActionController.Inheritance.InteropGenerator.g.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn speed_factor(&self) -> Option<f32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field State at source offset 40; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGDoorActionController.Inheritance.InteropGenerator.g.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn virtual_table(&self) -> Option<*mut crate::native::client::layout_engine::group::sg_door_action_controller_members::SGDoorActionControllerVirtualTable>{
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _baseTransforms at source offset 176; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn _base_transforms(&self) -> Option<[crate::native::client::layout_engine::Transform; 4]> {
    let bytes = self.bytes.get(176..176 + 192)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _doorObjects at source offset 72; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn _door_objects(
    &self
  ) -> Option<
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_layoutengine_layer_bgpartslayoutinstance; 4]
  > {
    let bytes = self.bytes.get(72..72 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _rotationsArray at source offset 432; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn _rotations_array(&self) -> Option<[crate::native::interop::framework::Quaternion; 4]> {
    let bytes = self.bytes.get(432..432 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _translationsArray at source offset 368; provenance: FFXIVClientStructs/FFXIV/Client/LayoutEngine/Group/SGDoorActionController.cs
impl<'a> SGDoorActionControllerView<'a> {
  pub fn _translations_array(&self) -> Option<[crate::native::common::math::Vector3; 4]> {
    let bytes = self.bytes.get(368..368 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
