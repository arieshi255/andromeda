use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::CharaCardPacketBytes>() == 490);
  assert!(align_of::<crate::native::client::game::network::CharaCardPacketBytes>() == 1);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::FREE_COMPANY_CREST_DATA_OFFSET == 0);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::ACCOUNT_ID_OFFSET == 8);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::CONTENT_ID_OFFSET == 16);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::ENTITY_ID_OFFSET == 24);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::SOME_STATE_OFFSET == 28);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::WORLD_ID_OFFSET == 32);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::LEVEL_OFFSET == 34);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::CLASS_JOB_ID_OFFSET == 36);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::SEX_OFFSET == 37);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::GRAND_COMPANY_OFFSET == 38);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::GC_RANK_OFFSET == 39);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::CHARA_CARD_DATA_OFFSET == 40);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::TIMESTAMP_OFFSET == 228);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::_SEARCH_COMMENT_OFFSET == 232);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::_NAME_OFFSET == 425);
  assert!(crate::native::client::game::network::CharaCardPacketBytes::_FREE_COMPANY_OFFSET == 457);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::CommonSpawnData>() == 632);
  assert!(align_of::<crate::native::client::game::network::CommonSpawnData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, target_id) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      free_company_crest_data
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      mainhand_weapon_model
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      offhand_weapon_model
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, craft_tool_model) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, combat_tagger_id) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, base_id) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, name_id) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, layout_id) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, object_type) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, event_id) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, owner_id) == 68);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, tether_target_id) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, max_health_points) == 76);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, health_points) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, display_flags) == 84);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, fate_id) == 88);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      max_resource_points
    ) == 90
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, resource_points) == 92);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, behavior) == 94);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, model_chara) == 96);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, rotation) == 98);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, mount_id) == 100);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, companion_id) == 102);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, follow_mount_id) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, ornament_id) == 106);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, tether_id) == 108);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, spawn_index) == 110);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, character_mode) == 111);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, mode_param) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, object_kind) == 113);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, sub_kind) == 114);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, voice_id) == 115);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      free_company_crest_bitfield
    ) == 116
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, battalion) == 117);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, level) == 118);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, class_job_id) == 119);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, event_state) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, is_hidden) == 121);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, combat_tag_type) == 122);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, buddy_equip_head) == 123);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, buddy_equip_chest) == 124);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, buddy_equip_feet) == 125);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, buddy_stain) == 126);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      status_loop_vfx_id
    ) == 127
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, foray_rank) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, foray_element) == 129);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, model_scale_id) == 130);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, model_state) == 131);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      model_attribute_flags
    ) == 132
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, animation_state) == 133);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, _status_effects) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, position) == 496);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::CommonSpawnData,
      _equipment_model_ids
    ) == 508
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, _model_stain2_ids) == 548);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, _glasses_ids) == 558);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, _name) == 562);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, customize_data) == 594);
  assert!(core::mem::offset_of!(crate::native::client::game::network::CommonSpawnData, _free_company_tag) == 620);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::ContentsFinderNotificationPacket>() == 40);
  assert!(align_of::<crate::native::client::game::network::ContentsFinderNotificationPacket>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ContentsFinderNotificationPacket,
      queue_state
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ContentsFinderNotificationPacket,
      content_finder_condition_id
    ) == 28
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::CrossRealmListingSegmentPacket>() == 1616);
  assert!(align_of::<crate::native::client::game::network::CrossRealmListingSegmentPacket>() == 4);
  assert!(crate::native::client::game::network::CrossRealmListingSegmentPacket::UNK10_OFFSET == 0);
  assert!(crate::native::client::game::network::CrossRealmListingSegmentPacket::SEGMENT_INDEX_OFFSET == 12);
  assert!(crate::native::client::game::network::CrossRealmListingSegmentPacket::_ENTRIES_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::FateRewardPacket>() == 72);
  assert!(align_of::<crate::native::client::game::network::FateRewardPacket>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, experience) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, bonus_experience) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, gil_amount) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, gc_seals_amount) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, item_id) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::FateRewardPacket,
      fate_token_type_amount
    ) == 20
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, fate_id) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, item_amount) == 26);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::FateRewardPacket,
      fate_token_type_id
    ) == 28
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, flags) == 29);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, medal) == 30);
  assert!(core::mem::offset_of!(crate::native::client::game::network::FateRewardPacket, _item_rewards) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::GearsetDrawDataPacketBytes>() == 70);
  assert!(align_of::<crate::native::client::game::network::GearsetDrawDataPacketBytes>() == 1);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::MAINHAND_WEAPON_DATA_OFFSET == 0);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::OFFHAND_WEAPON_DATA_OFFSET == 8);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::CREST_BIT_FIELD_OFFSET == 16);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::JOB_ID_OFFSET == 17);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::UNK12_OFFSET == 18);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::UNK13_OFFSET == 19);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::_EQUIPMENT_MODEL_IDS_OFFSET == 20);
  assert!(crate::native::client::game::network::GearsetDrawDataPacketBytes::_EQUIPMENT_SECONDARY_DYES_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::HousingPortalPacketBytes>() == 2412);
  assert!(align_of::<crate::native::client::game::network::HousingPortalPacketBytes>() == 1);
  assert!(crate::native::client::game::network::HousingPortalPacketBytes::HOUSE_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::HousingPortalPacketBytes::_HOUSE_INFO_ENTRIES_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::HousingSignboardPacket>() == 280);
  assert!(align_of::<crate::native::client::game::network::HousingSignboardPacket>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::HousingSignboardPacket, house_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::HousingSignboardPacket, is_open) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::network::HousingSignboardPacket, size) == 21);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::HousingSignboardPacket,
      estate_type
    ) == 22
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::HousingSignboardPacket, _name) == 23);
  assert!(core::mem::offset_of!(crate::native::client::game::network::HousingSignboardPacket, _greeting) == 46);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::HousingSignboardPacket,
      _owner_name
    ) == 239
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::HousingSignboardPacket, _fc_tag) == 270);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::HousingSignboardPacket,
      _house_appeals
    ) == 277
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::InventoryItemCurrencyPacket>() == 20);
  assert!(align_of::<crate::native::client::game::network::InventoryItemCurrencyPacket>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemCurrencyPacket,
      context_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemCurrencyPacket,
      inventory_type
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::InventoryItemCurrencyPacket, slot) == 6);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemCurrencyPacket,
      quantity
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemCurrencyPacket,
      item_id
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::InventoryItemPacketBytes>() == 61);
  assert!(align_of::<crate::native::client::game::network::InventoryItemPacketBytes>() == 1);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::CONTEXT_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::INVENTORY_TYPE_OFFSET == 8);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::SLOT_OFFSET == 10);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::QUANTITY_OFFSET == 12);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::ITEM_ID_OFFSET == 16);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::CRAFTER_CONTENT_ID_OFFSET == 24);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::ITEM_FLAGS_OFFSET == 32);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::CONDITION_OFFSET == 34);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::SPIRITBOND_OR_COLLECTABILITY_OFFSET == 36);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::GLAMOUR_ID_OFFSET == 40);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::_MATERIA_OFFSET == 44);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::_MATERIA_GRADES_OFFSET == 54);
  assert!(crate::native::client::game::network::InventoryItemPacketBytes::_STAINS_OFFSET == 59);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::InventoryItemSymbolicPacket>() == 16);
  assert!(align_of::<crate::native::client::game::network::InventoryItemSymbolicPacket>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemSymbolicPacket,
      context_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemSymbolicPacket,
      inventory_type
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::InventoryItemSymbolicPacket, slot) == 6);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemSymbolicPacket,
      quantity
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemSymbolicPacket,
      target_inventory_type
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::InventoryItemSymbolicPacket,
      target_slot
    ) == 14
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::MapEffectPacket>() == 16);
  assert!(align_of::<crate::native::client::game::network::MapEffectPacket>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::MapEffectPacket, event_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::MapEffectPacket, state) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::MapEffectPacket, timeline_index) == 6);
  assert!(core::mem::offset_of!(crate::native::client::game::network::MapEffectPacket, index) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::PrepareZoningPacket>() == 16);
  assert!(align_of::<crate::native::client::game::network::PrepareZoningPacket>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::PrepareZoningPacket,
      log_message_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::PrepareZoningPacket,
      territory_type_id
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::PrepareZoningPacket, vfx_id) == 6);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::PrepareZoningPacket,
      loading_screen_vfx_id
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::PrepareZoningPacket, warp_type) == 10);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::PrepareZoningPacket,
      hide_character
    ) == 11
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::PrepareZoningPacket,
      fade_out_delay
    ) == 12
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::PrepareZoningPacket, flags) == 13);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::QueueInfoStatePacket>() == 20);
  assert!(align_of::<crate::native::client::game::network::QueueInfoStatePacket>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueInfoStatePacket, queue_state) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueInfoStatePacket, info_state) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::QueueUpdatePacket>() == 40);
  assert!(align_of::<crate::native::client::game::network::QueueUpdatePacket>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueUpdatePacket, queue_state) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueUpdatePacket, class_job_id) == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueUpdatePacket, language_flags) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueUpdatePacket, flags) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueUpdatePacket, roulette_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::network::QueueUpdatePacket, began_queue) == 19);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::QueueUpdatePacket,
      _content_finder_conditions
    ) == 20
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::ServerIpcSegmentHeader>() == 16);
  assert!(align_of::<crate::native::client::game::network::ServerIpcSegmentHeader>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ServerIpcSegmentHeader, magic) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ServerIpcSegmentHeader, op_code) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ServerIpcSegmentHeader, server_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ServerIpcSegmentHeader, timestamp) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::SpawnNpcPacket>() == 656);
  assert!(align_of::<crate::native::client::game::network::SpawnNpcPacket>() == 8);
  assert!(crate::native::client::game::network::SpawnNpcPacket::GIMMICK_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::SpawnNpcPacket::EVENT_NPC_INSTANCE_ID_OFFSET == 4);
  assert!(crate::native::client::game::network::SpawnNpcPacket::CHARACTER_DATA_FLAGS_OFFSET == 8);
  assert!(crate::native::client::game::network::SpawnNpcPacket::CHARACTER_DATA_ICON_OFFSET == 9);
  assert!(crate::native::client::game::network::SpawnNpcPacket::UNK_A_OFFSET == 10);
  assert!(crate::native::client::game::network::SpawnNpcPacket::MAX_LINKS_OFFSET == 11);
  assert!(crate::native::client::game::network::SpawnNpcPacket::LINK_FAMILY_OFFSET == 12);
  assert!(crate::native::client::game::network::SpawnNpcPacket::LINK_RANGE_OFFSET == 13);
  assert!(crate::native::client::game::network::SpawnNpcPacket::UNK_E_OFFSET == 14);
  assert!(crate::native::client::game::network::SpawnNpcPacket::UNK_F_OFFSET == 15);
  assert!(crate::native::client::game::network::SpawnNpcPacket::COMMON_OFFSET == 16);
  assert!(crate::native::client::game::network::SpawnNpcPacket::UNK288_OFFSET == 648);
  assert!(crate::native::client::game::network::SpawnNpcPacket::UNK289_OFFSET == 649);
  assert!(crate::native::client::game::network::SpawnNpcPacket::UNK28A_OFFSET == 650);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::SpawnObjectPacket>() == 64);
  assert!(align_of::<crate::native::client::game::network::SpawnObjectPacket>() == 4);
  assert!(crate::native::client::game::network::SpawnObjectPacket::OBJECT_INDEX_OFFSET == 0);
  assert!(crate::native::client::game::network::SpawnObjectPacket::OBJECT_KIND_OFFSET == 1);
  assert!(crate::native::client::game::network::SpawnObjectPacket::IS_TARGETABLE_OFFSET == 2);
  assert!(crate::native::client::game::network::SpawnObjectPacket::TARGETABLE_STATUS_OFFSET == 2);
  assert!(crate::native::client::game::network::SpawnObjectPacket::IS_HIDDEN_OFFSET == 3);
  assert!(crate::native::client::game::network::SpawnObjectPacket::VISIBILITY_OFFSET == 3);
  assert!(crate::native::client::game::network::SpawnObjectPacket::BASE_ID_OFFSET == 4);
  assert!(crate::native::client::game::network::SpawnObjectPacket::ENTITY_ID_OFFSET == 8);
  assert!(crate::native::client::game::network::SpawnObjectPacket::LAYOUT_ID_OFFSET == 12);
  assert!(crate::native::client::game::network::SpawnObjectPacket::EVENT_ID_OFFSET == 16);
  assert!(crate::native::client::game::network::SpawnObjectPacket::OWNER_ID_OFFSET == 20);
  assert!(crate::native::client::game::network::SpawnObjectPacket::GIMMICK_ID_OFFSET == 24);
  assert!(crate::native::client::game::network::SpawnObjectPacket::RADIUS_OFFSET == 28);
  assert!(crate::native::client::game::network::SpawnObjectPacket::ROTATION_OFFSET == 34);
  assert!(crate::native::client::game::network::SpawnObjectPacket::FATE_ID_OFFSET == 36);
  assert!(crate::native::client::game::network::SpawnObjectPacket::EVENT_STATE_OFFSET == 38);
  assert!(crate::native::client::game::network::SpawnObjectPacket::ARG1_OFFSET == 44);
  assert!(crate::native::client::game::network::SpawnObjectPacket::ARG2_OFFSET == 48);
  assert!(crate::native::client::game::network::SpawnObjectPacket::POSITION_X_OFFSET == 52);
  assert!(crate::native::client::game::network::SpawnObjectPacket::POSITION_Y_OFFSET == 56);
  assert!(crate::native::client::game::network::SpawnObjectPacket::POSITION_Z_OFFSET == 60);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::SpawnPlayerPacket>() == 664);
  assert!(align_of::<crate::native::client::game::network::SpawnPlayerPacket>() == 8);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::ACCOUNT_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::CONTENT_ID_OFFSET == 8);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::TITLE_ID_OFFSET == 16);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::TIMELINE_BASE_OVERRIDE_OFFSET == 18);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::CURRENT_WORLD_ID_OFFSET == 20);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::HOME_WORLD_ID_OFFSET == 22);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::GM_RANK_OFFSET == 24);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::UNK19_OFFSET == 25);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::ONLINE_STATUS_OFFSET == 27);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::POSE_OFFSET == 28);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::UNK1D_OFFSET == 29);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::UNK1F_OFFSET == 31);
  assert!(crate::native::client::game::network::SpawnPlayerPacket::COMMON_OFFSET == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::SpawnTreasurePacket>() == 112);
  assert!(align_of::<crate::native::client::game::network::SpawnTreasurePacket>() == 4);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::BASE_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::ENTITY_ID_OFFSET == 4);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::LAYOUT_ID_OFFSET == 8);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::ROTATION_OFFSET == 12);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::OBJECT_INDEX_OFFSET == 14);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::ITEM_COUNT_OFFSET == 15);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::EVENT_STATE_OFFSET == 16);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::COFFER_KIND_OFFSET == 17);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::IS_HIDDEN_OFFSET == 18);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::VISIBILITY_OFFSET == 18);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::COUNTDOWN_TIME_OFFSET == 20);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::COUNTDOWN_START_TIME_OFFSET == 24);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::CLAIM_TIME_OFFSET == 28);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::EVENT_ID_OFFSET == 32);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::EXPORTED_SG_ROW_ID_OFFSET == 36);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::NOT_TARGETABLE_OFFSET == 40);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::TARGETABLE_STATUS_OFFSET == 40);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::POSITION_X_OFFSET == 42);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::POSITION_Y_OFFSET == 44);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::POSITION_Z_OFFSET == 46);
  assert!(crate::native::client::game::network::SpawnTreasurePacket::_LOOTABLE_ITEM_IDS_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::SpectatorListPacket>() == 36);
  assert!(align_of::<crate::native::client::game::network::SpectatorListPacket>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::SpectatorListPacket,
      _spectator_ids
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::SpectatorListPacket, flag) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::TofuConfirmationPacketBytes>() == 9);
  assert!(align_of::<crate::native::client::game::network::TofuConfirmationPacketBytes>() == 1);
  assert!(crate::native::client::game::network::TofuConfirmationPacketBytes::RECEIVER_CONTENT_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::TofuConfirmationPacketBytes::BOARD_INDEX_IN_FOLDER_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::TofuRealTimeUpdatePacket>() == 64);
  assert!(align_of::<crate::native::client::game::network::TofuRealTimeUpdatePacket>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::TofuRealTimeUpdatePacket, checksum) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::TofuRealTimeUpdatePacket, unk8) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::network::TofuRealTimeUpdatePacket, unk_c) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::network::TofuRealTimeUpdatePacket, unk10) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::network::TofuRealTimeUpdatePacket, unk11) == 17);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::TofuStartSharingPacketBytes>() == 1178);
  assert!(align_of::<crate::native::client::game::network::TofuStartSharingPacketBytes>() == 1);
  assert!(crate::native::client::game::network::TofuStartSharingPacketBytes::SENDER_CONTENT_ID_OFFSET == 0);
  assert!(crate::native::client::game::network::TofuStartSharingPacketBytes::CHECKSUM_OFFSET == 8);
  assert!(crate::native::client::game::network::TofuStartSharingPacketBytes::BOARD_CONTENT_OFFSET == 16);
  assert!(crate::native::client::game::network::TofuStartSharingPacketBytes::_FOLDER_NAME_OFFSET == 1056);
  assert!(crate::native::client::game::network::TofuStartSharingPacketBytes::_BOARD_NAME_OFFSET == 1116);
  assert!(
    crate::native::client::game::network::TofuStartSharingPacketBytes::BOARD_INDEX_IN_SHARED_FOLDER_OFFSET == 1176
  );
  assert!(
    crate::native::client::game::network::TofuStartSharingPacketBytes::TOTAL_BOARDS_IN_SHARED_FOLDER_OFFSET == 1177
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::TofuStopSharingPacket>() == 16);
  assert!(align_of::<crate::native::client::game::network::TofuStopSharingPacket>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::ZoneInitPacket>() == 136);
  assert!(align_of::<crate::native::client::game::network::ZoneInitPacket>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, server_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, territory_type_id) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, instance) == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      content_finder_condition_id
    ) == 6
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      transition_territory_filter_key
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, pop_range_id) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, weather_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, flags) == 18);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      unk_input_timer_flags
    ) == 21
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      ranked_crystalline_conflict_hosting_data_center_id
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      is_limited_time_bonus_active
    ) == 36
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, _game_festival_ids) == 38);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      _game_festival_phases
    ) == 54
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, _ui_festival_ids) == 70);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      _ui_festival_phases
    ) == 86
  );
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, position_x) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, position_y) == 108);
  assert!(core::mem::offset_of!(crate::native::client::game::network::ZoneInitPacket, position_z) == 112);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      _content_roulette_role_bonuses
    ) == 116
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::ZoneInitPacket,
      _penalty_timestamps
    ) == 128
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::common_spawn_data_members::StatusEffect>() == 12);
  assert!(align_of::<crate::native::client::game::network::common_spawn_data_members::StatusEffect>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::common_spawn_data_members::StatusEffect,
      status_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::common_spawn_data_members::StatusEffect,
      param
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::common_spawn_data_members::StatusEffect,
      remaining_time
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::common_spawn_data_members::StatusEffect,
      source_object_id
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing>() ==
      400
  );
  assert!(
    align_of::<crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      listing_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      account_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      content_id
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      category
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      duty
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      duty_type
    ) == 34
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      world_id
    ) == 46
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      objective
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      beginners_welcome
    ) == 57
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      completion_status
    ) == 58
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      duty_finder_settings
    ) == 59
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      loot_rule
    ) == 60
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      last_patch_hotfix_timestamp
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      time_left
    ) == 68
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      avg_item_lv
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      home_world_id
    ) == 78
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      current_world_id
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      client_language
    ) == 82
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      total_slots
    ) == 83
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      slots_filled
    ) == 84
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      join_condition_flags
    ) == 86
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      is_alliance
    ) == 87
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      number_of_parties
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      _slot_flags
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      _jobs_present
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      _name
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::cross_realm_listing_segment_packet_members::CrossRealmListing,
      _description
    ) == 200
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::fate_reward_packet_members::ItemReward>() == 8);
  assert!(align_of::<crate::native::client::game::network::fate_reward_packet_members::ItemReward>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::fate_reward_packet_members::ItemReward,
      item_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::fate_reward_packet_members::ItemReward,
      amount
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry>() == 40);
  assert!(align_of::<crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry,
      house_price
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry,
      info_flags
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry,
      _house_appeals
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry,
      _owner_name
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::Aetheryte>() == 432);
  assert!(align_of::<crate::native::client::game::object::Aetheryte>() == 8);
  assert!(crate::native::client::game::object::Aetheryte::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::Aetheryte::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::Aetheryte::AETHERYTE_EVENT_HANDLER_OFFSET == 416);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::AreaObject>() == 448);
  assert!(align_of::<crate::native::client::game::object::AreaObject>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::ClientObjectManager>() == 4000);
  assert!(align_of::<crate::native::client::game::object::ClientObjectManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::ClientObjectManager,
      battle_chara_memory
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::ClientObjectManager,
      battle_chara_size
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::object::ClientObjectManager, _battle_charas) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::EventObject>() == 448);
  assert!(align_of::<crate::native::client::game::object::EventObject>() == 8);
  assert!(crate::native::client::game::object::EventObject::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::EventObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::EventObject::E_OBJ_ROW_PTR_OFFSET == 416);
  assert!(crate::native::client::game::object::EventObject::EXPORTED_SG_ROW_PTR_OFFSET == 424);
  assert!(crate::native::client::game::object::EventObject::SHARED_TIMELINE_STATE_OFFSET == 434);
  assert!(crate::native::client::game::object::EventObject::ARG_OFFSET == 436);
  assert!(crate::native::client::game::object::EventObject::FLAGS_OFFSET == 440);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::EventObjectManager>() == 336);
  assert!(align_of::<crate::native::client::game::object::EventObjectManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::EventObjectManager,
      event_object_memory
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::EventObjectManager,
      event_object_size
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::object::EventObjectManager, _event_objects) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::GameObject>() == 416);
  assert!(align_of::<crate::native::client::game::object::GameObject>() == 8);
  assert!(crate::native::client::game::object::GameObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::GameObject::DEFAULT_POSITION_OFFSET == 16);
  assert!(crate::native::client::game::object::GameObject::DEFAULT_ROTATION_OFFSET == 32);
  assert!(crate::native::client::game::object::GameObject::_NAME_OFFSET == 48);
  assert!(crate::native::client::game::object::GameObject::EVENT_STATE_OFFSET == 112);
  assert!(crate::native::client::game::object::GameObject::ENTITY_ID_OFFSET == 120);
  assert!(crate::native::client::game::object::GameObject::LAYOUT_ID_OFFSET == 124);
  assert!(crate::native::client::game::object::GameObject::GIMMICK_ID_OFFSET == 128);
  assert!(crate::native::client::game::object::GameObject::BASE_ID_OFFSET == 132);
  assert!(crate::native::client::game::object::GameObject::OWNER_ID_OFFSET == 136);
  assert!(crate::native::client::game::object::GameObject::OBJECT_INDEX_OFFSET == 140);
  assert!(crate::native::client::game::object::GameObject::OBJECT_KIND_OFFSET == 144);
  assert!(crate::native::client::game::object::GameObject::BATTLE_NPC_SUB_KIND_OFFSET == 145);
  assert!(crate::native::client::game::object::GameObject::SUB_KIND_OFFSET == 145);
  assert!(crate::native::client::game::object::GameObject::SEX_OFFSET == 146);
  assert!(crate::native::client::game::object::GameObject::CURRENT_TARGET_STATUS_OFFSET == 147);
  assert!(crate::native::client::game::object::GameObject::CURRENT_DISTANCE_OFFSET == 148);
  assert!(crate::native::client::game::object::GameObject::YALM_DISTANCE_FROM_PLAYER_X_OFFSET == 148);
  assert!(crate::native::client::game::object::GameObject::NEXT_TARGET_STATUS_OFFSET == 149);
  assert!(crate::native::client::game::object::GameObject::TARGET_STATUS_OFFSET == 149);
  assert!(crate::native::client::game::object::GameObject::NEXT_DISTANCE_OFFSET == 150);
  assert!(crate::native::client::game::object::GameObject::YALM_DISTANCE_FROM_PLAYER_Z_OFFSET == 150);
  assert!(crate::native::client::game::object::GameObject::VISIBILITY_OFFSET == 151);
  assert!(crate::native::client::game::object::GameObject::TARGETABLE_STATUS_OFFSET == 154);
  assert!(crate::native::client::game::object::GameObject::UPDATE_FLAGS_OFFSET == 155);
  assert!(crate::native::client::game::object::GameObject::POSITION_OFFSET == 176);
  assert!(crate::native::client::game::object::GameObject::ROTATION_OFFSET == 192);
  assert!(crate::native::client::game::object::GameObject::SCALE_OFFSET == 196);
  assert!(crate::native::client::game::object::GameObject::HEIGHT_OFFSET == 200);
  assert!(crate::native::client::game::object::GameObject::VFX_SCALE_OFFSET == 204);
  assert!(crate::native::client::game::object::GameObject::HITBOX_RADIUS_OFFSET == 208);
  assert!(crate::native::client::game::object::GameObject::DRAW_OFFSET_OFFSET == 224);
  assert!(crate::native::client::game::object::GameObject::EVENT_ID_OFFSET == 244);
  assert!(crate::native::client::game::object::GameObject::FATE_ID_OFFSET == 248);
  assert!(crate::native::client::game::object::GameObject::DRAW_OBJECT_OFFSET == 256);
  assert!(crate::native::client::game::object::GameObject::SHARED_GROUP_LAYOUT_INSTANCE_OFFSET == 264);
  assert!(crate::native::client::game::object::GameObject::NAME_PLATE_ICON_ID_OFFSET == 272);
  assert!(crate::native::client::game::object::GameObject::RENDER_FLAGS_OFFSET == 280);
  assert!(crate::native::client::game::object::GameObject::NAMEPLATE_OFFSET_OFFSET == 288);
  assert!(crate::native::client::game::object::GameObject::CAMERA_OFFSET_OFFSET == 304);
  assert!(crate::native::client::game::object::GameObject::LUA_ACTOR_OFFSET == 344);
  assert!(crate::native::client::game::object::GameObject::EVENT_HANDLER_OFFSET == 352);
  assert!(crate::native::client::game::object::GameObject::NAMEPLATE_OFFSET_SCALE_MULTIPLIER_OFFSET == 364);
  assert!(crate::native::client::game::object::GameObject::NAMEPLATE_OFFSET_TARGET_OFFSET == 368);
  assert!(crate::native::client::game::object::GameObject::CAMERA_OFFSET_TARGET_OFFSET == 384);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::GameObjectId>() == 8);
  assert!(align_of::<crate::native::client::game::object::GameObjectId>() == 8);
  assert!(crate::native::client::game::object::GameObjectId::ID_OFFSET == 0);
  assert!(crate::native::client::game::object::GameObjectId::OBJECT_ID_OFFSET == 0);
  assert!(crate::native::client::game::object::GameObjectId::TYPE__OFFSET == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::GameObjectManager>() == 19744);
  assert!(align_of::<crate::native::client::game::object::GameObjectManager>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::GameObjectManager,
      next_update_index
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::object::GameObjectManager, active) == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::GameObjectManager,
      draw_limit_override
    ) == 12
  );
  assert!(core::mem::offset_of!(crate::native::client::game::object::GameObjectManager, objects) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::GatheringPointObject>() == 496);
  assert!(align_of::<crate::native::client::game::object::GatheringPointObject>() == 8);
  assert!(crate::native::client::game::object::GatheringPointObject::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::GatheringPointObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::GatheringPointObject::OBJECT_IMPL_BASE_OFFSET == 416);
  assert!(crate::native::client::game::object::GatheringPointObject::OBJECT_IMPL_OFFSET == 448);
  assert!(crate::native::client::game::object::GatheringPointObject::IMPL__OFFSET == 480);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::HousingCombinedObject>() == 480);
  assert!(align_of::<crate::native::client::game::object::HousingCombinedObject>() == 8);
  assert!(crate::native::client::game::object::HousingCombinedObject::HOUSING_EVENT_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingCombinedObject::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::HousingEventObject>() == 464);
  assert!(align_of::<crate::native::client::game::object::HousingEventObject>() == 8);
  assert!(crate::native::client::game::object::HousingEventObject::HOUSING_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingEventObject::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::HousingFlowerPotObject>() == 464);
  assert!(align_of::<crate::native::client::game::object::HousingFlowerPotObject>() == 8);
  assert!(crate::native::client::game::object::HousingFlowerPotObject::HOUSING_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingFlowerPotObject::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::HousingObject>() == 448);
  assert!(align_of::<crate::native::client::game::object::HousingObject>() == 8);
  assert!(crate::native::client::game::object::HousingObject::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingObject::HOUSING_EVENT_LISTENER_OFFSET == 416);
  assert!(crate::native::client::game::object::HousingObject::HOUSING_OBJECT_ID_OFFSET == 424);
  assert!(crate::native::client::game::object::HousingObject::HOUSING_FURNITURE_INDEX_OFFSET == 430);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::HousingObjectId>() == 4);
  assert!(align_of::<crate::native::client::game::object::HousingObjectId>() == 4);
  assert!(crate::native::client::game::object::HousingObjectId::ENTRY_ID_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingObjectId::ID_OFFSET == 0);
  assert!(crate::native::client::game::object::HousingObjectId::TYPE__OFFSET == 2);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::IFilterCommand>() == 8);
  assert!(align_of::<crate::native::client::game::object::IFilterCommand>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::ObjectType>() == 4);
  assert!(align_of::<crate::native::client::game::object::ObjectType>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::object::ObjectType, value) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::ReactionEventObject>() == 576);
  assert!(align_of::<crate::native::client::game::object::ReactionEventObject>() == 8);
  assert!(crate::native::client::game::object::ReactionEventObject::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::ReactionEventObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::ReactionEventObject::E_OBJ_ROW_PTR_OFFSET == 416);
  assert!(crate::native::client::game::object::ReactionEventObject::EXPORTED_SG_ROW_PTR_OFFSET == 424);
  assert!(crate::native::client::game::object::ReactionEventObject::UNK1B4_OFFSET == 436);
  assert!(crate::native::client::game::object::ReactionEventObject::SGB_PATH_OFFSET == 440);
  assert!(crate::native::client::game::object::ReactionEventObject::ROTATION_QUATERNION_OFFSET == 544);
  assert!(crate::native::client::game::object::ReactionEventObject::UNK230_OFFSET == 560);
  assert!(crate::native::client::game::object::ReactionEventObject::UNK234_OFFSET == 564);
  assert!(crate::native::client::game::object::ReactionEventObject::UNK238_OFFSET == 568);
  assert!(crate::native::client::game::object::ReactionEventObject::E_OBJ_NAME_ID_OFFSET == 572);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::ReactionEventObjectManager>() == 808);
  assert!(align_of::<crate::native::client::game::object::ReactionEventObjectManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::ReactionEventObjectManager,
      reaction_event_object_memory
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::ReactionEventObjectManager,
      _reaction_event_objects
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::StandObjectManager>() == 2112);
  assert!(align_of::<crate::native::client::game::object::StandObjectManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::StandObjectManager,
      character_memory
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::StandObjectManager,
      event_object_memory
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::object::StandObjectManager, character_size) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::StandObjectManager,
      event_object_size
    ) == 20
  );
  assert!(core::mem::offset_of!(crate::native::client::game::object::StandObjectManager, _characters) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::object::StandObjectManager, _event_objects) == 1944);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::Treasure>() == 528);
  assert!(align_of::<crate::native::client::game::object::Treasure>() == 8);
  assert!(crate::native::client::game::object::Treasure::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::object::Treasure::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::object::Treasure::STATE_OFFSET == 416);
  assert!(crate::native::client::game::object::Treasure::COUNTDOWN_TIME_OFFSET == 420);
  assert!(crate::native::client::game::object::Treasure::COUNTDOWN_START_TIME_OFFSET == 424);
  assert!(crate::native::client::game::object::Treasure::CLAIM_TIME_OFFSET == 428);
  assert!(crate::native::client::game::object::Treasure::_LOOTABLE_ITEM_IDS_OFFSET == 432);
  assert!(crate::native::client::game::object::Treasure::ITEM_COUNT_OFFSET == 496);
  assert!(crate::native::client::game::object::Treasure::UNK1F4_OFFSET == 500);
  assert!(crate::native::client::game::object::Treasure::TREASURE_OPEN_TIME_OFFSET == 504);
  assert!(crate::native::client::game::object::Treasure::FLAGS_OFFSET == 508);
  assert!(crate::native::client::game::object::Treasure::UNK1FE_OFFSET == 510);
  assert!(crate::native::client::game::object::Treasure::COFFER_KIND_OFFSET == 512);
  assert!(crate::native::client::game::object::Treasure::EXPORTED_SG_ROW_ID_OFFSET == 516);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable>() == 568);
  assert!(align_of::<crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_game_object_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_object_kind
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_object_type
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_is_targetable
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_name
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_radius
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_height
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_sex
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      enable_draw
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      disable_draw
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      update_next_distance_and_target_status
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      set_target_status
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      set_distance
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      set_draw_object
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      play_timeline
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      stop_timeline
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      is_timeline_playing
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_draw_object
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_character_base
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      highlight
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_event_handlers_impl
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      set_ready_to_draw
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      update
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_center_position
    ) == 376
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_name_id
    ) == 384
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      update_shared_timeline_state
    ) == 392
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      get_target_type
    ) == 432
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      position_modified
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      rotation_modified
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      is_dead
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      is_not_mounted
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      terminate
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      dtor
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      is_character
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      on_initialize
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::aetheryte_members::AetheryteVirtualTable,
      intersects_ray
    ) == 560
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::client_object_manager_members::BattleCharaEntry>() == 16);
  assert!(align_of::<crate::native::client::game::object::client_object_manager_members::BattleCharaEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::client_object_manager_members::BattleCharaEntry,
      battle_chara
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::client_object_manager_members::BattleCharaEntry,
      object_kind
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::client_object_manager_members::BattleCharaEntry,
      index
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::client_object_manager_members::BattleCharaEntry,
      memory_index
    ) == 14
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::event_object_members::EventObjectVirtualTable>() == 568);
  assert!(align_of::<crate::native::client::game::object::event_object_members::EventObjectVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_game_object_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_object_kind
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_object_type
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_is_targetable
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_name
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_radius
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_height
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_sex
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      enable_draw
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      disable_draw
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      update_next_distance_and_target_status
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      set_target_status
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      set_distance
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      set_draw_object
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      play_timeline
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      stop_timeline
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      is_timeline_playing
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_draw_object
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_character_base
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      highlight
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_event_handlers_impl
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      set_ready_to_draw
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      update
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_center_position
    ) == 376
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_name_id
    ) == 384
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      update_shared_timeline_state
    ) == 392
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      get_target_type
    ) == 432
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      position_modified
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      rotation_modified
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      is_dead
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      is_not_mounted
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      terminate
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      dtor
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      is_character
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      on_initialize
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::event_object_members::EventObjectVirtualTable,
      intersects_ray
    ) == 560
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::game_object_manager_members::ObjectArrays>() == 19664);
  assert!(align_of::<crate::native::client::game::object::game_object_manager_members::ObjectArrays>() == 4);
  assert!(crate::native::client::game::object::game_object_manager_members::ObjectArrays::_INDEX_SORTED_OFFSET == 0);
  assert!(
    crate::native::client::game::object::game_object_manager_members::ObjectArrays::_GAME_OBJECT_ID_SORTED_OFFSET ==
      6552
  );
  assert!(
    crate::native::client::game::object::game_object_manager_members::ObjectArrays::_ENTITY_ID_SORTED_OFFSET == 13104
  );
  assert!(
    crate::native::client::game::object::game_object_manager_members::ObjectArrays::GAME_OBJECT_ID_SORTED_COUNT_OFFSET ==
      19656
  );
  assert!(
    crate::native::client::game::object::game_object_manager_members::ObjectArrays::ENTITY_ID_SORTED_COUNT_OFFSET ==
      19660
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::game_object_members::GameObjectVirtualTable>() == 624);
  assert!(align_of::<crate::native::client::game::object::game_object_members::GameObjectVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_game_object_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_object_kind
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_object_type
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_is_targetable
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_name
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_radius
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_height
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_sex
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      enable_draw
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      disable_draw
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      update_next_distance_and_target_status
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      set_target_status
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      set_distance
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      set_draw_object
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      play_timeline
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      stop_timeline
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      is_timeline_playing
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_draw_object
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_character_base
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      highlight
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_event_handlers_impl
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      set_ready_to_draw
    ) == 272
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      update
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_center_position
    ) == 376
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_name_id
    ) == 384
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      update_shared_timeline_state
    ) == 392
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      get_target_type
    ) == 432
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      position_modified
    ) == 440
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      rotation_modified
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      is_dead
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      is_not_mounted
    ) == 472
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      terminate
    ) == 480
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      dtor
    ) == 488
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      is_character
    ) == 496
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      on_initialize
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::object::game_object_members::GameObjectVirtualTable,
      intersects_ray
    ) == 560
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::object::game_object_members::NamePlateColors>() == 8);
  assert!(align_of::<crate::native::client::game::object::game_object_members::NamePlateColors>() == 8);
  assert!(crate::native::client::game::object::game_object_members::NamePlateColors::DATA_OFFSET == 0);
  assert!(crate::native::client::game::object::game_object_members::NamePlateColors::EDGE_COLOR_OFFSET == 0);
  assert!(crate::native::client::game::object::game_object_members::NamePlateColors::COLOR_OFFSET == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::object::gathering_point_object_members::GatheringPointObjectImpl>() == 32
  );
  assert!(
    align_of::<crate::native::client::game::object::gathering_point_object_members::GatheringPointObjectImpl>() == 8
  );
  assert!(crate::native::client::game::object::gathering_point_object_members::GatheringPointObjectImpl::GATHERING_POINT_OBJECT_IMPL_BASE_OFFSET == 0);
  assert!(
    crate::native::client::game::object::gathering_point_object_members::GatheringPointObjectImpl::VIRTUAL_TABLE_OFFSET ==
      0
  );
};
