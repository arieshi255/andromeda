use super::{Control, FROZEN_BINDING_COUNT, GameObject, PINNED_PROFILE_ID, SOURCE_BUILD, SOURCE_COMMIT};
use andromeda_ffxiv_api::native::client::game::control::Control as ApiControl;
use andromeda_ffxiv_api::native::client::game::object::GameObject as ApiGameObject;
use core::mem::size_of;

fn control_type_identity(value: &Control) -> &ApiControl {
  value
}

fn game_object_type_identity(value: &GameObject) -> &ApiGameObject {
  value
}

#[test]
fn sdk_exports_canonical_generated_types_and_pinned_metadata() {
  let _: fn(&Control) -> &ApiControl = control_type_identity;
  let _: fn(&GameObject) -> &ApiGameObject = game_object_type_identity;
  assert_eq!(SOURCE_COMMIT, "cbc865fb8a24b434db4437daa565e024e4285f7b");
  assert_eq!(SOURCE_BUILD, "2026.10.16.0000.0000");
  assert_eq!(FROZEN_BINDING_COUNT, 2_831);
  assert_ne!(PINNED_PROFILE_ID, 0);
  assert_eq!(size_of::<Control>(), 30_448);
  assert_eq!(size_of::<GameObject>(), 416);
}
