#![allow(
  non_camel_case_types,
  non_snake_case,
  non_upper_case_globals,
  dead_code,
  unsafe_op_in_unsafe_fn,
  unused_attributes
)]
pub mod i_steam_apps_members;
pub mod i_steam_friends_members;
pub mod i_steam_user_members;
pub mod i_steam_utils_members;
include!("i_steam_apps.rs");
include!("i_steam_friends.rs");
include!("i_steam_user.rs");
include!("i_steam_utils.rs");
