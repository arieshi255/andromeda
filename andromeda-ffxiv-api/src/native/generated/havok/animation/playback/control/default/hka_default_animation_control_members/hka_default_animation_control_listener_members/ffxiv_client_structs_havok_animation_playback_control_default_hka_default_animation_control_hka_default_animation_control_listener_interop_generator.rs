// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaDefaultAnimationControlListenerVirtualTable {
  #[doc = "source-name: LoopOverflowCallback"]
  pub loop_overflow_callback: u64,
  #[doc = "source-name: LoopUnderflowCallback"]
  pub loop_underflow_callback: u64,
  #[doc = "source-name: EasedInCallback"]
  pub eased_in_callback: u64,
  #[doc = "source-name: EasedOutCallback"]
  pub eased_out_callback: u64,
  #[doc = "source-name: Dtor"]
  pub dtor: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaDefaultAnimationControlListenerVirtualTable {
  pub const DTOR_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener),None:byte)->pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener)";
  pub const DTOR_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EASED_IN_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener),None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl),None:float)->void";
  pub const EASED_IN_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const EASED_OUT_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener),None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl),None:float)->void";
  pub const EASED_OUT_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOOP_OVERFLOW_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener),None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl),None:float,None:uint)->void";
  pub const LOOP_OVERFLOW_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const LOOP_UNDERFLOW_CALLBACK_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener),None:pointer(global::FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl),None:float,None:uint)->void";
  pub const LOOP_UNDERFLOW_CALLBACK_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
