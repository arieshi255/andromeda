// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaAnimationControlListenerVirtualTable {
  #[doc = "source-name: ControlDeletedCallback"]
  pub control_deleted_callback: u64,
  #[doc = "source-name: Dtor"]
  pub dtor: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationControlListenerVirtualTable {
  pub const CONTROL_DELETED_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener),None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl))->void";
  pub const CONTROL_DELETED_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener),None:byte)->pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
