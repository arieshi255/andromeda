// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.UI3DModule: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct UI3DModule;
pub struct UI3DModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> UI3DModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CharacterObjectInfoCount at source offset 86856; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn character_object_info_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(86856..86856 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapObjectInfoCount at source offset 87408; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn map_object_info_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(87408..87408 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MemberInfoCount at source offset 89728; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn member_info_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(89728..89728 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NamePlateObjectInfoCount at source offset 85616; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn name_plate_object_info_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(85616..85616 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SortedObjectInfoCount at source offset 85208; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn sorted_object_info_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(85208..85208 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TargetObjectInfo at source offset 87416; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn target_object_info(&self) -> Option<*mut crate::native::client::ui::ui3d_module_members::ObjectInfo> {
    let bytes = self.bytes.get(87416..87416 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModule at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn ui_module(&self) -> Option<*mut crate::native::client::ui::UIModule> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkCount at source offset 91664; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn unk_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(91664..91664 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _characterObjectInfoPointers at source offset 86456; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _character_object_info_pointers(
    &self
  ) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo; 50]> {
    let bytes = self.bytes.get(86456..86456 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _mapObjectInfoPointers at source offset 86864; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _map_object_info_pointers(
    &self
  ) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo; 68]> {
    let bytes = self.bytes.get(86864..86864 + 544)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _memberInfoPointers at source offset 89344; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _member_info_pointers(
    &self
  ) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_memberinfo; 48]> {
    let bytes = self.bytes.get(89344..89344 + 384)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _memberInfos at source offset 87424; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _member_infos(&self) -> Option<[crate::native::client::ui::ui3d_module_members::MemberInfo; 48]> {
    let bytes = self.bytes.get(87424..87424 + 1920)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _namePlateObjectIds at source offset 85656; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _name_plate_object_ids(&self) -> Option<[crate::native::client::game::object::GameObjectId; 50]> {
    let bytes = self.bytes.get(85656..85656 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _namePlateObjectIds_2 at source offset 86056; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _name_plate_object_ids_2(&self) -> Option<[crate::native::client::game::object::GameObjectId; 50]> {
    let bytes = self.bytes.get(86056..86056 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _namePlateObjectInfoPointers at source offset 85216; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _name_plate_object_info_pointers(
    &self
  ) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo; 50]> {
    let bytes = self.bytes.get(85216..85216 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _objectInfos at source offset 32; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _object_infos(&self) -> Option<[crate::native::client::ui::ui3d_module_members::ObjectInfo; 819]> {
    let bytes = self.bytes.get(32..32 + 78624)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _sortedObjectInfoPointers at source offset 78656; provenance: FFXIVClientStructs/FFXIV/Client/UI/UI3DModule.cs
impl<'a> UI3DModuleView<'a> {
  pub fn _sorted_object_info_pointers(
    &self
  ) -> Option<[crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo; 819]> {
    let bytes = self.bytes.get(78656..78656 + 6552)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UIObjectKind(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: BattleNpcEnemy"]
  pub const BATTLE_NPC_ENEMY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: BattleNpcFriendly"]
  pub const BATTLE_NPC_FRIENDLY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: BattleNpcSubkind6"]
  pub const BATTLE_NPC_SUBKIND6: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: EventNpcCompanion"]
  pub const EVENT_NPC_COMPANION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: EventObject"]
  pub const EVENT_OBJECT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: GatheringPoint"]
  pub const GATHERING_POINT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: Other"]
  pub const OTHER: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: PlayerCharacter"]
  pub const PLAYER_CHARACTER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: Retainer"]
  pub const RETAINER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  #[doc = "source-name: Treasure"]
  pub const TREASURE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIObjectKind {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
