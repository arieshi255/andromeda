use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTextureResource>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkTextureResource>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResource, tex_path_hash) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResource, icon_id) == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextureResource,
      tex_file_resource_handle
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResource, kernel_texture_object) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResource, count) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResource, version) == 26);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResource, share_count) == 27);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTextureResourceManager>() == 88);
  assert!(align_of::<crate::native::component::gui::AtkTextureResourceManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextureResourceManager,
      loaded_textures
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextureResourceManager,
      default_texture_scale
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResourceManager, exd_module) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextureResourceManager,
      icon_language_sheet_id
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTextureResourceManager, icon_language) == 44);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextureResourceManager,
      _localized_icon_range
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkTextureResourceManager,
      localized_icon_range_count
    ) == 80
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimeline>() == 48);
  assert!(align_of::<crate::native::component::gui::AtkTimeline>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, resource) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, label_resource) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, active_animation) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, owner_node) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, frame_time) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, parent_frame_time) == 36);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, label_frame_idx_duration) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, label_end_frame_idx) == 42);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, active_label_id) == 44);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, mask) == 46);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimeline, flags) == 47);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineAnimation>() == 136);
  assert!(align_of::<crate::native::component::gui::AtkTimelineAnimation>() == 2);
  assert!(crate::native::component::gui::AtkTimelineAnimation::START_FRAME_IDX_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineAnimation::END_FRAME_IDX_OFFSET == 2);
  assert!(crate::native::component::gui::AtkTimelineAnimation::_KEY_GROUPS_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineKeyFrame>() == 20);
  assert!(align_of::<crate::native::component::gui::AtkTimelineKeyFrame>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyFrame, speed_coefficient1) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyFrame, speed_coefficient2) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyFrame, frame_idx) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyFrame, interpolation) == 10);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyFrame, value) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineKeyGroup>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkTimelineKeyGroup>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyGroup, key_frame_count) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyGroup, type_) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineKeyGroup, key_frames) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineKeyValue>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkTimelineKeyValue>() == 4);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::BYTE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::FLOAT_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::FLOAT2_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::LABEL_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::NODE_TINT_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::RGB_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::SHORT_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimelineKeyValue::U_SHORT_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineLabel>() == 4);
  assert!(align_of::<crate::native::component::gui::AtkTimelineLabel>() == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineLabel, label_id) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineLabel, jump_behavior) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineLabel, jump_label_id) == 3);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineLabelSet>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkTimelineLabelSet>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineLabelSet, start_frame_idx) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineLabelSet, end_frame_idx) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineLabelSet, label_key_group) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineManager>() == 88);
  assert!(align_of::<crate::native::component::gui::AtkTimelineManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, resources) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, resource_count) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, timeline_count) == 10);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, unk_c) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, timelines) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, timeline_count2) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, unk1c) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, animation_count) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, label_set_count) == 36);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, key_frame_count) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, label_set_count2) == 48);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, key_frame_counter2) == 52);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, animations) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, label_sets) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, key_frames) == 72);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineManager, unk50) == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineNodeTint>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkTimelineNodeTint>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineNodeTint, multiply_rgb) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineNodeTint, add_rgb_bitfield) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimelineResource>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkTimelineResource>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineResource, id) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineResource, animation_count) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineResource, label_set_count) == 6);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineResource, animations) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimelineResource, label_sets) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimer>() == 48);
  assert!(align_of::<crate::native::component::gui::AtkTimer>() == 8);
  assert!(crate::native::component::gui::AtkTimer::ATK_EVENT_TARGET_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTimer::EVENT_MANAGER_OFFSET == 8);
  assert!(crate::native::component::gui::AtkTimer::END_TIME_OFFSET == 16);
  assert!(crate::native::component::gui::AtkTimer::ELAPSED_TIME_OFFSET == 20);
  assert!(crate::native::component::gui::AtkTimer::INTERVAL_DURATION_OFFSET == 24);
  assert!(crate::native::component::gui::AtkTimer::CURRENT_TIME_OFFSET == 32);
  assert!(crate::native::component::gui::AtkTimer::IS_ACTIVE_OFFSET == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTimerHolder>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkTimerHolder>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimerHolder, microseconds_timer) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkTimerHolder, atk_timers) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkTooltipManager>() == 504);
  assert!(align_of::<crate::native::component::gui::AtkTooltipManager>() == 8);
  assert!(crate::native::component::gui::AtkTooltipManager::ATK_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTooltipManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkTooltipManager::TOOLTIP_MAP_OFFSET == 8);
  assert!(crate::native::component::gui::AtkTooltipManager::ATK_STAGE_OFFSET == 24);
  assert!(crate::native::component::gui::AtkTooltipManager::TARGET_NODE_OFFSET == 32);
  assert!(crate::native::component::gui::AtkTooltipManager::_MANAGED_INTERFACES_OFFSET == 40);
  assert!(crate::native::component::gui::AtkTooltipManager::_TIMERS_OFFSET == 104);
  assert!(crate::native::component::gui::AtkTooltipManager::PARENT_ADDON_ID_OFFSET == 488);
  assert!(crate::native::component::gui::AtkTooltipManager::TOOLTIP_TYPE_OFFSET == 500);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUIColorHolder>() == 160);
  assert!(align_of::<crate::native::component::gui::AtkUIColorHolder>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUIColorHolder, exd_module) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUIColorHolder, ui_color_sheet_name) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUIColorHolder, setup_state) == 112);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUIColorHolder, active_color_theme_type) == 116);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUIColorHolder, ui_colors) == 120);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUIColorHolder, ui_color_groups) == 144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUICommand>() == 8);
  assert!(align_of::<crate::native::component::gui::AtkUICommand>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommand, type_) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommand, format) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUICommandClipMask>() == 96);
  assert!(align_of::<crate::native::component::gui::AtkUICommandClipMask>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandClipMask, atk_ui_command) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandClipMask, flags) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandClipMask, mask_texture) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandClipMask, transform) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUICommandDraw>() == 64);
  assert!(align_of::<crate::native::component::gui::AtkUICommandDraw>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, atk_ui_command) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, blend_state) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, texture) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, unk18) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, unk1c) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, vertex_count) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, vertex_data) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandDraw, unk30) == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUICommandEntry>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkUICommandEntry>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandEntry, sort_key) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandEntry, unk04) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUICommandEntry, command) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldAsset>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldAsset>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldAsset, id) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldAsset, atk_texture) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataBase>() == 9);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataBase>() == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, index) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, up) == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, down) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, left) == 3);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, right) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, cursor) == 5);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, offset_x) == 6);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, offset_y) == 7);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataBase, navigation_mode) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataButton>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataButton>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataButton,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataButton, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataButton, text_id) == 20);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataCheckBox>() == 28);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataCheckBox>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataCheckBox,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataCheckBox, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataCheckBox, text_id) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataDragDrop>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataDragDrop>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataDragDrop,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataDragDrop, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataDropDownList>() == 20);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataDropDownList>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataDropDownList,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataDropDownList, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataGaugeBar>() == 60);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataGaugeBar>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataGaugeBar,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, margin_v) == 36);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, margin_h) == 38);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, vertical) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, indicator) == 44);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, min) == 48);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, max) == 52);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGaugeBar, value) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataGuildLeveCard>() == 28);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataGuildLeveCard>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataGuildLeveCard,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataGuildLeveCard, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataHoldButton>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataHoldButton>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataHoldButton,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataHoldButton, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataHoldButton, text_id) == 28);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataIcon>() == 44);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataIcon>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataIcon,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataIcon, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataIconText>() == 20);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataIconText>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataIconText,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataIconText, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataInputBase>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataInputBase>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataInputBase,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataInputBase, focus_color) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataJournalCanvas>() == 148);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataJournalCanvas>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataJournalCanvas,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataJournalCanvas, _nodes) == 12);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataJournalCanvas,
      item_margin
    ) == 140
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataJournalCanvas,
      basic_margin
    ) == 142
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataJournalCanvas,
      another_margin
    ) == 144
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataJournalCanvas, padding) == 146);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataList>() == 40);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataList>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataList,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataList, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataList, wrap) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataList, orientation) == 33);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataList, row_num) == 34);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataList, col_num) == 36);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataListItemRenderer>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataListItemRenderer>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataListItemRenderer,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataListItemRenderer,
      _nodes
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataListItemRenderer,
      can_toggle
    ) == 28
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataMap>() == 52);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataMap>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataMap,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataMap, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataMultipurpose>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataMultipurpose>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataMultipurpose,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataMultipurpose, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataNumericInput>() == 60);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataNumericInput>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataNumericInput,
      atk_uld_component_data_input_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataNumericInput, _nodes) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataNumericInput, value) == 36);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataNumericInput, min) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataNumericInput, max) == 44);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataNumericInput, add) == 48);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataNumericInput,
      end_letter_id
    ) == 52
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataNumericInput, comma) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataPortrait>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataPortrait>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataPortrait,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataPortrait, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataPreview>() == 20);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataPreview>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataPreview,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataPreview, _nodes) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataRadioButton>() == 36);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataRadioButton>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataRadioButton,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataRadioButton, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataRadioButton, text_id) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataRadioButton, group_id) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataScrollBar>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataScrollBar>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataScrollBar,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataScrollBar, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataScrollBar, margin) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataScrollBar, vertical) == 30);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataSlider>() == 52);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataSlider>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataSlider,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, min) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, max) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, step) == 36);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, offfset_l) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, offset_r) == 44);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataSlider, vertical) == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataTab>() == 36);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataTab>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataTab,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTab, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTab, text_id) == 28);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTab, group_id) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataTextInput>() == 124);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataTextInput>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataTextInput,
      atk_uld_component_data_input_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, _nodes) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataTextInput,
      candidate_color
    ) == 80
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, ime_color) == 84);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, max_width) == 88);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, max_line) == 92);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, max_byte) == 96);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, max_char) == 100);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, char_set) == 104);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, flags1) == 106);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextInput, flags2) == 107);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataTextInput,
      _char_set_extras
    ) == 108
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataTextNineGrid>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataTextNineGrid>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataTextNineGrid,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextNineGrid, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTextNineGrid, text_id) == 20);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataTreeList>() == 40);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataTreeList>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataTreeList,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTreeList, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTreeList, wrap) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTreeList, orientation) == 33);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTreeList, row_num) == 34);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataTreeList, col_num) == 36);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataWindow>() == 56);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataWindow>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataWindow,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataWindow, _nodes) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataWindow, title_text_id) == 44);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataWindow,
      subtitle_text_id
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataWindow,
      show_close_button
    ) == 52
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataWindow,
      show_config_button
    ) == 53
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataWindow,
      show_help_button
    ) == 54
  );
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentDataWindow, show_header) == 55);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataXBMContentStageEventMap>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataXBMContentStageEventMap>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMContentStageEventMap,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMContentStageEventMap,
      _template_node_ids
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentDataXBMItem>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentDataXBMItem>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMItem,
      atk_uld_component_data_base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMItem,
      icon_component_node_id
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMItem,
      name_text_node_id
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMItem,
      type_text_node_id
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::AtkUldComponentDataXBMItem,
      description_text_node_id
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldComponentInfo>() == 24);
  assert!(align_of::<crate::native::component::gui::AtkUldComponentInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentInfo, atk_uld_object_info) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldComponentInfo, component_type) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldManager>() == 144);
  assert!(align_of::<crate::native::component::gui::AtkUldManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, assets) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, parts_list) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, objects) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, component_data) == 24);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, asset_count) == 32);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, parts_list_count) == 34);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, object_count) == 36);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, duplicate_object_count) == 38);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, uld_resource_handle) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, duplicate_node_info_list) == 48);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, timeline_manager) == 56);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, draw_order_index) == 64);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, node_list_count) == 66);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, resource_renderer_manager) == 72);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, node_list) == 80);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, duplicate_objects_list) == 88);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, clip_bounds) == 112);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, root_node) == 120);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, root_node_width) == 128);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, root_node_height) == 130);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, node_list_size) == 132);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, resource_flags) == 134);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, base_type) == 136);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldManager, loaded_state) == 137);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldObjectInfo>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkUldObjectInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldObjectInfo, id) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldObjectInfo, node_count) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldObjectInfo, node_list) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldPart>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkUldPart>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPart, uld_asset) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPart, u) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPart, v) == 10);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPart, width) == 12);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPart, height) == 14);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldPartsList>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkUldPartsList>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPartsList, id) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPartsList, part_count) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldPartsList, parts) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUldWidgetInfo>() == 32);
  assert!(align_of::<crate::native::component::gui::AtkUldWidgetInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldWidgetInfo, atk_uld_object_info) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkUldWidgetInfo, widget_alignment) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUnitBase>() == 568);
  assert!(align_of::<crate::native::component::gui::AtkUnitBase>() == 8);
  assert!(crate::native::component::gui::AtkUnitBase::ATK_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::component::gui::AtkUnitBase::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkUnitBase::_NAME_OFFSET == 8);
  assert!(crate::native::component::gui::AtkUnitBase::ULD_MANAGER_OFFSET == 40);
  assert!(crate::native::component::gui::AtkUnitBase::WIDGET_ALIGNMENT_OFFSET == 184);
  assert!(crate::native::component::gui::AtkUnitBase::ROOT_NODE_OFFSET == 200);
  assert!(crate::native::component::gui::AtkUnitBase::WINDOW_COLLISION_NODE_OFFSET == 208);
  assert!(crate::native::component::gui::AtkUnitBase::WINDOW_HEADER_COLLISION_NODE_OFFSET == 216);
  assert!(crate::native::component::gui::AtkUnitBase::_ADDITIONAL_MOVEABLE_NODES_OFFSET == 224);
  assert!(crate::native::component::gui::AtkUnitBase::CURSOR_TARGET_OFFSET == 240);
  assert!(crate::native::component::gui::AtkUnitBase::FOCUS_NODE_OFFSET == 248);
  assert!(crate::native::component::gui::AtkUnitBase::COMPONENT_FOCUS_NODE_OFFSET == 256);
  assert!(crate::native::component::gui::AtkUnitBase::_ADDITIONAL_FOCUSABLE_NODES_OFFSET == 264);
  assert!(crate::native::component::gui::AtkUnitBase::CURRENT_DROP_DOWN_OWNER_NODE_OFFSET == 280);
  assert!(crate::native::component::gui::AtkUnitBase::WINDOW_NODE_OFFSET == 288);
  assert!(crate::native::component::gui::AtkUnitBase::ROOT_NODE_TWEEN_OFFSET == 296);
  assert!(crate::native::component::gui::AtkUnitBase::ATK_VALUES_OFFSET == 376);
  assert!(crate::native::component::gui::AtkUnitBase::CACHED_ATK_VALUE_STRINGS_OFFSET == 384);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS198_OFFSET == 408);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1A0_OFFSET == 416);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1A1_OFFSET == 417);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1A2_OFFSET == 418);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1A3_OFFSET == 419);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1A4_OFFSET == 420);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1A5_OFFSET == 421);
  assert!(crate::native::component::gui::AtkUnitBase::PARAM_OFFSET == 424);
  assert!(crate::native::component::gui::AtkUnitBase::SHOW_TRANSITION_DURATION_OFFSET == 428);
  assert!(crate::native::component::gui::AtkUnitBase::HIDE_TRANSITION_DURATION_OFFSET == 432);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1B4_OFFSET == 436);
  assert!(crate::native::component::gui::AtkUnitBase::ADDON_PARAM_UNKNOWN1_OFFSET == 440);
  assert!(crate::native::component::gui::AtkUnitBase::NUM_BLOCKING_ADDONS_OFFSET == 441);
  assert!(crate::native::component::gui::AtkUnitBase::UI_FLAGS_HIDE_COUNT_OFFSET == 442);
  assert!(crate::native::component::gui::AtkUnitBase::UNK1BB_OFFSET == 443);
  assert!(crate::native::component::gui::AtkUnitBase::SHOW_TRANSITION_SCALE_OFFSET == 444);
  assert!(crate::native::component::gui::AtkUnitBase::HIDE_TRANSITION_SCALE_OFFSET == 448);
  assert!(crate::native::component::gui::AtkUnitBase::SCALE_OFFSET == 452);
  assert!(crate::native::component::gui::AtkUnitBase::FLAGS1C8_OFFSET == 456);
  assert!(crate::native::component::gui::AtkUnitBase::SCD_RESOURCE_INDEX_OFFSET == 460);
  assert!(crate::native::component::gui::AtkUnitBase::HUD_SCALE_TABLE_INDEX_OFFSET == 461);
  assert!(crate::native::component::gui::AtkUnitBase::VISIBILITY_FLAGS_OFFSET == 462);
  assert!(crate::native::component::gui::AtkUnitBase::DRAW_ORDER_INDEX_OFFSET == 464);
  assert!(crate::native::component::gui::AtkUnitBase::HUD_ANCHORING_INFO_INDEX_OFFSET == 466);
  assert!(crate::native::component::gui::AtkUnitBase::X_OFFSET == 468);
  assert!(crate::native::component::gui::AtkUnitBase::Y_OFFSET == 470);
  assert!(crate::native::component::gui::AtkUnitBase::SHOW_TRANSITION_OFFSET_X_OFFSET == 472);
  assert!(crate::native::component::gui::AtkUnitBase::SHOW_TRANSITION_OFFSET_Y_OFFSET == 474);
  assert!(crate::native::component::gui::AtkUnitBase::HIDE_TRANSITION_OFFSET_X_OFFSET == 476);
  assert!(crate::native::component::gui::AtkUnitBase::HIDE_TRANSITION_OFFSET_Y_OFFSET == 478);
  assert!(crate::native::component::gui::AtkUnitBase::SHOW_SOUND_EFFECT_ID_OFFSET == 480);
  assert!(crate::native::component::gui::AtkUnitBase::ATK_VALUES_COUNT_OFFSET == 482);
  assert!(crate::native::component::gui::AtkUnitBase::ID_OFFSET == 484);
  assert!(crate::native::component::gui::AtkUnitBase::PARENT_ID_OFFSET == 486);
  assert!(crate::native::component::gui::AtkUnitBase::HOST_ID_OFFSET == 488);
  assert!(crate::native::component::gui::AtkUnitBase::BLOCKED_PARENT_ID_OFFSET == 490);
  assert!(crate::native::component::gui::AtkUnitBase::CURSOR_NAVIGATION_OWN_INDEX_OFFSET == 492);
  assert!(crate::native::component::gui::AtkUnitBase::ALPHA_OFFSET == 493);
  assert!(crate::native::component::gui::AtkUnitBase::SHOW_HIDE_FLAGS_OFFSET == 494);
  assert!(crate::native::component::gui::AtkUnitBase::UNK1EF_OFFSET == 495);
  assert!(crate::native::component::gui::AtkUnitBase::COLLISION_NODE_LIST_OFFSET == 496);
  assert!(crate::native::component::gui::AtkUnitBase::COLLISION_NODE_LIST_COUNT_OFFSET == 504);
  assert!(crate::native::component::gui::AtkUnitBase::_OPERATION_GUIDES_OFFSET == 508);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUnitList>() == 2064);
  assert!(align_of::<crate::native::component::gui::AtkUnitList>() == 2);
  assert!(crate::native::component::gui::AtkUnitList::_ENTRIES_OFFSET == 8);
  assert!(crate::native::component::gui::AtkUnitList::COUNT_OFFSET == 2056);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkUnitManager>() == 40096);
  assert!(align_of::<crate::native::component::gui::AtkUnitManager>() == 8);
  assert!(crate::native::component::gui::AtkUnitManager::ATK_EVENT_LISTENER_OFFSET == 0);
  assert!(crate::native::component::gui::AtkUnitManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_ONE_LIST_OFFSET == 48);
  assert!(crate::native::component::gui::AtkUnitManager::_DEPTH_LAYERS_OFFSET == 48);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_TWO_LIST_OFFSET == 2112);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_THREE_LIST_OFFSET == 4176);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_FOUR_LIST_OFFSET == 6240);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_FIVE_LIST_OFFSET == 8304);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_SIX_LIST_OFFSET == 10368);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_SEVEN_LIST_OFFSET == 12432);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_EIGHT_LIST_OFFSET == 14496);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_NINE_LIST_OFFSET == 16560);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_TEN_LIST_OFFSET == 18624);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_ELEVEN_LIST_OFFSET == 20688);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_TWELVE_LIST_OFFSET == 22752);
  assert!(crate::native::component::gui::AtkUnitManager::DEPTH_LAYER_THIRTEEN_LIST_OFFSET == 24816);
  assert!(crate::native::component::gui::AtkUnitManager::ALL_LOADED_UNITS_LIST_OFFSET == 26880);
  assert!(crate::native::component::gui::AtkUnitManager::FOCUSED_UNITS_LIST_OFFSET == 28944);
  assert!(crate::native::component::gui::AtkUnitManager::UNIT_LIST16_OFFSET == 31008);
  assert!(crate::native::component::gui::AtkUnitManager::UNIT_LIST17_OFFSET == 33072);
  assert!(crate::native::component::gui::AtkUnitManager::UNIT_LIST18_OFFSET == 35136);
  assert!(crate::native::component::gui::AtkUnitManager::FOCUSED_ADDON_OFFSET == 37200);
  assert!(crate::native::component::gui::AtkUnitManager::FOCUSED_ADDON2_OFFSET == 37208);
  assert!(crate::native::component::gui::AtkUnitManager::ADDON_CURSOR_OFFSET == 37216);
  assert!(crate::native::component::gui::AtkUnitManager::ADDON_OPERATION_GUIDE_OFFSET == 37224);
  assert!(crate::native::component::gui::AtkUnitManager::ADDON_FILTER_OFFSET == 37232);
  assert!(crate::native::component::gui::AtkUnitManager::ADDON_FILTER_SYSTEM_OFFSET == 37240);
  assert!(crate::native::component::gui::AtkUnitManager::ADDON_DRAG_DROP_OFFSET == 37248);
  assert!(crate::native::component::gui::AtkUnitManager::MANAGED_SCREEN_FRAME_OFFSET == 37256);
  assert!(crate::native::component::gui::AtkUnitManager::CHAT_LOG_FOCUS_NODE_OFFSET == 37264);
  assert!(crate::native::component::gui::AtkUnitManager::CURSOR_FOCUS_NODE_OFFSET == 37272);
  assert!(crate::native::component::gui::AtkUnitManager::_HUD_INIT_ADDON_IDS_OFFSET == 37280);
  assert!(crate::native::component::gui::AtkUnitManager::UNK92A0_OFFSET == 37536);
  assert!(crate::native::component::gui::AtkUnitManager::LAST_SCREEN_SIZE_OFFSET == 37728);
  assert!(crate::native::component::gui::AtkUnitManager::LAST_SCREEN_SIZE_SCALE_OFFSET == 37736);
  assert!(crate::native::component::gui::AtkUnitManager::HUD_SCALE_DEFAULT_OFFSET == 37740);
  assert!(crate::native::component::gui::AtkUnitManager::UI_BASE_SCALE_OFFSET == 37744);
  assert!(crate::native::component::gui::AtkUnitManager::SCREEN_TEXT_BASE_SCALE_OFFSET == 37748);
  assert!(crate::native::component::gui::AtkUnitManager::_NEXT_DRAW_ORDER_INDEXES_OFFSET == 37752);
  assert!(crate::native::component::gui::AtkUnitManager::NUM_HUD_INIT_ADDON_IDS_OFFSET == 37778);
  assert!(crate::native::component::gui::AtkUnitManager::_HUD_ANCHORING_TABLE_OFFSET == 37784);
  assert!(crate::native::component::gui::AtkUnitManager::FLAGS_OFFSET == 40088);
  assert!(crate::native::component::gui::AtkUnitManager::FLAGS2_OFFSET == 40089);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkValue>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkValue>() == 8);
  assert!(crate::native::component::gui::AtkValue::TYPE__OFFSET == 0);
  assert!(crate::native::component::gui::AtkValue::ATK_VALUES_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::BOOL_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::BYTE_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::FLOAT_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::INT_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::INT64_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::POINTER_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::STRING_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::U_INT_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::U_INT64_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::VECTOR_OFFSET == 8);
  assert!(crate::native::component::gui::AtkValue::WIDE_STRING_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::AtkWidgetAlignment>() == 16);
  assert!(align_of::<crate::native::component::gui::AtkWidgetAlignment>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkWidgetAlignment, alignment_type) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkWidgetAlignment, x) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::AtkWidgetAlignment, y) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::ExtendArrayData>() == 48);
  assert!(align_of::<crate::native::component::gui::ExtendArrayData>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::ExtendArrayData, atk_array_data) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::ExtendArrayData, data_array) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::LinkData>() == 56);
  assert!(align_of::<crate::native::component::gui::LinkData>() == 8);
  assert!(crate::native::component::gui::LinkData::MIN_X_OFFSET == 0);
  assert!(crate::native::component::gui::LinkData::MIN_Y_OFFSET == 4);
  assert!(crate::native::component::gui::LinkData::MAX_X_OFFSET == 8);
  assert!(crate::native::component::gui::LinkData::MAX_Y_OFFSET == 12);
  assert!(crate::native::component::gui::LinkData::PAYLOAD_OFFSET == 16);
  assert!(crate::native::component::gui::LinkData::PAYLOAD_END_OFFSET == 24);
  assert!(crate::native::component::gui::LinkData::LINK_TYPE_OFFSET == 27);
  assert!(crate::native::component::gui::LinkData::LINK_ID_OFFSET == 28);
  assert!(crate::native::component::gui::LinkData::LINK_INDEX_OFFSET == 30);
  assert!(crate::native::component::gui::LinkData::LINK_GROUP_ID_OFFSET == 32);
  assert!(crate::native::component::gui::LinkData::INT_VALUE1_OFFSET == 36);
  assert!(crate::native::component::gui::LinkData::U_INT_VALUE1_OFFSET == 36);
  assert!(crate::native::component::gui::LinkData::INT_VALUE2_OFFSET == 40);
  assert!(crate::native::component::gui::LinkData::U_INT_VALUE2_OFFSET == 40);
  assert!(crate::native::component::gui::LinkData::INT_VALUE3_OFFSET == 44);
  assert!(crate::native::component::gui::LinkData::U_INT_VALUE3_OFFSET == 44);
  assert!(crate::native::component::gui::LinkData::LINK_COLOR_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::ListComponentCallBackInterface>() == 8);
  assert!(align_of::<crate::native::component::gui::ListComponentCallBackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::ListComponentCallBackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::MapMarkerNodeContainer>() == 136);
  assert!(align_of::<crate::native::component::gui::MapMarkerNodeContainer>() == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::MapMarkerNodeContainer, unk80) == 128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::NumberArrayData>() == 48);
  assert!(align_of::<crate::native::component::gui::NumberArrayData>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::NumberArrayData, atk_array_data) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::NumberArrayData, int_array) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::OperationGuide>() == 12);
  assert!(align_of::<crate::native::component::gui::OperationGuide>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::OperationGuide, index) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::OperationGuide, position_flags) == 1);
  assert!(core::mem::offset_of!(crate::native::component::gui::OperationGuide, offset_x) == 2);
  assert!(core::mem::offset_of!(crate::native::component::gui::OperationGuide, offset_y) == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::OperationGuide, addon_transient_id) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::SimpleTweenAnimation>() == 32);
  assert!(align_of::<crate::native::component::gui::SimpleTweenAnimation>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenAnimation, next) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenAnimation, previous) == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenAnimation, type_) == 16);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenAnimation, start_value) == 20);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenAnimation, delta) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::SimpleTweenValue>() == 8);
  assert!(align_of::<crate::native::component::gui::SimpleTweenValue>() == 4);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenValue, type_) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::SimpleTweenValue, value) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::StringArrayData>() == 56);
  assert!(align_of::<crate::native::component::gui::StringArrayData>() == 8);
  assert!(core::mem::offset_of!(crate::native::component::gui::StringArrayData, atk_array_data) == 0);
  assert!(core::mem::offset_of!(crate::native::component::gui::StringArrayData, string_array) == 40);
  assert!(core::mem::offset_of!(crate::native::component::gui::StringArrayData, managed_string_array) == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_addon_control_members::ChildAddonInfo>() == 72);
  assert!(align_of::<crate::native::component::gui::atk_addon_control_members::ChildAddonInfo>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      unk0
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      atk_unit_base
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      collision_node
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      tab_index
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      position_x
    ) == 60
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      position_y
    ) == 62
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      flags1
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_addon_control_members::ChildAddonInfo,
      flags2
    ) == 65
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::gui::atk_clipping_mask_node_members::AtkClippingMaskNodeVirtualTable>() == 24
  );
  assert!(
    align_of::<crate::native::component::gui::atk_clipping_mask_node_members::AtkClippingMaskNodeVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_clipping_mask_node_members::AtkClippingMaskNodeVirtualTable,
      destroy
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_clipping_mask_node_members::AtkClippingMaskNodeVirtualTable,
      update_from_timeline
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_collision_node_members::AtkCollisionNodeVirtualTable>() == 24);
  assert!(align_of::<crate::native::component::gui::atk_collision_node_members::AtkCollisionNodeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_collision_node_members::AtkCollisionNodeVirtualTable,
      destroy
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_collision_node_members::AtkCollisionNodeVirtualTable,
      update_from_timeline
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable>() == 152);
  assert!(align_of::<crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable>() == 152
  );
  assert!(
    align_of::<crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable>() ==
      152
  );
  assert!(
    align_of::<crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_check_box_members::AtkComponentCheckBoxVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable>() ==
      152
  );
  assert!(
    align_of::<crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drag_drop_members::AtkComponentDragDropVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable>(
    ) == 152
  );
  assert!(
    align_of::<crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_drop_down_list_members::AtkComponentDropDownListVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable>() ==
      152
  );
  assert!(
    align_of::<crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::AtkComponentGaugeBarVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill>() == 24);
  assert!(align_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill,
      main_fill_node
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill,
      increase_fill_node
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeFill,
      decrease_fill_node
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue>() == 16);
  assert!(align_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue,
      value_int
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue,
      value_float_increasing
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue,
      value_float
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue,
      value_float_decreasing
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition>() == 16);
  assert!(align_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition,
      start_value
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition,
      end_value
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition,
      progress
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransition,
      transition_length
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData>() == 32);
  assert!(align_of::<crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData,
      increase
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData,
      decrease
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable
    >() ==
      152
  );
  assert!(
    align_of::<
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      receive_global_event
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      receive_event
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      initialize
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      deinitialize
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      draw
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      setup
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      set_enabled_state
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      play_sound_effect
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      get_atk_res_node
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      get_focus_node
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      initialize_from_component_data
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::component::gui::atk_component_guild_leve_card_members::AtkComponentGuildLeveCardVirtualTable,
      get_collision_node_at_coords
    ) == 144
  );
};
