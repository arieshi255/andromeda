// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct AtkStage;
pub struct AtkStageView<'a> {
  bytes: &'a [u8]
}
impl<'a> AtkStageView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AtkArrayDataHolder at source offset 56; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_array_data_holder(&self) -> Option<*mut crate::native::component::gui::AtkArrayDataHolder> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkCollisionManager at source offset 48; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_collision_manager(&self) -> Option<*mut crate::native::component::gui::AtkCollisionManager> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkCrestManager at source offset 80; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_crest_manager(&self) -> Option<*mut crate::native::component::gui::AtkCrestManager> {
    let bytes = self.bytes.get(80..80 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkCursor at source offset 992; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_cursor(&self) -> Option<crate::native::component::gui::AtkCursor> {
    let bytes = self.bytes.get(992..992 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkEventTarget at source offset 0; provenance: FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.Inheritance.InteropGenerator.g.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_event_target(&self) -> Option<crate::native::component::gui::AtkEventTarget> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkExternalInterface at source offset 112; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_external_interface(&self) -> Option<*mut crate::native::component::gui::AtkExternalInterface> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkFontManager at source offset 16; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_font_manager(&self) -> Option<*mut crate::native::component::gui::AtkFontManager> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkGroupManager at source offset 320; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_group_manager(&self) -> Option<crate::native::component::gui::AtkGroupManager> {
    let bytes = self.bytes.get(320..320 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkInputManager at source offset 40; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_input_manager(&self) -> Option<*mut crate::native::component::gui::AtkInputManager> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkSimpleTweenHolder at source offset 72; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_simple_tween_holder(&self) -> Option<*mut crate::native::component::gui::AtkSimpleTweenHolder> {
    let bytes = self.bytes.get(72..72 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkTextureResourceManager at source offset 24; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_texture_resource_manager(&self) -> Option<*mut crate::native::component::gui::AtkTextureResourceManager> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkTimerHolder at source offset 64; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_timer_holder(&self) -> Option<*mut crate::native::component::gui::AtkTimerHolder> {
    let bytes = self.bytes.get(64..64 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkUIColorHolder at source offset 88; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn atk_ui_color_holder(&self) -> Option<*mut crate::native::component::gui::AtkUIColorHolder> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ButtonClickRepeatTimer at source offset 482920; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn button_click_repeat_timer(&self) -> Option<crate::native::component::gui::AtkTimer> {
    let bytes = self.bytes.get(482920..482920 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ButtonClickTimer at source offset 482872; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn button_click_timer(&self) -> Option<crate::native::component::gui::AtkTimer> {
    let bytes = self.bytes.get(482872..482872 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CanDispatchEvents at source offset 2308; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn can_dispatch_events(&self) -> Option<u8> {
    let bytes = self.bytes.get(2308..2308 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Dialogue at source offset 864; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn dialogue(&self) -> Option<crate::native::component::gui::atk_stage_members::DialogueStruct> {
    let bytes = self.bytes.get(864..864 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DragDropManager at source offset 120; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn drag_drop_manager(&self) -> Option<crate::native::component::gui::AtkDragDropManager> {
    let bytes = self.bytes.get(120..120 + 200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Filter at source offset 928; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn filter(&self) -> Option<crate::native::component::gui::atk_stage_members::FilterStruct> {
    let bytes = self.bytes.get(928..928 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FormatOutput at source offset 482384; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn format_output(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(482384..482384 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FormatTextParameters at source offset 482344; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn format_text_parameters(
    &self
  ) -> Option<crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter> {
    let bytes = self.bytes.get(482344..482344 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsScreenSizeScaled at source offset 2324; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn is_screen_size_scaled(&self) -> Option<u8> {
    let bytes = self.bytes.get(2324..2324 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextEvent at source offset 482336; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn next_event(&self) -> Option<*mut crate::native::component::gui::AtkEvent> {
    let bytes = self.bytes.get(482336..482336 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextEventDispatcherIndex at source offset 2304; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn next_event_dispatcher_index(&self) -> Option<u32> {
    let bytes = self.bytes.get(2304..2304 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OperationGuide at source offset 944; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn operation_guide(&self) -> Option<crate::native::component::gui::atk_stage_members::OperationGuideStruct> {
    let bytes = self.bytes.get(944..944 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureAtkUnitManager at source offset 32; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn rapture_atk_unit_manager(&self) -> Option<*mut crate::native::client::ui::RaptureAtkUnitManager> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureTextModule at source offset 96; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn rapture_text_module(&self) -> Option<*mut crate::native::client::ui::misc::RaptureTextModule> {
    let bytes = self.bytes.get(96..96 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScreenSize at source offset 2312; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn screen_size(&self) -> Option<crate::native::common::math::Size> {
    let bytes = self.bytes.get(2312..2312 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ScreenSizeScale at source offset 2320; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn screen_size_scale(&self) -> Option<f32> {
    let bytes = self.bytes.get(2320..2320 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SoftKeyboardDevice at source offset 104; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn soft_keyboard_device(&self) -> Option<*mut crate::native::client::system::input::SoftKeyboardDeviceInterface> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TimerArray at source offset 482968; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn timer_array(&self) -> Option<*mut crate::native::component::gui::AtkTimer> {
    let bytes = self.bytes.get(482968..482968 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TimerCount at source offset 482976; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn timer_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(482976..482976 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TooltipManager at source offset 360; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn tooltip_manager(&self) -> Option<crate::native::component::gui::AtkTooltipManager> {
    let bytes = self.bytes.get(360..360 + 504)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ViewportEventManager at source offset 2328; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn viewport_event_manager(&self) -> Option<crate::native::component::gui::AtkEventManager> {
    let bytes = self.bytes.get(2328..2328 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _atkEventDispatcher at source offset 1024; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn _atk_event_dispatcher(&self) -> Option<[crate::native::component::gui::AtkEventDispatcher; 32]> {
    let bytes = self.bytes.get(1024..1024 + 1280)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _atkEventPool at source offset 2336; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn _atk_event_pool(&self) -> Option<[crate::native::component::gui::AtkEvent; 10000]> {
    let bytes = self.bytes.get(2336..2336 + 480000)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _formatCStringBuffer at source offset 482488; provenance: FFXIVClientStructs/FFXIV/Component/GUI/AtkStage.cs
impl<'a> AtkStageView<'a> {
  pub fn _format_c_string_buffer(&self) -> Option<[u8; 384]> {
    let bytes = self.bytes.get(482488..482488 + 384)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
