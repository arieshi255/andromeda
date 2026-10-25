use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::AgentDawnInterfaceVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData>() == 19952);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData>() == 1);
  assert!(
    crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::CONTENT_ENTRY_COUNT_OFFSET == 0
  );
  assert!(
    crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::SELECTED_CONTENT_ENTRY_OFFSET == 1
  );
  assert!(crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::EXPANSION_COUNT_OFFSET == 2);
  assert!(
    crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::SELECTED_EXPANSION_OFFSET == 3
  );
  assert!(crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::_EXPANSIONS_OFFSET == 8);
  assert!(
    crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::_CONTENT_ENTRIES_OFFSET == 104
  );
  assert!(
    crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentData::_CONTENT_LIST_OFFSET == 19304
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry>() == 240);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      name
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      level_text
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      content_finder_condition_id
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      avg_item_level
    ) == 220
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      item_level_sync
    ) == 222
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      sort_order
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      dawn_content_id
    ) == 226
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      level
    ) == 227
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      member_count
    ) == 228
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      ex_version
    ) == 229
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      is_side_quest
    ) == 230
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      index
    ) == 231
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      is_member_selection_available
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      is_trust_available
    ) == 233
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry,
      is_not_yet_supported
    ) == 234
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry>() == 16);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry,
      ex_version
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry,
      list_offset
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry,
      content_entries
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry,
      name
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry>() == 408);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      member_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _member_id_variants
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      default_member_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      roles
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      blocked_roles
    ) == 6
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      class_job
    ) == 7
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _class_job_variants
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      class_job_icon
    ) == 11
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _class_job_icon_variants
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      current_glamour
    ) == 15
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      level
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      flags
    ) == 22
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      exp
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      max_exp
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _select_images
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _portrait_images
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _glamour_unlocks
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      _glamours
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      glamour_count
    ) == 84
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      voice_line
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      name
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      class_name
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry,
      class_name_japanese
    ) == 304
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData>() == 16);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
      player_class_job_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
      member_count
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData,
      _party_members
    ) == 2
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyMember>() == 2);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyMember>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyMember,
      member_index
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyMember,
      role
    ) == 1
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_members::AgentDawnVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::AgentDawnStoryVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry>() == 120);
  assert!(align_of::<crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry,
      item_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry,
      icon_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry,
      amount
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry,
      name
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData>() ==
      352
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      request_entity_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      current_entity_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      status_search_comment
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      search_comment
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      info_proxy_detail
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      title
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      world_id
    ) == 130
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      job
    ) == 133
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      level
    ) == 134
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      aether_pool_arm_lvl
    ) == 135
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      aether_pool_armor_lvl
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectData,
      name
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable>(
    ) == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_inspect_members::AgentDeepDungeonInspectVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable>() ==
      104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_map_members::AgentDeepDungeonMapVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable>(
    ) == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_detail_members::AgentDetailVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::AgentEmjVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::EmjCharaView>() == 816);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::EmjCharaView>() == 8);
  assert!(crate::native::client::ui::agent::agent_emj_members::EmjCharaView::CHARA_VIEW_OFFSET == 0);
  assert!(crate::native::client::ui::agent::agent_emj_members::EmjCharaView::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::ui::agent::agent_emj_members::EmjCharaView::ENTITY_ID_OFFSET == 792);
  assert!(crate::native::client::ui::agent::agent_emj_members::EmjCharaView::UNK328_OFFSET == 808);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::EmjGame>() == 4024);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::EmjGame>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::EmjGame, _unk8) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::EmjGame, _unk1c) == 28);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::EmjGame,
      memory_manager
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::EmjGame,
      _chara_view_containers
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::EmjGame, unk_d50) == 3408);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::EmjGame,
      _player_names
    ) == 3512
  );
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::EmjGame, agent) == 3944);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::EmjGame, ui_module) == 3952);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::EmjGame, engine) == 3968);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::EmjGame,
      emj_voice_npc
    ) == 4009
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::EmjGame,
      emj_costume_id
    ) == 4011
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManager>() == 8);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManager>() == 8);
  assert!(
    crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManager::EMJ_GAME_MEMORY_MANAGER_INTERFACE_OFFSET ==
      0
  );
  assert!(crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManager::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface>() == 8);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::EmjGameMemoryManagerInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable>() ==
      88
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      release
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      reset_positions
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      set_camera_distance
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      set_camera_yaw_and_pitch
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      set_camera_x_and_y
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      on_ready
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable,
      update
    ) == 80
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer>() == 824
  );
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer>() == 8);
  assert!(
    crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer::EMJ_CHARA_VIEW_OFFSET ==
      0
  );
  assert!(
    crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer::VIRTUAL_TABLE_OFFSET ==
      0
  );
  assert!(
    crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer::CONTAINER_STATE_OFFSET ==
      816
  );
  assert!(
    crate::native::client::ui::agent::agent_emj_members::emj_game_members::CharaViewContainer::SEAT_OFFSET_OFFSET ==
      820
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable>() == 88);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, initialize) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, release) == 16);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, reset_positions) == 24);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, set_camera_distance) == 32);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, set_camera_yaw_and_pitch) == 40);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, set_camera_x_and_y) == 48);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, on_ready) == 64);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable, update) == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable>() == 24);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable, malloc) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_interface_members::EmjGameMemoryManagerInterfaceVirtualTable, free) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable>() == 24);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable, malloc) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_emj_members::emj_game_memory_manager_members::EmjGameMemoryManagerVirtualTable, free) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable>(
    ) == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::AgentEmjVoiceCharacterVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume>() == 24);
  assert!(align_of::<crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      scale
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      offset_x
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      offset_y
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      image
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      unlock_quest
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      data
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emj_voice_character_members::EmjCostume,
      sort
    ) == 22
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_emote_members::AgentEmoteVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable
    >() ==
      104
  );
  assert!(
    align_of::<
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, receive_event) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, receive_event_with_result) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, dtor) == 16);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, show) == 24);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, show_from_lua) == 32);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, hide) == 40);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, is_agent_active) == 48);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, update) == 56);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, is_activatable) == 64);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, get_addon_id) == 72);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, on_game_event) == 80);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, on_level_change) == 88);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable, on_class_job_change) == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::AgentFashionVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_fashion_members::FashionCharaView>() == 808);
  assert!(align_of::<crate::native::client::ui::agent::agent_fashion_members::FashionCharaView>() == 8);
  assert!(crate::native::client::ui::agent::agent_fashion_members::FashionCharaView::CHARA_VIEW_OFFSET == 0);
  assert!(crate::native::client::ui::agent::agent_fashion_members::FashionCharaView::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct>() == 44);
  assert!(align_of::<crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct,
      weekly_theme
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct,
      remaining
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct,
      high_score
    ) == 3
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct,
      _item_themes
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct,
      score
    ) == 26
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckDataStruct,
      _item_evaluations
    ) == 27
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_fashion_members::FashionCheckItemDataStruct>() == 70);
  assert!(align_of::<crate::native::client::ui::agent::agent_fashion_members::FashionCheckItemDataStruct>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckItemDataStruct,
      _item_ids
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckItemDataStruct,
      _stain0_ids
    ) == 44
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckItemDataStruct,
      _stain1_ids
    ) == 55
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::FashionCheckItemDataStruct,
      _glasses_ids
    ) == 66
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_fashion_members::ItemData>() == 28);
  assert!(align_of::<crate::native::client::ui::agent::agent_fashion_members::ItemData>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      item_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      icon_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      slot_flag
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      stain0_color
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      stain1_color
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      stain0_id
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      stain1_id
    ) == 21
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      has_stain0
    ) == 22
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      has_stain1
    ) == 23
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_fashion_members::ItemData,
      is_stain_unlocked
    ) == 24
  );
};
