use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fashion_check_manager_members::PlayerInfoData>() == 8);
  assert!(align_of::<crate::native::client::game::fashion_check_manager_members::PlayerInfoData>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::PlayerInfoData,
      high_score
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::PlayerInfoData,
      remaining
    ) == 1
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fashion_check_manager_members::PreviewData>() == 32);
  assert!(align_of::<crate::native::client::game::fashion_check_manager_members::PreviewData>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::PreviewData,
      high_score
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::PreviewData,
      remaining
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::PreviewData,
      weekly_theme
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::PreviewData,
      _item_themes
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fashion_check_manager_members::ThemeData>() == 24);
  assert!(align_of::<crate::native::client::game::fashion_check_manager_members::ThemeData>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::ThemeData,
      weekly_theme
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fashion_check_manager_members::ThemeData,
      _item_themes
    ) == 2
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fate::FateContext>() == 10704);
  assert!(align_of::<crate::native::client::game::fate::FateContext>() == 8);
  assert!(crate::native::client::game::fate::FateContext::MOTIVATION_NPC_OFFSET == 16);
  assert!(crate::native::client::game::fate::FateContext::OBJECTIVE_NPC_OFFSET == 20);
  assert!(crate::native::client::game::fate::FateContext::FATE_ID_OFFSET == 24);
  assert!(crate::native::client::game::fate::FateContext::EUREKA_FATE_OFFSET == 26);
  assert!(crate::native::client::game::fate::FateContext::FATE_MODE_OFFSET == 26);
  assert!(crate::native::client::game::fate::FateContext::FLAGS_OFFSET == 28);
  assert!(crate::native::client::game::fate::FateContext::START_TIME_EPOCH_OFFSET == 32);
  assert!(crate::native::client::game::fate::FateContext::DURATION_OFFSET == 40);
  assert!(crate::native::client::game::fate::FateContext::NAME_OFFSET == 192);
  assert!(crate::native::client::game::fate::FateContext::DESCRIPTION_OFFSET == 296);
  assert!(crate::native::client::game::fate::FateContext::OBJECTIVE_OFFSET == 400);
  assert!(crate::native::client::game::fate::FateContext::STATE_OFFSET == 940);
  assert!(crate::native::client::game::fate::FateContext::STATE_FLAGS_OFFSET == 941);
  assert!(crate::native::client::game::fate::FateContext::HAND_IN_COUNT_OFFSET == 942);
  assert!(crate::native::client::game::fate::FateContext::PROGRESS_OFFSET == 951);
  assert!(crate::native::client::game::fate::FateContext::IS_BONUS_OFFSET == 961);
  assert!(crate::native::client::game::fate::FateContext::_OBJECTIVES_OFFSET == 976);
  assert!(crate::native::client::game::fate::FateContext::ICON_ID_OFFSET == 2004);
  assert!(crate::native::client::game::fate::FateContext::MAP_ICON_ID_OFFSET == 2008);
  assert!(crate::native::client::game::fate::FateContext::INACTIVE_MAP_ICON_OFFSET == 2012);
  assert!(crate::native::client::game::fate::FateContext::EVENT_ITEM_OFFSET == 2016);
  assert!(crate::native::client::game::fate::FateContext::EVENT_RANGE_OFFSET == 2020);
  assert!(crate::native::client::game::fate::FateContext::MUSIC_OFFSET == 2024);
  assert!(crate::native::client::game::fate::FateContext::GIVEN_STATUS_OFFSET == 2026);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN4_OFFSET == 2028);
  assert!(crate::native::client::game::fate::FateContext::RULE_OFFSET == 2030);
  assert!(crate::native::client::game::fate::FateContext::FATE_RULE_EX_OFFSET == 2032);
  assert!(crate::native::client::game::fate::FateContext::FATE_RULE_EX_UNKNOWN0_OFFSET == 2034);
  assert!(crate::native::client::game::fate::FateContext::LEVEL_OFFSET == 2035);
  assert!(crate::native::client::game::fate::FateContext::MAX_LEVEL_OFFSET == 2036);
  assert!(crate::native::client::game::fate::FateContext::REQUIRED_CLASS_JOB_CATEGORY_OFFSET == 2037);
  assert!(crate::native::client::game::fate::FateContext::REQUIRED_QUEST2_OFFSET == 2038);
  assert!(crate::native::client::game::fate::FateContext::SCREEN_IMAGE_ACCEPT_OFFSET == 2040);
  assert!(crate::native::client::game::fate::FateContext::SCREEN_IMAGE_COMPLETE_OFFSET == 2042);
  assert!(crate::native::client::game::fate::FateContext::SCREEN_IMAGE_FAILED_OFFSET == 2044);
  assert!(crate::native::client::game::fate::FateContext::ARRAY_EVENT_HANDLER_OFFSET == 2048);
  assert!(crate::native::client::game::fate::FateContext::FATE_CHAIN_OFFSET == 2054);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN1_OFFSET == 2060);
  assert!(crate::native::client::game::fate::FateContext::REQ_EVENT_ITEM_OFFSET == 2064);
  assert!(crate::native::client::game::fate::FateContext::TURN_IN_EVENT_ITEM_OFFSET == 2068);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN20_OFFSET == 2072);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN21_OFFSET == 2076);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN22_OFFSET == 2080);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN10_OFFSET == 2084);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN11_OFFSET == 2088);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN12_OFFSET == 2092);
  assert!(crate::native::client::game::fate::FateContext::OCCUPIED_PERMISSION_OFFSET == 2096);
  assert!(crate::native::client::game::fate::FateContext::UNKNOWN6_OFFSET == 2100);
  assert!(crate::native::client::game::fate::FateContext::REQUIRED_QUEST_OFFSET == 2104);
  assert!(crate::native::client::game::fate::FateContext::FATE_MODE_LOG_MESSAGE_OFFSET == 2108);
  assert!(crate::native::client::game::fate::FateContext::FATE_MODE_MOTIVATION_ICON_OFFSET == 2112);
  assert!(crate::native::client::game::fate::FateContext::FATE_MODE_MOTIVATION_MAP_MARKER_OFFSET == 2116);
  assert!(crate::native::client::game::fate::FateContext::FATE_MODE_OBJECTIVE_ICON_OFFSET == 2120);
  assert!(crate::native::client::game::fate::FateContext::FATE_MODE_OBJECTIVE_MAP_MARKER_OFFSET == 2124);
  assert!(crate::native::client::game::fate::FateContext::LOCATION_OFFSET == 2128);
  assert!(crate::native::client::game::fate::FateContext::RADIUS_OFFSET == 2148);
  assert!(crate::native::client::game::fate::FateContext::SHEET_OFFSET == 2952);
  assert!(crate::native::client::game::fate::FateContext::_MAP_MARKERS_OFFSET == 2992);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fate::FateDirector>() == 1184);
  assert!(align_of::<crate::native::client::game::fate::FateDirector>() == 8);
  assert!(crate::native::client::game::fate::FateDirector::DIRECTOR_OFFSET == 0);
  assert!(crate::native::client::game::fate::FateDirector::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::fate::FateDirector::FATE_LEVEL_OFFSET == 1120);
  assert!(crate::native::client::game::fate::FateDirector::FATE_NPC_OBJECT_ID_OFFSET == 1128);
  assert!(crate::native::client::game::fate::FateDirector::FATE_ID_OFFSET == 1140);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fate::FateManager>() == 208);
  assert!(align_of::<crate::native::client::game::fate::FateManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, fate_start_np_cs) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, unk_string) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, fate_director) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, current_fate) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, fates) == 144);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, synced_fate_id) == 168);
  assert!(core::mem::offset_of!(crate::native::client::game::fate::FateManager, fate_joined) == 175);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fate::fate_context_members::FateMapMarker>() == 208);
  assert!(align_of::<crate::native::client::game::fate::fate_context_members::FateMapMarker>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_context_members::FateMapMarker,
      name
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_context_members::FateMapMarker,
      map_marker_data
    ) == 120
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fate::fate_context_members::FateObjective>() == 32);
  assert!(align_of::<crate::native::client::game::fate::fate_context_members::FateObjective>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_context_members::FateObjective,
      icon_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_context_members::FateObjective,
      target_marker_layout_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_context_members::FateObjective,
      position
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_context_members::FateObjective,
      flags
    ) == 28
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable>() == 2408);
  assert!(align_of::<crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      reset_state
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_enter_territory
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_ui_event
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      enter_event
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_yield
    ) == 320
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_event_scene_task
    ) == 416
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      end_event
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_format_string_callback
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_action_timeline_callback
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_director_update
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      process_event_specific_director_update
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      cancel_by_player_movement
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      handle_start_or_end_command
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      handle_menu_result
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      cancel_interaction
    ) == 1272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_title
    ) == 1640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_event_id
    ) == 1656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_nameplate_icon_for_object
    ) == 1672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      is_active
    ) == 1704
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      update_targetable_status
    ) == 1736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      should_dismiss_ornament
    ) == 2000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      update_shared_timeline_state
    ) == 2024
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      update_timelines_by_bitmask
    ) == 2032
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_description
    ) == 2064
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_relief_text
    ) == 2072
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_time_remaining
    ) == 2080
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      has_timer
    ) == 2088
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_event_item_id
    ) == 2104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_director_todos
    ) == 2128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_massive_pc_content_todos
    ) == 2136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      get_recommended_level
    ) == 2160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::fate::fate_director_members::FateDirectorVirtualTable,
      populate_map_markers
    ) == 2224
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::game_main_members::Festival>() == 4);
  assert!(align_of::<crate::native::client::game::game_main_members::Festival>() == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::game_main_members::Festival, id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::game_main_members::Festival, phase) == 2);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::AstrologianGauge>() == 48);
  assert!(align_of::<crate::native::client::game::gauge::AstrologianGauge>() == 8);
  assert!(crate::native::client::game::gauge::AstrologianGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::AstrologianGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::AstrologianGauge::CARDS_OFFSET == 8);
  assert!(crate::native::client::game::gauge::AstrologianGauge::CARDS_BACKING_OFFSET == 8);
  assert!(crate::native::client::game::gauge::AstrologianGauge::CURRENT_DRAW_OFFSET == 10);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::BardGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::BardGauge>() == 8);
  assert!(crate::native::client::game::gauge::BardGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::BardGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::BardGauge::SONG_TIMER_OFFSET == 8);
  assert!(crate::native::client::game::gauge::BardGauge::REPERTOIRE_OFFSET == 12);
  assert!(crate::native::client::game::gauge::BardGauge::SOUL_VOICE_OFFSET == 13);
  assert!(crate::native::client::game::gauge::BardGauge::RADIANT_FINALE_CODA_OFFSET == 14);
  assert!(crate::native::client::game::gauge::BardGauge::SONG_FLAGS_OFFSET == 15);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::BeastmasterGauge>() == 24);
  assert!(align_of::<crate::native::client::game::gauge::BeastmasterGauge>() == 8);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::TP_GAUGE_OFFSET == 8);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::PET_TP_GAUGE_OFFSET == 9);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::PET_TP_AT_LAST_USE_OFFSET == 10);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::ACTIVE_BATTLEHORN_OFFSET == 11);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::INSTINCTUAL_COMBO_STATE_OFFSET == 12);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::CURRENT_AFFINITY_OFFSET == 13);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::CHAIN_COUNT_OFFSET == 14);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::KINSHIP_STATE_OFFSET == 15);
  assert!(crate::native::client::game::gauge::BeastmasterGauge::INSTINCT_STATE_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::BlackMageGauge>() == 48);
  assert!(align_of::<crate::native::client::game::gauge::BlackMageGauge>() == 8);
  assert!(crate::native::client::game::gauge::BlackMageGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::BlackMageGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::BlackMageGauge::ENOCHIAN_TIMER_OFFSET == 8);
  assert!(crate::native::client::game::gauge::BlackMageGauge::ELEMENT_STANCE_OFFSET == 10);
  assert!(crate::native::client::game::gauge::BlackMageGauge::UMBRAL_HEARTS_OFFSET == 11);
  assert!(crate::native::client::game::gauge::BlackMageGauge::POLYGLOT_STACKS_OFFSET == 12);
  assert!(crate::native::client::game::gauge::BlackMageGauge::BIT_FIELD_D_OFFSET == 13);
  assert!(crate::native::client::game::gauge::BlackMageGauge::ENOCHIAN_FLAGS_OFFSET == 13);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::DancerGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::DancerGauge>() == 8);
  assert!(crate::native::client::game::gauge::DancerGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::DancerGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::DancerGauge::FEATHERS_OFFSET == 8);
  assert!(crate::native::client::game::gauge::DancerGauge::ESPRIT_OFFSET == 9);
  assert!(crate::native::client::game::gauge::DancerGauge::_DANCE_STEPS_OFFSET == 10);
  assert!(crate::native::client::game::gauge::DancerGauge::STEP_INDEX_OFFSET == 14);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::DarkKnightGauge>() == 24);
  assert!(align_of::<crate::native::client::game::gauge::DarkKnightGauge>() == 8);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::BLOOD_OFFSET == 8);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::DARK_ARTS_STATE_OFFSET == 9);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::DARKSIDE_TIMER_OFFSET == 10);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::SHADOW_TIMER_OFFSET == 12);
  assert!(crate::native::client::game::gauge::DarkKnightGauge::DELIRIUM_STEP_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::DragoonGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::DragoonGauge>() == 8);
  assert!(crate::native::client::game::gauge::DragoonGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::DragoonGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::DragoonGauge::LOTD_TIMER_OFFSET == 8);
  assert!(crate::native::client::game::gauge::DragoonGauge::LOTD_STATE_OFFSET == 10);
  assert!(crate::native::client::game::gauge::DragoonGauge::EYE_COUNT_OFFSET == 11);
  assert!(crate::native::client::game::gauge::DragoonGauge::FIRSTMINDS_FOCUS_COUNT_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::GunbreakerGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::GunbreakerGauge>() == 8);
  assert!(crate::native::client::game::gauge::GunbreakerGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::GunbreakerGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::GunbreakerGauge::AMMO_OFFSET == 8);
  assert!(crate::native::client::game::gauge::GunbreakerGauge::MAX_TIMER_DURATION_OFFSET == 10);
  assert!(crate::native::client::game::gauge::GunbreakerGauge::AMMO_COMBO_STEP_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::JobGauge>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::JobGauge>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::gauge::JobGauge, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::MachinistGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::MachinistGauge>() == 8);
  assert!(crate::native::client::game::gauge::MachinistGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::MachinistGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::MachinistGauge::OVERHEAT_TIME_REMAINING_OFFSET == 8);
  assert!(crate::native::client::game::gauge::MachinistGauge::SUMMON_TIME_REMAINING_OFFSET == 10);
  assert!(crate::native::client::game::gauge::MachinistGauge::HEAT_OFFSET == 12);
  assert!(crate::native::client::game::gauge::MachinistGauge::BATTERY_OFFSET == 13);
  assert!(crate::native::client::game::gauge::MachinistGauge::LAST_SUMMON_BATTERY_POWER_OFFSET == 14);
  assert!(crate::native::client::game::gauge::MachinistGauge::TIMER_ACTIVE_OFFSET == 15);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::MonkGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::MonkGauge>() == 8);
  assert!(crate::native::client::game::gauge::MonkGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::MonkGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::MonkGauge::CHAKRA_OFFSET == 8);
  assert!(crate::native::client::game::gauge::MonkGauge::BEAST_CHAKRA1_OFFSET == 9);
  assert!(crate::native::client::game::gauge::MonkGauge::BEAST_CHAKRA2_OFFSET == 10);
  assert!(crate::native::client::game::gauge::MonkGauge::BEAST_CHAKRA3_OFFSET == 11);
  assert!(crate::native::client::game::gauge::MonkGauge::BEAST_CHAKRA_STACKS_OFFSET == 12);
  assert!(crate::native::client::game::gauge::MonkGauge::NADI_OFFSET == 13);
  assert!(crate::native::client::game::gauge::MonkGauge::BLITZ_TIME_REMAINING_OFFSET == 14);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::NinjaGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::NinjaGauge>() == 8);
  assert!(crate::native::client::game::gauge::NinjaGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::NinjaGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::NinjaGauge::NINKI_OFFSET == 8);
  assert!(crate::native::client::game::gauge::NinjaGauge::KAZEMATOI_OFFSET == 10);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::PaladinGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::PaladinGauge>() == 8);
  assert!(crate::native::client::game::gauge::PaladinGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::PaladinGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::PaladinGauge::OATH_GAUGE_OFFSET == 8);
  assert!(crate::native::client::game::gauge::PaladinGauge::CONFITEOR_COMBO_TIMER_OFFSET == 10);
  assert!(crate::native::client::game::gauge::PaladinGauge::CONFITEOR_COMBO_STEP_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::PictomancerGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::PictomancerGauge>() == 8);
  assert!(crate::native::client::game::gauge::PictomancerGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::PictomancerGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::PictomancerGauge::PALLETE_GAUGE_OFFSET == 8);
  assert!(crate::native::client::game::gauge::PictomancerGauge::PAINT_OFFSET == 10);
  assert!(crate::native::client::game::gauge::PictomancerGauge::CANVAS_FLAGS_OFFSET == 11);
  assert!(crate::native::client::game::gauge::PictomancerGauge::CREATURE_FLAGS_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::ReaperGauge>() == 48);
  assert!(align_of::<crate::native::client::game::gauge::ReaperGauge>() == 8);
  assert!(crate::native::client::game::gauge::ReaperGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::ReaperGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::ReaperGauge::SOUL_OFFSET == 8);
  assert!(crate::native::client::game::gauge::ReaperGauge::SHROUD_OFFSET == 9);
  assert!(crate::native::client::game::gauge::ReaperGauge::ENSHROUDED_TIME_REMAINING_OFFSET == 10);
  assert!(crate::native::client::game::gauge::ReaperGauge::LEMURE_SHROUD_OFFSET == 12);
  assert!(crate::native::client::game::gauge::ReaperGauge::VOID_SHROUD_OFFSET == 13);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::RedMageGauge>() == 80);
  assert!(align_of::<crate::native::client::game::gauge::RedMageGauge>() == 8);
  assert!(crate::native::client::game::gauge::RedMageGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::RedMageGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::RedMageGauge::WHITE_MANA_OFFSET == 8);
  assert!(crate::native::client::game::gauge::RedMageGauge::BLACK_MANA_OFFSET == 9);
  assert!(crate::native::client::game::gauge::RedMageGauge::MANA_STACKS_OFFSET == 10);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::SageGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::SageGauge>() == 8);
  assert!(crate::native::client::game::gauge::SageGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::SageGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::SageGauge::ADDERSGALL_TIMER_OFFSET == 8);
  assert!(crate::native::client::game::gauge::SageGauge::ADDERSGALL_OFFSET == 10);
  assert!(crate::native::client::game::gauge::SageGauge::ADDERSTING_OFFSET == 11);
  assert!(crate::native::client::game::gauge::SageGauge::EUKRASIA_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::SamuraiGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::SamuraiGauge>() == 8);
  assert!(crate::native::client::game::gauge::SamuraiGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::SamuraiGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::SamuraiGauge::KAESHI_OFFSET == 10);
  assert!(crate::native::client::game::gauge::SamuraiGauge::KENKI_OFFSET == 11);
  assert!(crate::native::client::game::gauge::SamuraiGauge::MEDITATION_STACKS_OFFSET == 12);
  assert!(crate::native::client::game::gauge::SamuraiGauge::SEN_FLAGS_OFFSET == 13);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::ScholarGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::ScholarGauge>() == 8);
  assert!(crate::native::client::game::gauge::ScholarGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::ScholarGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::ScholarGauge::AETHERFLOW_OFFSET == 8);
  assert!(crate::native::client::game::gauge::ScholarGauge::FAIRY_GAUGE_OFFSET == 9);
  assert!(crate::native::client::game::gauge::ScholarGauge::SERAPH_TIMER_OFFSET == 10);
  assert!(crate::native::client::game::gauge::ScholarGauge::DISMISSED_FAIRY_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::SummonerGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::SummonerGauge>() == 8);
  assert!(crate::native::client::game::gauge::SummonerGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::SummonerGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::SummonerGauge::SUMMON_TIMER_OFFSET == 8);
  assert!(crate::native::client::game::gauge::SummonerGauge::ATTUNEMENT_TIMER_OFFSET == 10);
  assert!(crate::native::client::game::gauge::SummonerGauge::RETURN_SUMMON_OFFSET == 12);
  assert!(crate::native::client::game::gauge::SummonerGauge::RETURN_SUMMON_GLAM_OFFSET == 13);
  assert!(crate::native::client::game::gauge::SummonerGauge::ATTUNEMENT_OFFSET == 14);
  assert!(crate::native::client::game::gauge::SummonerGauge::BIT_FIELD_E_OFFSET == 14);
  assert!(crate::native::client::game::gauge::SummonerGauge::AETHER_FLAGS_OFFSET == 15);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::ViperGauge>() == 24);
  assert!(align_of::<crate::native::client::game::gauge::ViperGauge>() == 8);
  assert!(crate::native::client::game::gauge::ViperGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::ViperGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::ViperGauge::RATTLING_COIL_STACKS_OFFSET == 8);
  assert!(crate::native::client::game::gauge::ViperGauge::ANGUINE_TRIBUTE_OFFSET == 9);
  assert!(crate::native::client::game::gauge::ViperGauge::SERPENT_OFFERING_OFFSET == 10);
  assert!(crate::native::client::game::gauge::ViperGauge::DREAD_COMBO_OFFSET == 11);
  assert!(crate::native::client::game::gauge::ViperGauge::REAWAKENED_TIMER_OFFSET == 14);
  assert!(crate::native::client::game::gauge::ViperGauge::SERPENT_COMBO_STATE_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::WarriorGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::WarriorGauge>() == 8);
  assert!(crate::native::client::game::gauge::WarriorGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::WarriorGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::WarriorGauge::BEAST_GAUGE_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::WhiteMageGauge>() == 16);
  assert!(align_of::<crate::native::client::game::gauge::WhiteMageGauge>() == 8);
  assert!(crate::native::client::game::gauge::WhiteMageGauge::JOB_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::WhiteMageGauge::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gauge::WhiteMageGauge::LILY_TIMER_OFFSET == 10);
  assert!(crate::native::client::game::gauge::WhiteMageGauge::LILY_OFFSET == 12);
  assert!(crate::native::client::game::gauge::WhiteMageGauge::BLOOD_LILY_OFFSET == 13);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::gauge::astrologian_gauge_members::AstrologianGaugeVirtualTable>() == 8
  );
  assert!(
    align_of::<crate::native::client::game::gauge::astrologian_gauge_members::AstrologianGaugeVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::astrologian_gauge_members::AstrologianGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::bard_gauge_members::BardGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::bard_gauge_members::BardGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::bard_gauge_members::BardGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::gauge::beastmaster_gauge_members::BeastmasterGaugeVirtualTable>() == 8
  );
  assert!(
    align_of::<crate::native::client::game::gauge::beastmaster_gauge_members::BeastmasterGaugeVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::beastmaster_gauge_members::BeastmasterGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::black_mage_gauge_members::BlackMageGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::black_mage_gauge_members::BlackMageGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::black_mage_gauge_members::BlackMageGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::dancer_gauge_members::DancerGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::dancer_gauge_members::DancerGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::dancer_gauge_members::DancerGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::dark_knight_gauge_members::DarkKnightGaugeVirtualTable>() == 8);
  assert!(
    align_of::<crate::native::client::game::gauge::dark_knight_gauge_members::DarkKnightGaugeVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::dark_knight_gauge_members::DarkKnightGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::dragoon_gauge_members::DragoonGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::dragoon_gauge_members::DragoonGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::dragoon_gauge_members::DragoonGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::gunbreaker_gauge_members::GunbreakerGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::gunbreaker_gauge_members::GunbreakerGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::gunbreaker_gauge_members::GunbreakerGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::machinist_gauge_members::MachinistGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::machinist_gauge_members::MachinistGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::machinist_gauge_members::MachinistGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::monk_gauge_members::MonkGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::monk_gauge_members::MonkGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::monk_gauge_members::MonkGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::ninja_gauge_members::NinjaGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::ninja_gauge_members::NinjaGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::ninja_gauge_members::NinjaGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::paladin_gauge_members::PaladinGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::paladin_gauge_members::PaladinGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::paladin_gauge_members::PaladinGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::gauge::pictomancer_gauge_members::PictomancerGaugeVirtualTable>() == 8
  );
  assert!(
    align_of::<crate::native::client::game::gauge::pictomancer_gauge_members::PictomancerGaugeVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::pictomancer_gauge_members::PictomancerGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::reaper_gauge_members::ReaperGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::reaper_gauge_members::ReaperGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::reaper_gauge_members::ReaperGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::red_mage_gauge_members::RedMageGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::red_mage_gauge_members::RedMageGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::red_mage_gauge_members::RedMageGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::sage_gauge_members::SageGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::sage_gauge_members::SageGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::sage_gauge_members::SageGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::samurai_gauge_members::SamuraiGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::samurai_gauge_members::SamuraiGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::samurai_gauge_members::SamuraiGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::scholar_gauge_members::ScholarGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::scholar_gauge_members::ScholarGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::scholar_gauge_members::ScholarGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::summoner_gauge_members::SummonerGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::summoner_gauge_members::SummonerGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::summoner_gauge_members::SummonerGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::viper_gauge_members::ViperGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::viper_gauge_members::ViperGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::viper_gauge_members::ViperGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::warrior_gauge_members::WarriorGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::warrior_gauge_members::WarriorGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::warrior_gauge_members::WarriorGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gauge::white_mage_gauge_members::WhiteMageGaugeVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::gauge::white_mage_gauge_members::WhiteMageGaugeVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gauge::white_mage_gauge_members::WhiteMageGaugeVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gimmick::GimmickAccessor>() == 784);
  assert!(align_of::<crate::native::client::game::gimmick::GimmickAccessor>() == 8);
  assert!(crate::native::client::game::gimmick::GimmickAccessor::GIMMICK_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::gimmick::GimmickAccessor::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gimmick::GimmickBill>() == 744);
  assert!(align_of::<crate::native::client::game::gimmick::GimmickBill>() == 8);
  assert!(crate::native::client::game::gimmick::GimmickBill::GIMMICK_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::gimmick::GimmickBill::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gimmick::GimmickEventHandler>() == 744);
  assert!(align_of::<crate::native::client::game::gimmick::GimmickEventHandler>() == 8);
  assert!(crate::native::client::game::gimmick::GimmickEventHandler::LUA_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::gimmick::GimmickEventHandler::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gimmick::GimmickEventHandler::CONTENT_SHEET_WAITER_OFFSET == 736);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gimmick::GimmickRect>() == 792);
  assert!(align_of::<crate::native::client::game::gimmick::GimmickRect>() == 8);
  assert!(crate::native::client::game::gimmick::GimmickRect::GIMMICK_EVENT_HANDLER_OFFSET == 0);
  assert!(crate::native::client::game::gimmick::GimmickRect::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gimmick::GimmickRect::UNK310_OFFSET == 784);
  assert!(crate::native::client::game::gimmick::GimmickRect::ACTIVE_OFFSET == 785);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable>() == 2168
  );
  assert!(
    align_of::<crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      reset_state
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_enter_territory
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_ui_event
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      enter_event
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_yield
    ) == 320
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_event_scene_task
    ) == 416
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      end_event
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_format_string_callback
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_action_timeline_callback
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_director_update
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      process_event_specific_director_update
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      cancel_by_player_movement
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      handle_start_or_end_command
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      handle_menu_result
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      cancel_interaction
    ) == 1272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_title
    ) == 1640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_event_id
    ) == 1656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_nameplate_icon_for_object
    ) == 1672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      is_active
    ) == 1704
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      update_targetable_status
    ) == 1736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      should_dismiss_ornament
    ) == 2000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      update_shared_timeline_state
    ) == 2024
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      update_timelines_by_bitmask
    ) == 2032
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_description
    ) == 2064
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_relief_text
    ) == 2072
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_time_remaining
    ) == 2080
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      has_timer
    ) == 2088
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_event_item_id
    ) == 2104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_director_todos
    ) == 2128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_massive_pc_content_todos
    ) == 2136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_accessor_members::GimmickAccessorVirtualTable,
      get_recommended_level
    ) == 2160
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable>() == 2168);
  assert!(align_of::<crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      reset_state
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_enter_territory
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_ui_event
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      enter_event
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_yield
    ) == 320
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_event_scene_task
    ) == 416
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      end_event
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_format_string_callback
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_action_timeline_callback
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_director_update
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      process_event_specific_director_update
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      cancel_by_player_movement
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      handle_start_or_end_command
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      handle_menu_result
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      cancel_interaction
    ) == 1272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_title
    ) == 1640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_event_id
    ) == 1656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_nameplate_icon_for_object
    ) == 1672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      is_active
    ) == 1704
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      update_targetable_status
    ) == 1736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      should_dismiss_ornament
    ) == 2000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      update_shared_timeline_state
    ) == 2024
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      update_timelines_by_bitmask
    ) == 2032
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_description
    ) == 2064
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_relief_text
    ) == 2072
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_time_remaining
    ) == 2080
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      has_timer
    ) == 2088
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_event_item_id
    ) == 2104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_director_todos
    ) == 2128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_massive_pc_content_todos
    ) == 2136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_bill_members::GimmickBillVirtualTable,
      get_recommended_level
    ) == 2160
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable>() ==
      2168
  );
  assert!(
    align_of::<crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      reset_state
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_enter_territory
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_ui_event
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      enter_event
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_yield
    ) == 320
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_event_scene_task
    ) == 416
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      end_event
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_format_string_callback
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_action_timeline_callback
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_director_update
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      process_event_specific_director_update
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      cancel_by_player_movement
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      handle_start_or_end_command
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      handle_menu_result
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      cancel_interaction
    ) == 1272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_title
    ) == 1640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_event_id
    ) == 1656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_nameplate_icon_for_object
    ) == 1672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      is_active
    ) == 1704
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      update_targetable_status
    ) == 1736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      should_dismiss_ornament
    ) == 2000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      update_shared_timeline_state
    ) == 2024
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      update_timelines_by_bitmask
    ) == 2032
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_description
    ) == 2064
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_relief_text
    ) == 2072
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_time_remaining
    ) == 2080
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      has_timer
    ) == 2088
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_event_item_id
    ) == 2104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_director_todos
    ) == 2128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_massive_pc_content_todos
    ) == 2136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_event_handler_members::GimmickEventHandlerVirtualTable,
      get_recommended_level
    ) == 2160
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable>() == 2168);
  assert!(align_of::<crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      reset_state
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_enter_territory
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_ui_event
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      enter_event
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_yield
    ) == 320
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_event_scene_task
    ) == 416
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      end_event
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_format_string_callback
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_action_timeline_callback
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_director_update
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      process_event_specific_director_update
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      cancel_by_player_movement
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      handle_start_or_end_command
    ) == 712
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      handle_menu_result
    ) == 720
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      cancel_interaction
    ) == 1272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_title
    ) == 1640
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_event_id
    ) == 1656
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_nameplate_icon_for_object
    ) == 1672
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      is_active
    ) == 1704
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      update_targetable_status
    ) == 1736
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      should_dismiss_ornament
    ) == 2000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      update_shared_timeline_state
    ) == 2024
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      update_timelines_by_bitmask
    ) == 2032
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_description
    ) == 2064
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_relief_text
    ) == 2072
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_time_remaining
    ) == 2080
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      has_timer
    ) == 2088
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_event_item_id
    ) == 2104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_director_todos
    ) == 2128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_massive_pc_content_todos
    ) == 2136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gimmick::gimmick_rect_members::GimmickRectVirtualTable,
      get_recommended_level
    ) == 2160
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gold_saucer::GFateDirector>() == 1968);
  assert!(align_of::<crate::native::client::game::gold_saucer::GFateDirector>() == 8);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::GOLD_SAUCER_DIRECTOR_OFFSET == 0);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::MAP_MARKER_TOOLTIP_TEXT_OFFSET == 1568);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::MAP_MARKER_LEVEL_ID_OFFSET == 1672);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::MAP_MARKER_ICON_ID_OFFSET == 1680);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::_OBJECT_IDS_OFFSET == 1800);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::END_TIMESTAMP_OFFSET == 1928);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::BGM_ID_OFFSET == 1940);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::SCREEN_IMAGE_ID1_OFFSET == 1944);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::SCREEN_IMAGE_ID2_OFFSET == 1946);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::SCREEN_IMAGE_ID3_OFFSET == 1948);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::GATE_TYPE_OFFSET == 1950);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::GATE_POSITION_TYPE_OFFSET == 1951);
  assert!(crate::native::client::game::gold_saucer::GFateDirector::FLAGS_OFFSET == 1956);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::gold_saucer::GoldSaucerManager>() == 104);
  assert!(align_of::<crate::native::client::game::gold_saucer::GoldSaucerManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gold_saucer::GoldSaucerManager,
      current_g_fate_director
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::gold_saucer::GoldSaucerManager,
      weekly_lot_offset_time
    ) == 80
  );
  assert!(core::mem::offset_of!(crate::native::client::game::gold_saucer::GoldSaucerManager, flags) == 88);
};
