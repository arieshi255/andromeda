#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod common_spawn_data_members;
pub mod cross_realm_listing_segment_packet_members;
pub mod fate_reward_packet_members;
pub mod housing_portal_packet_members;
pub mod queue_update_packet_members;
include!("achievement_packet.rs");
include!("actor_cast_packet.rs");
include!("actor_set_pos_packet.rs");
include!("chara_card_packet.rs");
include!("contents_finder_packets.rs");
include!("draw_data_packets.rs");
include!("fate_reward_packet.rs");
include!("housing_packets.rs");
include!("inventory_packets.rs");
include!("ipc.rs");
include!("map_effect_packet.rs");
include!("party_finder_packets.rs");
include!("prepare_zoning_packet.rs");
include!("queue_packets.rs");
include!("spawn_packets.rs");
include!("spectator_list_packet.rs");
include!("tofu_packets.rs");
include!("zone_init_packet.rs");
