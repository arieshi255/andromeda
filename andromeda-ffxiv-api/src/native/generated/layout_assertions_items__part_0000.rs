use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::ChatClient>() == 168);
  assert!(align_of::<crate::native::application::network::ChatClient>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::ChatClient, client_base) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::ClientBase>() == 160);
  assert!(align_of::<crate::native::application::network::ClientBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::ClientBase, host) == 0);
  assert!(core::mem::offset_of!(crate::native::application::network::ClientBase, port) == 104);
  assert!(core::mem::offset_of!(crate::native::application::network::ClientBase, transport_layer) == 108);
  assert!(core::mem::offset_of!(crate::native::application::network::ClientBase, unk72) == 114);
  assert!(core::mem::offset_of!(crate::native::application::network::ClientBase, host_full_details) == 120);
  assert!(core::mem::offset_of!(crate::native::application::network::ClientBase, keep_alive_zone) == 144);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::ClientBase,
      keep_alive_inverval_zone
    ) == 148
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::LogoutCallbackInterface>() == 8);
  assert!(align_of::<crate::native::application::network::LogoutCallbackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::LogoutCallbackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::NetworkModule>() == 3152);
  assert!(align_of::<crate::native::application::network::NetworkModule>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, lobby_count) == 40);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, _lobby_ports) == 44);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, _lobby_hosts) == 104);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      operating_system_type_and_version
    ) == 1564
  );
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, save_data_bank_port) == 1568);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, save_data_bank_host) == 1576);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, save_data_bank_mode) == 1680);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, dkt_web_port) == 1684);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, dkt_web_host) == 1688);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, active_lobby_port) == 1792);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, active_lobby_host) == 1800);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, alternate_lobby_port) == 1904);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, alternate_lobby_host) == 1912);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, lobby_retry_count) == 2016);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, lobby_retry_interval) == 2020);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, lobby_ping) == 2024);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, front_port) == 2028);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, front_host) == 2032);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, front_protocol) == 2136);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, use_cfg_frontend) == 2240);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, ticket) == 2248);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, world) == 2352);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, zone_name) == 2456);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_a00) == 2560);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, zone_client) == 2672);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, chat_client) == 2680);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, win_sock_initialized) == 2721);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      packet_receiver_callback
    ) == 2728
  );
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, zone_login_callback) == 2736);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, logout_callback) == 2744);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_ad0) == 2768);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_b28) == 2856);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, current_device_time) == 2900);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      current_device_time_millis
    ) == 2904
  );
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_b68) == 2920);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_b88) == 2952);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_bb0) == 2992);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      unk_time_bb0_update_frequency
    ) == 3016
  );
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_bd0) == 3024);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_be8) == 3048);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, current_instance) == 3078);
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, keep_alive_zone) == 3088);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      keep_alive_interval_zone
    ) == 3092
  );
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, keep_alive_chat) == 3096);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      keep_alive_interval_chat
    ) == 3100
  );
  assert!(core::mem::offset_of!(crate::native::application::network::NetworkModule, unk_time_c20) == 3104);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::NetworkModule,
      is_in_cross_world_duty
    ) == 3128
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::PacketReceiverCallbackInterface>() == 8);
  assert!(align_of::<crate::native::application::network::PacketReceiverCallbackInterface>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::ZoneClient>() == 160);
  assert!(align_of::<crate::native::application::network::ZoneClient>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::ZoneClient, client_base) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::ZoneLoginCallbackInterface>() == 8);
  assert!(align_of::<crate::native::application::network::ZoneLoginCallbackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::ZoneLoginCallbackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::lobby_client::LobbyRequestCallback>() == 8);
  assert!(align_of::<crate::native::application::network::lobby_client::LobbyRequestCallback>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::lobby_client::LobbyRequestCallback,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::lobby_client::LobbyStatusCode>() == 128);
  assert!(align_of::<crate::native::application::network::lobby_client::LobbyStatusCode>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::lobby_client::LobbyStatusCode, code) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::lobby_client::LobbyStatusCode,
      code_type
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::lobby_client::LobbyStatusCode,
      string
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::lobby_client::LobbyStatusCode,
      error_sheet_row
    ) == 120
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::lobby_client::lobby_request_callback_members::LobbyRequestCallbackVirtualTable>() == 40);
  assert!(align_of::<crate::native::application::network::lobby_client::lobby_request_callback_members::LobbyRequestCallbackVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::lobby_client::lobby_request_callback_members::LobbyRequestCallbackVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::application::network::lobby_client::lobby_request_callback_members::LobbyRequestCallbackVirtualTable, report_error) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::application::network::logout_callback_interface_members::LogoutCallbackInterfaceVirtualTable
    >() ==
      16
  );
  assert!(
    align_of::<
      crate::native::application::network::logout_callback_interface_members::LogoutCallbackInterfaceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::logout_callback_interface_members::LogoutCallbackInterfaceVirtualTable,
      on_logout
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::logout_callback_interface_members::LogoutParams>() == 8);
  assert!(align_of::<crate::native::application::network::logout_callback_interface_members::LogoutParams>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::logout_callback_interface_members::LogoutParams,
      type_
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::logout_callback_interface_members::LogoutParams,
      code
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::Base>() == 8);
  assert!(align_of::<crate::native::application::network::work_definitions::Base>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::BeastReputationWork>() == 16);
  assert!(align_of::<crate::native::application::network::work_definitions::BeastReputationWork>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::BeastReputationWork,
      base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::BeastReputationWork,
      rank
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::BeastReputationWork,
      value
    ) == 10
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::ClientSelectData>() == 320);
  assert!(align_of::<crate::native::application::network::work_definitions::ClientSelectData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      _display_name
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      current_class
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      _class_lv
    ) == 42
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      race
    ) == 106
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      tribe
    ) == 107
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      sex
    ) == 108
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      birth_month
    ) == 109
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      birthday
    ) == 110
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      guardian_deity
    ) == 111
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      first_class
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      zone_id
    ) == 114
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      territory_type
    ) == 116
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      content_finder_condition
    ) == 118
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      customize_data
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      model_main_weapon
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      model_sub_weapon
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      _model_equip
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      _equip_stain1
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      _glasses
    ) == 218
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      additional_time_end_remake
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      remake_flag
    ) == 228
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      config_flags
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      voice_id
    ) == 234
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      is_new_game
    ) == 235
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      _world_name
    ) == 236
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      login_status
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::ClientSelectData,
      is_out_territory
    ) == 280
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::DailyQuestWork>() == 16);
  assert!(align_of::<crate::native::application::network::work_definitions::DailyQuestWork>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::DailyQuestWork,
      base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::DailyQuestWork,
      quest_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::DailyQuestWork,
      flags
    ) == 10
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::LeveWork>() == 24);
  assert!(align_of::<crate::native::application::network::work_definitions::LeveWork>() == 2);
  assert!(core::mem::offset_of!(crate::native::application::network::work_definitions::LeveWork, base) == 0);
  assert!(core::mem::offset_of!(crate::native::application::network::work_definitions::LeveWork, leve_id) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::LeveWork,
      sequence
    ) == 10
  );
  assert!(core::mem::offset_of!(crate::native::application::network::work_definitions::LeveWork, flags) == 12);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::LeveWork,
      leve_seed
    ) == 14
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::LeveWork,
      clear_class
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::QuestWork>() == 24);
  assert!(align_of::<crate::native::application::network::work_definitions::QuestWork>() == 2);
  assert!(core::mem::offset_of!(crate::native::application::network::work_definitions::QuestWork, base) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::QuestWork,
      quest_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::QuestWork,
      sequence
    ) == 10
  );
  assert!(core::mem::offset_of!(crate::native::application::network::work_definitions::QuestWork, flags) == 11);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::QuestWork,
      _variables
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::QuestWork,
      accept_class_job
    ) == 18
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::work_definitions::TrackingWork>() == 16);
  assert!(align_of::<crate::native::application::network::work_definitions::TrackingWork>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::TrackingWork,
      base
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::TrackingWork,
      quest_type
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::application::network::work_definitions::TrackingWork,
      index
    ) == 9
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::application::network::zone_login_callback_interface_members::ZoneLoginCallbackInterfaceVirtualTable>() == 16);
  assert!(align_of::<crate::native::application::network::zone_login_callback_interface_members::ZoneLoginCallbackInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::application::network::zone_login_callback_interface_members::ZoneLoginCallbackInterfaceVirtualTable, on_zone_login) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ActionManager>() == 2048);
  assert!(align_of::<crate::native::client::game::ActionManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, animation_lock) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, companion_action_cooldown) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, buddy_action_cooldown) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, pet_action_cooldown) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, num_pet_actions_on_cooldown) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_spell_id) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_action_type) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_action_id) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_time_elapsed) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_time_total) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_target_id) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_target_position) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, cast_rotation) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, combo) == 96);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, action_queued) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, queued_action_type) == 108);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, queued_action_id) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, queued_target_id) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, queued_extra_param) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, queue_type) == 132);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, queued_combo_route_id) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, area_targeting_action_id) == 144);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, area_targeting_action_type) == 148);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, area_targeting_spell_id) == 152);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ActionManager,
      area_targeting_execute_at_object
    ) == 160
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, area_targeting_vfx1) == 176);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, area_targeting_vfx2) == 184);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ActionManager,
      area_targeting_execute_at_cursor
    ) == 192
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, ballista_active) == 240);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, ballista_row_id) == 241);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, ballista_origin) == 256);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, ballista_ref_angle) == 272);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, ballista_radius) == 276);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, ballista_entity_id) == 280);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, last_used_action_sequence) == 288);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, last_handled_action_sequence) == 290);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, _blue_mage_actions) == 292);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, _beastmaster_pets) == 388);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, _cooldowns) == 392);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, _proc_timers) == 1992);
  assert!(core::mem::offset_of!(crate::native::client::game::ActionManager, distance_to_target_hitbox) == 2028);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::AimingCamera>() == 896);
  assert!(align_of::<crate::native::client::game::AimingCamera>() == 8);
  assert!(crate::native::client::game::AimingCamera::CAMERA_BASE_OFFSET == 0);
  assert!(crate::native::client::game::AimingCamera::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::AimingCamera::SCENE_CAMERA0_OFFSET == 288);
  assert!(crate::native::client::game::AimingCamera::SCENE_CAMERA1_OFFSET == 544);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::BGMSystem>() == 256);
  assert!(align_of::<crate::native::client::game::BGMSystem>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, num_scenes) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, scenes) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, current_situation_kind) == 216);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, play_battle_bgm) == 220);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, unk_battle_bgm_duration0) == 224);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, unk_battle_bgm_duration1) == 228);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, bgm_play_zone_in_only) == 242);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, lasting_bgm) == 248);
  assert!(core::mem::offset_of!(crate::native::client::game::BGMSystem, continue_bgm_until_warp) == 249);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::Balloon>() == 128);
  assert!(align_of::<crate::native::client::game::Balloon>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, default_balloon_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, now_playing_balloon_id) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, play_timer) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, type_) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, state) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, text) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::Balloon, unk_bool) == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::BattleLog>() == 1);
  assert!(align_of::<crate::native::client::game::BattleLog>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::CSBonusEventInfo>() == 16);
  assert!(align_of::<crate::native::client::game::CSBonusEventInfo>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusEventInfo, season) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusEventInfo, base_time) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusEventInfo, season_target) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusEventInfo, is_open_shop) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusEventInfo, is_open_mission) == 13);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::CSBonusManager>() == 376);
  assert!(align_of::<crate::native::client::game::CSBonusManager>() == 8);
  assert!(crate::native::client::game::CSBonusManager::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::CSBonusManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::CSBonusManager::EVENT_INFO_OFFSET == 8);
  assert!(crate::native::client::game::CSBonusManager::MISSION_INFO_OFFSET == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::CSBonusMissionInfo>() == 176);
  assert!(align_of::<crate::native::client::game::CSBonusMissionInfo>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, seed_base) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _unk_achieve_flag) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _wb_achieve_flag) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _pm_achieve_flag) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _mm_achieve_flag) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _unk_receive_flag) == 84);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _wb_receive_flag) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _pm_receive_flag) == 124);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _mm_receive_flag) == 144);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _unk_count) == 164);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _wb_count) == 166);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _pm_count) == 168);
  assert!(core::mem::offset_of!(crate::native::client::game::CSBonusMissionInfo, _mm_count) == 170);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::Camera>() == 704);
  assert!(align_of::<crate::native::client::game::Camera>() == 8);
  assert!(crate::native::client::game::Camera::CAMERA_BASE_OFFSET == 0);
  assert!(crate::native::client::game::Camera::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::Camera::DISTANCE_OFFSET == 292);
  assert!(crate::native::client::game::Camera::MIN_DISTANCE_OFFSET == 296);
  assert!(crate::native::client::game::Camera::MAX_DISTANCE_OFFSET == 300);
  assert!(crate::native::client::game::Camera::FO_V_OFFSET == 304);
  assert!(crate::native::client::game::Camera::MIN_FO_V_OFFSET == 308);
  assert!(crate::native::client::game::Camera::MAX_FO_V_OFFSET == 312);
  assert!(crate::native::client::game::Camera::DIR_H_OFFSET == 320);
  assert!(crate::native::client::game::Camera::DIR_V_OFFSET == 324);
  assert!(crate::native::client::game::Camera::INPUT_DELTA_H_ADJUSTED_OFFSET == 328);
  assert!(crate::native::client::game::Camera::INPUT_DELTA_V_ADJUSTED_OFFSET == 332);
  assert!(crate::native::client::game::Camera::INPUT_DELTA_H_OFFSET == 336);
  assert!(crate::native::client::game::Camera::INPUT_DELTA_V_OFFSET == 340);
  assert!(crate::native::client::game::Camera::DIR_V_MIN_OFFSET == 344);
  assert!(crate::native::client::game::Camera::DIR_V_MAX_OFFSET == 348);
  assert!(crate::native::client::game::Camera::ZOOM_MODE_OFFSET == 384);
  assert!(crate::native::client::game::Camera::CONTROL_MODE_OFFSET == 388);
  assert!(crate::native::client::game::Camera::INTERP_DISTANCE_OFFSET == 396);
  assert!(crate::native::client::game::Camera::SAVED_DISTANCE_OFFSET == 408);
  assert!(crate::native::client::game::Camera::LAST_POSITION_OFFSET == 448);
  assert!(crate::native::client::game::Camera::LAST_LOOK_AT_VECTOR_OFFSET == 464);
  assert!(crate::native::client::game::Camera::SHOULD_RESET_ANGLES_OFFSET == 480);
  assert!(crate::native::client::game::Camera::TILT_OFFSET_OFFSET == 484);
  assert!(crate::native::client::game::Camera::IS_EVENT_CAMERA_AUTO_CONTROL_OFFSET == 488);
  assert!(crate::native::client::game::Camera::SAVED_MODEL_SKELETON_ID_OFFSET == 572);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_THIRD_PERSON_DEFAULT_Y_ANGLE_OFFSET == 656);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_THIRD_PERSON_DEFAULT_ZOOM_OFFSET == 660);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_THIRD_PERSON_DEFAULT_DISTANCE_OFFSET == 664);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_FIRST_PERSON_DEFAULT_Y_ANGLE_OFFSET == 668);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_FIRST_PERSON_DEFAULT_ZOOM_OFFSET == 672);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_FIRST_PERSON_DEFAULT_DISTANCE_OFFSET == 676);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_LOCKON_DEFAULT_Y_ANGLE_OFFSET == 680);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_LOCKON_DEFAULT_ZOOM_OFFSET == 684);
  assert!(crate::native::client::game::Camera::CONFIG_OPTION_LOCKON_DEFAULT_DISTANCE_OFFSET == 688);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::CameraBase>() == 288);
  assert!(align_of::<crate::native::client::game::CameraBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::CameraBase, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::CameraBase, scene_camera) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::CameraBase, unk110) == 272);
  assert!(core::mem::offset_of!(crate::native::client::game::CameraBase, unk114) == 276);
  assert!(core::mem::offset_of!(crate::native::client::game::CameraBase, unk118) == 280);
  assert!(core::mem::offset_of!(crate::native::client::game::CameraBase, unk11c) == 284);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::CharamakeAvatarSaveDataContainer>() == 40632);
  assert!(align_of::<crate::native::client::game::CharamakeAvatarSaveDataContainer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::CharamakeAvatarSaveDataContainer, release) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::CharamakeAvatarSaveDataContainer, beta) == 12824);
  assert!(core::mem::offset_of!(crate::native::client::game::CharamakeAvatarSaveDataContainer, benchmark) == 25648);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::CharamakeAvatarSaveDataContainer,
      free_trial
    ) == 38472
  );
  assert!(core::mem::offset_of!(crate::native::client::game::CharamakeAvatarSaveDataContainer, variable) == 40472);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ChocoboTaxiManager>() == 64);
  assert!(align_of::<crate::native::client::game::ChocoboTaxiManager>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ChocoboTaxiManager, id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ChocoboTaxiManager, client_path_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ChocoboTaxiManager, dismount_position) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ChocoboTaxiManager, state) == 48);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ChocoboTaxiManager,
      registered_for_duty_error_shown
    ) == 52
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ColliderProvider>() == 140);
  assert!(align_of::<crate::native::client::game::ColliderProvider>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ColliderProvider, has_colliders) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ColliderProvider,
      unk_collider_layer8_instance_key
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ColliderProvider, collider_list) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ComboDetail>() == 8);
  assert!(align_of::<crate::native::client::game::ComboDetail>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ComboDetail, timer) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ComboDetail, action) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::Conditions>() == 116);
  assert!(align_of::<crate::native::client::game::Conditions>() == 4);
  assert!(crate::native::client::game::Conditions::NONE_OFFSET == 0);
  assert!(crate::native::client::game::Conditions::_FLAGS_OFFSET == 0);
  assert!(crate::native::client::game::Conditions::NORMAL_OFFSET == 1);
  assert!(crate::native::client::game::Conditions::DEAD_OFFSET == 2);
  assert!(crate::native::client::game::Conditions::EMOTING_OFFSET == 3);
  assert!(crate::native::client::game::Conditions::MOUNTED_OFFSET == 4);
  assert!(crate::native::client::game::Conditions::CRAFTING_OFFSET == 5);
  assert!(crate::native::client::game::Conditions::GATHERING_OFFSET == 6);
  assert!(crate::native::client::game::Conditions::MELDING_MATERIA_OFFSET == 7);
  assert!(crate::native::client::game::Conditions::ANIM_LOCK_OFFSET == 8);
  assert!(crate::native::client::game::Conditions::CARRYING_OFFSET == 9);
  assert!(crate::native::client::game::Conditions::RIDING_PILLION_OFFSET == 10);
  assert!(crate::native::client::game::Conditions::IN_THAT_POSITION_OFFSET == 11);
  assert!(crate::native::client::game::Conditions::CHOCOBO_RACING_OFFSET == 12);
  assert!(crate::native::client::game::Conditions::PLAYING_MINI_GAME_OFFSET == 13);
  assert!(crate::native::client::game::Conditions::PLAYING_LORD_OF_VERMINION_OFFSET == 14);
  assert!(crate::native::client::game::Conditions::PARTICIPATING_IN_CUSTOM_MATCH_OFFSET == 15);
  assert!(crate::native::client::game::Conditions::PERFORMING_OFFSET == 16);
  assert!(crate::native::client::game::Conditions::UNKNOWN17_OFFSET == 17);
  assert!(crate::native::client::game::Conditions::UNKNOWN18_OFFSET == 18);
  assert!(crate::native::client::game::Conditions::UNKNOWN19_OFFSET == 19);
  assert!(crate::native::client::game::Conditions::UNKNOWN20_OFFSET == 20);
  assert!(crate::native::client::game::Conditions::UNKNOWN21_OFFSET == 21);
  assert!(crate::native::client::game::Conditions::UNKNOWN22_OFFSET == 22);
  assert!(crate::native::client::game::Conditions::UNKNOWN23_OFFSET == 23);
  assert!(crate::native::client::game::Conditions::UNKNOWN24_OFFSET == 24);
  assert!(crate::native::client::game::Conditions::OCCUPIED_OFFSET == 25);
  assert!(crate::native::client::game::Conditions::IN_COMBAT_OFFSET == 26);
  assert!(crate::native::client::game::Conditions::CASTING_OFFSET == 27);
  assert!(crate::native::client::game::Conditions::SUFFERING_STATUS_AFFLICTION_OFFSET == 28);
  assert!(crate::native::client::game::Conditions::SUFFERING_STATUS_AFFLICTION2_OFFSET == 29);
  assert!(crate::native::client::game::Conditions::OCCUPIED30_OFFSET == 30);
  assert!(crate::native::client::game::Conditions::OCCUPIED_IN_EVENT_OFFSET == 31);
  assert!(crate::native::client::game::Conditions::OCCUPIED_IN_QUEST_EVENT_OFFSET == 32);
  assert!(crate::native::client::game::Conditions::OCCUPIED33_OFFSET == 33);
  assert!(crate::native::client::game::Conditions::BOUND_BY_DUTY_OFFSET == 34);
  assert!(crate::native::client::game::Conditions::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET == 35);
  assert!(crate::native::client::game::Conditions::IN_DUELING_AREA_OFFSET == 36);
  assert!(crate::native::client::game::Conditions::TRADE_OPEN_OFFSET == 37);
  assert!(crate::native::client::game::Conditions::OCCUPIED38_OFFSET == 38);
  assert!(crate::native::client::game::Conditions::OCCUPIED39_OFFSET == 39);
  assert!(crate::native::client::game::Conditions::EXECUTING_CRAFTING_ACTION_OFFSET == 40);
  assert!(crate::native::client::game::Conditions::PREPARING_TO_CRAFT_OFFSET == 41);
  assert!(crate::native::client::game::Conditions::EXECUTING_GATHERING_ACTION_OFFSET == 42);
  assert!(crate::native::client::game::Conditions::FISHING_OFFSET == 43);
  assert!(crate::native::client::game::Conditions::UNKNOWN44_OFFSET == 44);
  assert!(crate::native::client::game::Conditions::BETWEEN_AREAS_OFFSET == 45);
  assert!(crate::native::client::game::Conditions::STEALTHED_OFFSET == 46);
  assert!(crate::native::client::game::Conditions::UNKNOWN47_OFFSET == 47);
  assert!(crate::native::client::game::Conditions::JUMPING_OFFSET == 48);
  assert!(crate::native::client::game::Conditions::USING_CHOCOBO_TAXI_OFFSET == 49);
  assert!(crate::native::client::game::Conditions::OCCUPIED_SUMMONING_BELL_OFFSET == 50);
  assert!(crate::native::client::game::Conditions::BETWEEN_AREAS51_OFFSET == 51);
  assert!(crate::native::client::game::Conditions::SYSTEM_ERROR_OFFSET == 52);
  assert!(crate::native::client::game::Conditions::LOGGING_OUT_OFFSET == 53);
  assert!(crate::native::client::game::Conditions::CONDITION_LOCATION_OFFSET == 54);
  assert!(crate::native::client::game::Conditions::WAITING_FOR_DUTY_OFFSET == 55);
  assert!(crate::native::client::game::Conditions::BOUND_BY_DUTY56_OFFSET == 56);
  assert!(crate::native::client::game::Conditions::MOUNT_OR_ORNAMENT_TRANSITION_OFFSET == 57);
  assert!(crate::native::client::game::Conditions::WATCHING_CUTSCENE_OFFSET == 58);
  assert!(crate::native::client::game::Conditions::WAITING_FOR_DUTY_FINDER_OFFSET == 59);
  assert!(crate::native::client::game::Conditions::CREATING_CHARACTER_OFFSET == 60);
  assert!(crate::native::client::game::Conditions::JUMPING61_OFFSET == 61);
  assert!(crate::native::client::game::Conditions::PV_P_DISPLAY_ACTIVE_OFFSET == 62);
  assert!(crate::native::client::game::Conditions::SUFFERING_STATUS_AFFLICTION63_OFFSET == 63);
  assert!(crate::native::client::game::Conditions::MOUNTING_OFFSET == 64);
  assert!(crate::native::client::game::Conditions::CARRYING_ITEM_OFFSET == 65);
  assert!(crate::native::client::game::Conditions::USING_PARTY_FINDER_OFFSET == 66);
  assert!(crate::native::client::game::Conditions::USING_HOUSING_FUNCTIONS_OFFSET == 67);
  assert!(crate::native::client::game::Conditions::TRANSFORMED_OFFSET == 68);
  assert!(crate::native::client::game::Conditions::ON_FREE_TRIAL_OFFSET == 69);
  assert!(crate::native::client::game::Conditions::BEING_MOVED_OFFSET == 70);
  assert!(crate::native::client::game::Conditions::MOUNTING71_OFFSET == 71);
  assert!(crate::native::client::game::Conditions::SUFFERING_STATUS_AFFLICTION72_OFFSET == 72);
  assert!(crate::native::client::game::Conditions::SUFFERING_STATUS_AFFLICTION73_OFFSET == 73);
  assert!(crate::native::client::game::Conditions::REGISTERING_FOR_RACE_OR_MATCH_OFFSET == 74);
  assert!(crate::native::client::game::Conditions::WAITING_FOR_RACE_OR_MATCH_OFFSET == 75);
  assert!(crate::native::client::game::Conditions::WAITING_FOR_TRIPLE_TRIAD_MATCH_OFFSET == 76);
  assert!(crate::native::client::game::Conditions::IN_FLIGHT_OFFSET == 77);
  assert!(crate::native::client::game::Conditions::WATCHING_CUTSCENE78_OFFSET == 78);
  assert!(crate::native::client::game::Conditions::IN_DEEP_DUNGEON_OFFSET == 79);
  assert!(crate::native::client::game::Conditions::SWIMMING_OFFSET == 80);
  assert!(crate::native::client::game::Conditions::DIVING_OFFSET == 81);
  assert!(crate::native::client::game::Conditions::REGISTERING_FOR_TRIPLE_TRIAD_MATCH_OFFSET == 82);
  assert!(crate::native::client::game::Conditions::WAITING_FOR_TRIPLE_TRIAD_MATCH83_OFFSET == 83);
  assert!(crate::native::client::game::Conditions::PARTICIPATING_IN_CROSS_WORLD_PARTY_OR_ALLIANCE_OFFSET == 84);
  assert!(crate::native::client::game::Conditions::UNKNOWN85_OFFSET == 85);
  assert!(crate::native::client::game::Conditions::DUTY_RECORDER_PLAYBACK_OFFSET == 86);
  assert!(crate::native::client::game::Conditions::CASTING87_OFFSET == 87);
  assert!(crate::native::client::game::Conditions::MOUNT_IMMOBILE_OFFSET == 88);
  assert!(crate::native::client::game::Conditions::IN_THIS_STATE89_OFFSET == 89);
  assert!(crate::native::client::game::Conditions::ROLE_PLAYING_OFFSET == 90);
  assert!(crate::native::client::game::Conditions::IN_DUTY_QUEUE_OFFSET == 91);
  assert!(crate::native::client::game::Conditions::READYING_VISIT_OTHER_WORLD_OFFSET == 92);
  assert!(crate::native::client::game::Conditions::WAITING_TO_VISIT_OTHER_WORLD_OFFSET == 93);
  assert!(crate::native::client::game::Conditions::USING_FASHION_ACCESSORY_OFFSET == 94);
  assert!(crate::native::client::game::Conditions::BOUND_BY_DUTY95_OFFSET == 95);
  assert!(crate::native::client::game::Conditions::UNKNOWN96_OFFSET == 96);
  assert!(crate::native::client::game::Conditions::DISGUISED_OFFSET == 97);
  assert!(crate::native::client::game::Conditions::RECRUITING_WORLD_ONLY_OFFSET == 98);
  assert!(crate::native::client::game::Conditions::UNKNOWN99_OFFSET == 99);
  assert!(crate::native::client::game::Conditions::EDITING_PORTRAIT_OFFSET == 100);
  assert!(crate::native::client::game::Conditions::UNKNOWN101_OFFSET == 101);
  assert!(crate::native::client::game::Conditions::PILOTING_MECH_OFFSET == 102);
  assert!(crate::native::client::game::Conditions::UNKNOWN103_OFFSET == 103);
  assert!(crate::native::client::game::Conditions::EDITING_STRATEGY_BOARD_OFFSET == 104);
  assert!(crate::native::client::game::Conditions::UNKNOWN105_OFFSET == 105);
  assert!(crate::native::client::game::Conditions::UNKNOWN106_OFFSET == 106);
  assert!(crate::native::client::game::Conditions::UNKNOWN107_OFFSET == 107);
  assert!(crate::native::client::game::Conditions::UNKNOWN108_OFFSET == 108);
  assert!(crate::native::client::game::Conditions::UNKNOWN109_OFFSET == 109);
  assert!(crate::native::client::game::Conditions::UNKNOWN110_OFFSET == 110);
  assert!(crate::native::client::game::Conditions::UNKNOWN111_OFFSET == 111);
  assert!(crate::native::client::game::Conditions::MOUNT_OR_ORNAMENT_TRANSITION_RESET_TIMER_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ContentInventoryContainer>() == 40);
  assert!(align_of::<crate::native::client::game::ContentInventoryContainer>() == 8);
  assert!(crate::native::client::game::ContentInventoryContainer::INVENTORY_CONTAINER_OFFSET == 0);
  assert!(crate::native::client::game::ContentInventoryContainer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ContentInventoryContainer::INVENTORY_TYPE_OFFSET == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ContentInventoryItem>() == 72);
  assert!(align_of::<crate::native::client::game::ContentInventoryItem>() == 8);
  assert!(crate::native::client::game::ContentInventoryItem::INVENTORY_ITEM_OFFSET == 0);
  assert!(crate::native::client::game::ContentInventoryItem::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ContentInventoryManager>() == 192);
  assert!(align_of::<crate::native::client::game::ContentInventoryManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ContentInventoryManager,
      inventory_providers
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ContentInventoryManager,
      wks_inventory_provider
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ContentInventoryProvider>() == 40);
  assert!(align_of::<crate::native::client::game::ContentInventoryProvider>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentInventoryProvider, virtual_table) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ContentInventoryProvider,
      item_id_inventory_item_mapping
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ContentInventoryProvider, slot_count) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ContentsReplayManager>() == 1864);
  assert!(align_of::<crate::native::client::game::ContentsReplayManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, game_build_revision) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, header) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, num_chapters) == 176);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, _chapters) == 180);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, content_title) == 952);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, local_content_id) == 1104);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ContentsReplayManager,
      character_recording_name
    ) == 1120
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, replay_title) == 1224);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, unk530) == 1328);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, fate_id) == 1452);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, zone_init_packet) == 1488);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, position_ms) == 1828);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, playback_speed) == 1836);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, level) == 1856);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, status) == 1858);
  assert!(core::mem::offset_of!(crate::native::client::game::ContentsReplayManager, playback_controls) == 1859);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::CurrencyManager>() == 48);
  assert!(align_of::<crate::native::client::game::CurrencyManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::CurrencyManager, special_item_bucket) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::CurrencyManager, item_bucket) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::CurrencyManager, content_item_bucket) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::DomanEnclaveManager>() == 168);
  assert!(align_of::<crate::native::client::game::DomanEnclaveManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::DomanEnclaveManager, is_loaded) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::DomanEnclaveManager,
      doma_story_progress_sheet_waiter
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::DomanEnclaveManager,
      doma_story_progress_sheet
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::game::DomanEnclaveManager, _milestones) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::DomanEnclaveManager, state) == 160);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::DutyActionManager>() == 160);
  assert!(align_of::<crate::native::client::game::DutyActionManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::DutyActionManager,
      pending_content_ex_action_row_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::DutyActionManager,
      current_content_ex_action_row_id
    ) == 1
  );
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, content_ex_action_sheet) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, row_reader) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, num_valid_slots) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, actions_present) == 25);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, _action_active) == 26);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, _action_id) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, _recast) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, _max_charges) == 152);
  assert!(core::mem::offset_of!(crate::native::client::game::DutyActionManager, _cur_charges) == 154);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::EventItemManager>() == 8);
  assert!(align_of::<crate::native::client::game::EventItemManager>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::FashionCheckManager>() == 168);
  assert!(align_of::<crate::native::client::game::FashionCheckManager>() == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, player_info) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, theme) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, equip_evaluations) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, high_score) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, preview) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, is_command_sent) == 160);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, is_info_requested) == 161);
  assert!(core::mem::offset_of!(crate::native::client::game::FashionCheckManager, is_custom_talk_active) == 162);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::GameMain>() == 16752);
  assert!(align_of::<crate::native::client::game::GameMain>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, _active_festivals) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, _queued_festivals) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, zone_shared_group_manager) == 608);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, pv_p_duel_manager) == 2824);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, job_gauge_manager) == 2856);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, contents_replay_manager) == 2976);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, emote_manager) == 16440);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::GameMain,
      current_content_finder_condition_row
    ) == 16624
  );
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, territory_transition_delay) == 16632);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, territory_transition_state) == 16636);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, connected_to_zone) == 16638);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, territory_load_state) == 16640);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, next_territory_type_id) == 16644);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, current_territory_type_id) == 16648);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, current_territory_intended_use_id) == 16652);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, current_territory_filter_key) == 16656);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::GameMain,
      current_content_finder_condition_id
    ) == 16660
  );
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, transition_territory_type_id) == 16664);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, transition_territory_filter_key) == 16668);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, current_map_id) == 16672);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, milisecond_counter) == 16688);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, runtime_seconds) == 16692);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, runtime_seconds_changed) == 16696);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, runtime) == 16700);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, current_territory_type_row) == 16704);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::GameMain,
      current_territory_intended_use_row
    ) == 16712
  );
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, next_territory_type_row) == 16720);
  assert!(core::mem::offset_of!(crate::native::client::game::GameMain, next_territory_intended_use_row) == 16728);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::GcArmyData>() == 3888);
  assert!(align_of::<crate::native::client::game::GcArmyData>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, _members) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, progress) == 704);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, current_expedition) == 706);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, bonus_physical) == 712);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, bonus_mental) == 714);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, bonus_tactical) == 716);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, mission_reward_experience) == 764);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, recruit_e_npc_resident_id) == 828);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, recruit_customize_data) == 952);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, recruit_member) == 1032);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyData, member_count) == 1216);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::GcArmyManager>() == 16);
  assert!(align_of::<crate::native::client::game::GcArmyManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyManager, data) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::GcArmyManager,
      last_mission_complete_notification_timestamp
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::GcArmyManager,
      last_training_complete_notification_timestamp
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::GcArmyMember>() == 88);
  assert!(align_of::<crate::native::client::game::GcArmyMember>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, face) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, e_npc_resident_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, race) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, sex) == 9);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, class_job) == 10);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, level) == 11);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, experience) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, flags) == 18);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, candidate_category) == 19);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, enlistment_timestamp) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, capture_tactics) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, active_trait) == 31);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, active_trait_cond) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, inactive_trait) == 34);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, inactive_trait_cond) == 35);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_main_hand) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_off_hand) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_head) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_body) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_hands) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_legs) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, glamour_feet) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_main_hand) == 68);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_off_hand) == 69);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_head) == 70);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_body) == 71);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_hands) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_legs) == 73);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain0_feet) == 74);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_main_hand) == 75);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_off_hand) == 76);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_head) == 77);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_body) == 78);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_hands) == 79);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_legs) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, stain1_feet) == 81);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, mastery_independent) == 82);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, mastery_offensive) == 83);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, mastery_defensive) == 84);
  assert!(core::mem::offset_of!(crate::native::client::game::GcArmyMember, mastery_balanced) == 85);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HWDManager>() == 104);
  assert!(align_of::<crate::native::client::game::HWDManager>() == 8);
  assert!(crate::native::client::game::HWDManager::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::HWDManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::HWDManager::DEVELOPMENT_LEVEL_OFFSET == 17);
  assert!(crate::native::client::game::HWDManager::TERRITORY_TYPE_ID_OFFSET == 18);
  assert!(crate::native::client::game::HWDManager::HWD_DEV_EVENT_HANDLER_OFFSET == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HotbarCooldownInfoBytes>() == 26);
  assert!(align_of::<crate::native::client::game::HotbarCooldownInfoBytes>() == 1);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::PRIMARY_ELAPSED_TIME_OFFSET == 0);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::PRIMARY_TOTAL_TIME_OFFSET == 4);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::ADDITIONAL_ELAPSED_TIME_OFFSET == 8);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::ADDITIONAL_TOTAL_TIME_OFFSET == 12);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::DISPLAY_TYPE_OFFSET == 16);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::CURRENT_MAX_CHARGES_OFFSET == 20);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::COOLDOWN_ACTIVE_OFFSET == 24);
  assert!(crate::native::client::game::HotbarCooldownInfoBytes::IS_GCD_OFFSET == 25);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HouseBuddy>() == 96);
  assert!(align_of::<crate::native::client::game::HouseBuddy>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, _name) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, new_max_rank) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, favorite_food_item_id) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, buddy_data) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, buddy_object_setup_state) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, buddy_object) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseBuddy, buddy_object_index) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HouseId>() == 8);
  assert!(align_of::<crate::native::client::game::HouseId>() == 8);
  assert!(crate::native::client::game::HouseId::ID_OFFSET == 0);
  assert!(crate::native::client::game::HouseId::UNIT_OFFSET == 0);
  assert!(crate::native::client::game::HouseId::UNK1_OFFSET == 1);
  assert!(crate::native::client::game::HouseId::DATA2_OFFSET == 2);
  assert!(crate::native::client::game::HouseId::TERRITORY_TYPE_ID_OFFSET == 4);
  assert!(crate::native::client::game::HouseId::WORLD_ID_OFFSET == 6);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HouseUnit>() == 1);
  assert!(align_of::<crate::native::client::game::HouseUnit>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::HouseUnit, value) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingFurniture>() == 48);
  assert!(align_of::<crate::native::client::game::HousingFurniture>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingFurniture, id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingFurniture, position) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingFurniture, rotation) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingFurniture, index) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingFurniture, stain) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingGuestBookData>() == 1968);
  assert!(align_of::<crate::native::client::game::HousingGuestBookData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk_callback_ptr) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, house_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, _greeting) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk_d0) == 208);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk_d4) == 212);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, likes) == 216);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk_dc) == 220);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, num_entries) == 221);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, current_page) == 224);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, num_entries_on_page) == 225);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, _entries) == 232);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk6e8) == 1768);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk6e9) == 1769);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk6ea) == 1770);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingGuestBookData, unk7ac) == 1964);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingManager>() == 232);
  assert!(align_of::<crate::native::client::game::HousingManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingManager, current_territory) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingManager, outdoor_territory) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingManager, indoor_territory) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingManager, workshop_territory) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingObjectManager>() == 4840);
  assert!(align_of::<crate::native::client::game::HousingObjectManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingObjectManager, data_map) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingObjectManager, object_array) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingTemporaryObject>() == 64);
  assert!(align_of::<crate::native::client::game::HousingTemporaryObject>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingTemporaryObject,
      housing_event_listener
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::HousingTemporaryObject, data) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingTemporaryObject, inventory_item) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingTerritory>() == 8);
  assert!(align_of::<crate::native::client::game::HousingTerritory>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingTerritory, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingWorkshopAirshipData>() == 10488);
  assert!(align_of::<crate::native::client::game::HousingWorkshopAirshipData>() == 1);
  assert!(crate::native::client::game::HousingWorkshopAirshipData::_DATA_OFFSET == 0);
  assert!(crate::native::client::game::HousingWorkshopAirshipData::ACTIVE_AIRSHIP_ID_OFFSET == 1904);
  assert!(crate::native::client::game::HousingWorkshopAirshipData::AIRSHIP_COUNT_OFFSET == 1905);
  assert!(crate::native::client::game::HousingWorkshopAirshipData::_AIRSHIP_LOGS_OFFSET == 1912);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingWorkshopAirshipGathered>() == 56);
  assert!(align_of::<crate::native::client::game::HousingWorkshopAirshipGathered>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipGathered, exp_gained) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      item_id_primary
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      item_id_additional
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      item_count_primary
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      item_count_additional
    ) == 22
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      unk1_primary
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      unk1_additional
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      unk2_primary
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      unk2_additional
    ) == 36
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      unk3_primary
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      unk3_additional
    ) == 44
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      airship_item_valid_primary
    ) == 50
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipGathered,
      airship_item_valid_additional
    ) == 51
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingWorkshopAirshipSubData>() == 448);
  assert!(align_of::<crate::native::client::game::HousingWorkshopAirshipSubData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipSubData,
      register_time
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, rank_id) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, return_time) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, current_exp) == 20);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipSubData,
      next_level_exp
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, hull_id) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, stern_id) == 34);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, bow_id) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, bridge_id) == 38);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, surveillance) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, retrieval) == 42);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, speed) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, range) == 46);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, favor) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, _name) == 55);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopAirshipSubData,
      _gathered_data
    ) == 84
  );
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopAirshipSubData, log) == 416);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingWorkshopSubmarineGathered>() == 56);
  assert!(align_of::<crate::native::client::game::HousingWorkshopSubmarineGathered>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmarineGathered, point) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      point_rating
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      unlocked_point
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      first_exploration
    ) == 3
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      additional_submarine_unlocked
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      double_dip
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      unknown_ushort
    ) == 6
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      favor_line
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      exp_gained
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      item_id_primary
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      item_id_additional
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      item_count_primary
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      item_count_additional
    ) == 26
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      item_hq_primary
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      item_hq_additional
    ) == 29
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      unknown_primary
    ) == 30
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      unknown_additional
    ) == 31
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      survey_line_primary
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      survey_line_additional
    ) == 36
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      yield_line_primary
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      yield_line_additional
    ) == 44
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      discovered_line_primary
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmarineGathered,
      discovered_line_additional
    ) == 52
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingWorkshopSubmersibleData>() == 36672);
  assert!(align_of::<crate::native::client::game::HousingWorkshopSubmersibleData>() == 1);
  assert!(crate::native::client::game::HousingWorkshopSubmersibleData::_DATA_OFFSET == 0);
  assert!(crate::native::client::game::HousingWorkshopSubmersibleData::_DATA_POINTERS_OFFSET == 35968);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::HousingWorkshopSubmersibleSubData>() == 8992);
  assert!(align_of::<crate::native::client::game::HousingWorkshopSubmersibleSubData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, parent) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, rank_id) == 14);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      register_time
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      return_time
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      current_exp
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      next_level_exp
    ) == 28
  );
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, _name) == 34);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, hull_id) == 58);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, stern_id) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, bow_id) == 62);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      bridge_id
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      _current_exploration_points
    ) == 66
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      surveillance_base
    ) == 74
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      retrieval_base
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      speed_base
    ) == 78
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      range_base
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      favor_base
    ) == 82
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      surveillance_bonus
    ) == 84
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      retrieval_bonus
    ) == 86
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      speed_bonus
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      range_bonus
    ) == 90
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      favor_bonus
    ) == 92
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      submarine_rating
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      log_speed
    ) == 98
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::HousingWorkshopSubmersibleSubData,
      _gathered_data
    ) == 100
  );
  assert!(core::mem::offset_of!(crate::native::client::game::HousingWorkshopSubmersibleSubData, _logs) == 432);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::InventoryContainer>() == 32);
  assert!(align_of::<crate::native::client::game::InventoryContainer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryContainer, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryContainer, items) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryContainer, type_) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryContainer, size) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryContainer, is_loaded) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::InventoryItem>() == 72);
  assert!(align_of::<crate::native::client::game::InventoryItem>() == 8);
  assert!(crate::native::client::game::InventoryItem::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::InventoryItem::CONTAINER_OFFSET == 8);
  assert!(crate::native::client::game::InventoryItem::SLOT_OFFSET == 12);
  assert!(crate::native::client::game::InventoryItem::IS_SYMBOLIC_OFFSET == 14);
  assert!(crate::native::client::game::InventoryItem::ITEM_ID_OFFSET == 16);
  assert!(crate::native::client::game::InventoryItem::LINKED_ITEM_SLOT_OFFSET == 16);
  assert!(crate::native::client::game::InventoryItem::LINKED_INVENTORY_TYPE_OFFSET == 18);
  assert!(crate::native::client::game::InventoryItem::QUANTITY_OFFSET == 20);
  assert!(crate::native::client::game::InventoryItem::SPIRITBOND_OR_COLLECTABILITY_OFFSET == 24);
  assert!(crate::native::client::game::InventoryItem::CONDITION_OFFSET == 26);
  assert!(crate::native::client::game::InventoryItem::FLAGS_OFFSET == 28);
  assert!(crate::native::client::game::InventoryItem::CRAFTER_CONTENT_ID_OFFSET == 32);
  assert!(crate::native::client::game::InventoryItem::_MATERIA_OFFSET == 40);
  assert!(crate::native::client::game::InventoryItem::_MATERIA_GRADES_OFFSET == 50);
  assert!(crate::native::client::game::InventoryItem::_STAINS_OFFSET == 55);
  assert!(crate::native::client::game::InventoryItem::GLAMOUR_ID_OFFSET == 60);
  assert!(crate::native::client::game::InventoryItem::EVENT_ID_OFFSET == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::InventoryItemRef>() == 16);
  assert!(align_of::<crate::native::client::game::InventoryItemRef>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryItemRef, container) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryItemRef, slot) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryItemRef, item_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::InventoryItemRef, quantity) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::InventoryManager>() == 14128);
  assert!(align_of::<crate::native::client::game::InventoryManager>() == 8);
  assert!(crate::native::client::game::InventoryManager::_PENDING_OPERATIONS_OFFSET == 0);
  assert!(crate::native::client::game::InventoryManager::NEXT_CONTEXT_ID_OFFSET == 7680);
  assert!(crate::native::client::game::InventoryManager::INVENTORIES_OFFSET == 7688);
  assert!(crate::native::client::game::InventoryManager::EQUIPPED_ITEMS_INVENTORY_TYPE_OFFSET == 7696);
  assert!(crate::native::client::game::InventoryManager::ITEM_LEVEL_INVENTORY_TYPE_OFFSET == 7696);
  assert!(crate::native::client::game::InventoryManager::_TRADE_ITEMS_LOCAL_OFFSET == 7704);
  assert!(crate::native::client::game::InventoryManager::_TRADE_ITEMS_REMOTE_OFFSET == 8136);
  assert!(crate::native::client::game::InventoryManager::TRADE_UNK2178_OFFSET == 8568);
  assert!(crate::native::client::game::InventoryManager::TRADE_LOCAL_STATE_OFFSET == 8572);
  assert!(crate::native::client::game::InventoryManager::TRADE_REMOTE_STATE_OFFSET == 8576);
  assert!(crate::native::client::game::InventoryManager::_TRADE_PARTNER_NAME_OFFSET == 8580);
  assert!(crate::native::client::game::InventoryManager::TRADE_PARTNER_ENTITY_ID_OFFSET == 8612);
  assert!(crate::native::client::game::InventoryManager::TRADE_LOCKED_IN_OFFSET == 8616);
  assert!(crate::native::client::game::InventoryManager::TRADE_WARN_IF_MOVED_TOO_FAR_OFFSET == 8617);
  assert!(crate::native::client::game::InventoryManager::TRADE_IS_SYNC_PENDING_OFFSET == 8619);
  assert!(crate::native::client::game::InventoryManager::_RETAINER_MARKET_PRICES_OFFSET == 8632);
  assert!(crate::native::client::game::InventoryManager::GEARSET_PORTRAIT_DATA_OFFSET == 9216);
  assert!(crate::native::client::game::InventoryManager::GEARSET_REPLACE_ITEM_SELECT_YES_NO_ADDON_ID_OFFSET == 9272);
  assert!(crate::native::client::game::InventoryManager::GEARSET_ID_OFFSET == 9280);
  assert!(crate::native::client::game::InventoryManager::UNK_INVENTORY_ITEM0_OFFSET == 13856);
  assert!(crate::native::client::game::InventoryManager::UNK_INVENTORY_ITEM1_OFFSET == 13928);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::JobGaugeManager>() == 96);
  assert!(align_of::<crate::native::client::game::JobGaugeManager>() == 8);
  assert!(crate::native::client::game::JobGaugeManager::CURRENT_GAUGE_OFFSET == 0);
  assert!(crate::native::client::game::JobGaugeManager::ASTROLOGIAN_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::BARD_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::BEASTMASTER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::BLACK_MAGE_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::DANCER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::DARK_KNIGHT_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::DRAGOON_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::EMPTY_GAUGE_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::GUNBREAKER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::MACHINIST_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::MONK_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::NINJA_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::PALADIN_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::PICTOMANCER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::REAPER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::RED_MAGE_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::SAGE_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::SAMURAI_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::SCHOLAR_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::SUMMONER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::VIPER_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::WARRIOR_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::WHITE_MAGE_OFFSET == 8);
  assert!(crate::native::client::game::JobGaugeManager::CLASS_JOB_ID_OFFSET == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::LobbyCamera>() == 800);
  assert!(align_of::<crate::native::client::game::LobbyCamera>() == 8);
  assert!(crate::native::client::game::LobbyCamera::CAMERA_OFFSET == 0);
  assert!(crate::native::client::game::LobbyCamera::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::LobbyCamera::LOBBY_EXCEL_SHEET_OFFSET == 776);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::LowCutCamera>() == 864);
  assert!(align_of::<crate::native::client::game::LowCutCamera>() == 8);
  assert!(crate::native::client::game::LowCutCamera::CAMERA_BASE_OFFSET == 0);
  assert!(crate::native::client::game::LowCutCamera::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::MapDiscoveryManager>() == 4132);
  assert!(align_of::<crate::native::client::game::MapDiscoveryManager>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::MapDiscoveryManager,
      _maps_with_up_to16_regions
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::MapDiscoveryManager,
      _maps_with_up_to32_regions
    ) == 2592
  );
  assert!(core::mem::offset_of!(crate::native::client::game::MapDiscoveryManager, report_cooldown) == 4128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::MirageManager>() == 6280);
  assert!(align_of::<crate::native::client::game::MirageManager>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, is_applying_glamour_plate) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, _prism_box_item_ids) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, _prism_box_stain0_ids) == 3204);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, _prism_box_stain1_ids) == 4004);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, prism_box_requested) == 4804);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, prism_box_loaded) == 4805);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, _glamour_plates) == 4808);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, glamour_plates_requested) == 6248);
  assert!(core::mem::offset_of!(crate::native::client::game::MirageManager, glamour_plates_loaded) == 6249);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::MonsterNoteManager>() == 1120);
  assert!(align_of::<crate::native::client::game::MonsterNoteManager>() == 1);
  assert!(crate::native::client::game::MonsterNoteManager::_RANK_DATA_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::MonsterNoteRankInfo>() == 64);
  assert!(align_of::<crate::native::client::game::MonsterNoteRankInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::MonsterNoteRankInfo, _rank_data) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::MonsterNoteRankInfo, flags) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::MonsterNoteRankInfo, rank) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::MonsterNoteRankInfo, unknown2) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::MonsterNoteRankInfo, index) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::MonsterNoteRankInfo, unknown3) == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::NameCache>() == 29620);
  assert!(align_of::<crate::native::client::game::NameCache>() == 4);
  assert!(crate::native::client::game::NameCache::_ENTITY_CACHE_OFFSET == 0);
  assert!(crate::native::client::game::NameCache::NEXT_ENTITY_CACHE_INDEX_OFFSET == 15200);
  assert!(crate::native::client::game::NameCache::_CONTENT_ID_CACHE_OFFSET == 15208);
  assert!(crate::native::client::game::NameCache::NEXT_CONTENT_ID_CACHE_INDEX_OFFSET == 29608);
  assert!(crate::native::client::game::NameCache::IS_REQUESTING_NAME_OFFSET == 29612);
  assert!(crate::native::client::game::NameCache::REQUEST_TIMEOUT_TIMER_OFFSET == 29616);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::NpcYellBalloon>() == 136);
  assert!(align_of::<crate::native::client::game::NpcYellBalloon>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, text) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, character) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, play_timer) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, delay_time) == 116);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, state) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, close_type) == 124);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, parent_bone) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::NpcYellBalloon, flags) == 129);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::OrchestrionManager>() == 56);
  assert!(align_of::<crate::native::client::game::OrchestrionManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, track_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, unk2) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, is_executing_command) == 3);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, unk_track_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, unk8_flags) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, mode) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, sound_data) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, unk_mode) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, play_mode) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, excel_sheet_waiter) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionManager, _playlist) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::OrchestrionSampleState>() == 24);
  assert!(align_of::<crate::native::client::game::OrchestrionSampleState>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionSampleState, position) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::OrchestrionSampleState, track_id) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::PlotDetail>() == 16);
  assert!(align_of::<crate::native::client::game::PlotDetail>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::PlotDetail, state) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::PlotDetail, size) == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::PlotDetail, is_open) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::PlotDetail, unk03) == 3);
  assert!(core::mem::offset_of!(crate::native::client::game::PlotDetail, owner_type) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::PvPDuelManager>() == 32);
  assert!(align_of::<crate::native::client::game::PvPDuelManager>() == 8);
  assert!(crate::native::client::game::PvPDuelManager::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::PvPDuelManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::PvPDuelManager::ENEMY_ENTITY_ID_OFFSET == 16);
  assert!(crate::native::client::game::PvPDuelManager::ADDON_ID_OFFSET == 20);
  assert!(crate::native::client::game::PvPDuelManager::FLAGS_OFFSET == 24);
};
