// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy: by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.CastBarPositionStruct
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct AddonCastBarEnemy;
pub struct AddonCastBarEnemyView<'a> {
  bytes: &'a [u8]
}
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Alpha at source offset 493; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn alpha(&self) -> Option<u8> {
    let bytes = self.bytes.get(493..493 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkUnitBase at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn atk_unit_base(&self) -> Option<crate::native::component::gui::AtkUnitBase> {
    let bytes = self.bytes.get(0..0 + 568)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkValues at source offset 376; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn atk_values(&self) -> Option<*mut crate::native::component::gui::AtkValue> {
    let bytes = self.bytes.get(376..376 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkValuesCount at source offset 482; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn atk_values_count(&self) -> Option<u16> {
    let bytes = self.bytes.get(482..482 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BlockedParentId at source offset 490; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn blocked_parent_id(&self) -> Option<u16> {
    let bytes = self.bytes.get(490..490 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CachedAtkValueStrings at source offset 384; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn cached_atk_value_strings(
    &self
  ) -> Option<crate::native::std::StdVector__interopgenerator_runtime_cstringpointer> {
    let bytes = self.bytes.get(384..384 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CollisionNodeList at source offset 496; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn collision_node_list(&self) -> Option<*mut *mut crate::native::component::gui::AtkResNode> {
    let bytes = self.bytes.get(496..496 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CollisionNodeListCount at source offset 504; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn collision_node_list_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(504..504 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ComponentFocusNode at source offset 256; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn component_focus_node(&self) -> Option<*mut crate::native::component::gui::AtkResNode> {
    let bytes = self.bytes.get(256..256 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentDropDownOwnerNode at source offset 280; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn current_drop_down_owner_node(&self) -> Option<*mut crate::native::component::gui::AtkComponentNode> {
    let bytes = self.bytes.get(280..280 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CursorNavigationOwnIndex at source offset 492; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn cursor_navigation_own_index(&self) -> Option<u8> {
    let bytes = self.bytes.get(492..492 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CursorTarget at source offset 240; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn cursor_target(&self) -> Option<*mut crate::native::component::gui::AtkResNode> {
    let bytes = self.bytes.get(240..240 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DrawOrderIndex at source offset 464; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn draw_order_index(&self) -> Option<u16> {
    let bytes = self.bytes.get(464..464 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags198 at source offset 408; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags198(&self) -> Option<u32> {
    let bytes = self.bytes.get(408..408 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1A0 at source offset 416; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1a0(&self) -> Option<u8> {
    let bytes = self.bytes.get(416..416 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1A1 at source offset 417; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1a1(&self) -> Option<u8> {
    let bytes = self.bytes.get(417..417 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1A2 at source offset 418; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1a2(&self) -> Option<u8> {
    let bytes = self.bytes.get(418..418 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1A3 at source offset 419; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1a3(&self) -> Option<u8> {
    let bytes = self.bytes.get(419..419 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1A4 at source offset 420; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1a4(&self) -> Option<u8> {
    let bytes = self.bytes.get(420..420 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1A5 at source offset 421; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1a5(&self) -> Option<u8> {
    let bytes = self.bytes.get(421..421 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1B4 at source offset 436; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1b4(&self) -> Option<u32> {
    let bytes = self.bytes.get(436..436 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Flags1C8 at source offset 456; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn flags1c8(&self) -> Option<u32> {
    let bytes = self.bytes.get(456..456 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FocusNode at source offset 248; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn focus_node(&self) -> Option<*mut crate::native::component::gui::AtkResNode> {
    let bytes = self.bytes.get(248..248 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HUDScaleTableIndex at source offset 461; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn hud_scale_table_index(&self) -> Option<u8> {
    let bytes = self.bytes.get(461..461 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HideTransitionDuration at source offset 432; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn hide_transition_duration(&self) -> Option<u32> {
    let bytes = self.bytes.get(432..432 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HideTransitionOffsetX at source offset 476; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn hide_transition_offset_x(&self) -> Option<i16> {
    let bytes = self.bytes.get(476..476 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HideTransitionOffsetY at source offset 478; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn hide_transition_offset_y(&self) -> Option<i16> {
    let bytes = self.bytes.get(478..478 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HideTransitionScale at source offset 448; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn hide_transition_scale(&self) -> Option<f32> {
    let bytes = self.bytes.get(448..448 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HostId at source offset 488; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn host_id(&self) -> Option<u16> {
    let bytes = self.bytes.get(488..488 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HudAnchoringInfoIndex at source offset 466; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn hud_anchoring_info_index(&self) -> Option<i8> {
    let bytes = self.bytes.get(466..466 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Id at source offset 484; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn id(&self) -> Option<u16> {
    let bytes = self.bytes.get(484..484 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NumBlockingAddons at source offset 441; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn num_blocking_addons(&self) -> Option<u8> {
    let bytes = self.bytes.get(441..441 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Param at source offset 424; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn param(&self) -> Option<i32> {
    let bytes = self.bytes.get(424..424 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ParentId at source offset 486; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn parent_id(&self) -> Option<u16> {
    let bytes = self.bytes.get(486..486 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RootNode at source offset 200; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn root_node(&self) -> Option<*mut crate::native::component::gui::AtkResNode> {
    let bytes = self.bytes.get(200..200 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RootNodeTween at source offset 296; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn root_node_tween(&self) -> Option<crate::native::component::gui::AtkSimpleTween> {
    let bytes = self.bytes.get(296..296 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scale at source offset 452; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn scale(&self) -> Option<f32> {
    let bytes = self.bytes.get(452..452 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScdResourceIndex at source offset 460; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn scd_resource_index(&self) -> Option<u8> {
    let bytes = self.bytes.get(460..460 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowHideFlags at source offset 494; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn show_hide_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(494..494 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowSoundEffectId at source offset 480; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn show_sound_effect_id(&self) -> Option<i16> {
    let bytes = self.bytes.get(480..480 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowTransitionDuration at source offset 428; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn show_transition_duration(&self) -> Option<u32> {
    let bytes = self.bytes.get(428..428 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowTransitionOffsetX at source offset 472; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn show_transition_offset_x(&self) -> Option<i16> {
    let bytes = self.bytes.get(472..472 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowTransitionOffsetY at source offset 474; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn show_transition_offset_y(&self) -> Option<i16> {
    let bytes = self.bytes.get(474..474 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowTransitionScale at source offset 444; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn show_transition_scale(&self) -> Option<f32> {
    let bytes = self.bytes.get(444..444 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UiFlagsHideCount at source offset 442; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn ui_flags_hide_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(442..442 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UldManager at source offset 40; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn uld_manager(&self) -> Option<crate::native::component::gui::AtkUldManager> {
    let bytes = self.bytes.get(40..40 + 144)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::addon_cast_bar_enemy_members::AddonCastBarEnemyVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VisibilityFlags at source offset 462; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn visibility_flags(&self) -> Option<u16> {
    let bytes = self.bytes.get(462..462 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WidgetAlignment at source offset 184; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn widget_alignment(&self) -> Option<crate::native::component::gui::AtkWidgetAlignment> {
    let bytes = self.bytes.get(184..184 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WindowCollisionNode at source offset 208; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn window_collision_node(&self) -> Option<*mut crate::native::component::gui::AtkCollisionNode> {
    let bytes = self.bytes.get(208..208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WindowHeaderCollisionNode at source offset 216; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn window_header_collision_node(&self) -> Option<*mut crate::native::component::gui::AtkCollisionNode> {
    let bytes = self.bytes.get(216..216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WindowNode at source offset 288; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn window_node(&self) -> Option<*mut crate::native::component::gui::AtkComponentNode> {
    let bytes = self.bytes.get(288..288 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field X at source offset 468; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn x(&self) -> Option<i16> {
    let bytes = self.bytes.get(468..468 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Y at source offset 470; provenance: FFXIVClientStructs.FFXIV.Client.UI.AddonCastBarEnemy.Inheritance.InteropGenerator.g.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn y(&self) -> Option<i16> {
    let bytes = self.bytes.get(470..470 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _castBarInfo at source offset 768; provenance: FFXIVClientStructs/FFXIV/Client/UI/AddonCastBarEnemy.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn _cast_bar_info(
    &self
  ) -> Option<[crate::native::client::ui::addon_cast_bar_enemy_members::CastBarInfoStruct; 10]> {
    let bytes = self.bytes.get(768..768 + 240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _castBarNodes at source offset 1008; provenance: FFXIVClientStructs/FFXIV/Client/UI/AddonCastBarEnemy.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn _cast_bar_nodes(
    &self
  ) -> Option<[crate::native::client::ui::addon_cast_bar_enemy_members::CastBarNodeStruct; 10]> {
    let bytes = self.bytes.get(1008..1008 + 320)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _castBarPositions at source offset 568; provenance: FFXIVClientStructs/FFXIV/Client/UI/AddonCastBarEnemy.cs
impl<'a> AddonCastBarEnemyView<'a> {
  pub fn _cast_bar_positions(
    &self
  ) -> Option<[crate::native::client::ui::addon_cast_bar_enemy_members::CastBarPositionStructBytes; 10]> {
    let bytes = self.bytes.get(568..568 + 200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
