// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct IAnimationControllerListenerVirtualTable {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: ControllerEaseInFinished"]
  pub controller_ease_in_finished: u64,
  #[doc = "source-name: ControllerEaseOutFinished"]
  pub controller_ease_out_finished: u64,
  #[doc = "source-name: ControllerLoopOverflow"]
  pub controller_loop_overflow: u64,
  #[doc = "source-name: ControllerLoopUnderflow"]
  pub controller_loop_underflow: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: ControllerStop"]
  pub controller_stop: u64,
  #[doc = "source-name: ControllerCreated"]
  pub controller_created: u64
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IAnimationControllerListenerVirtualTable {
  pub const CONTROLLER_CREATED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController))->void";
  pub const CONTROLLER_CREATED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CONTROLLER_EASE_IN_FINISHED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController))->void";
  pub const CONTROLLER_EASE_IN_FINISHED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CONTROLLER_EASE_OUT_FINISHED_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController))->void";
  pub const CONTROLLER_EASE_OUT_FINISHED_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CONTROLLER_LOOP_OVERFLOW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController),None:float,None:uint)->void";
  pub const CONTROLLER_LOOP_OVERFLOW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CONTROLLER_LOOP_UNDERFLOW_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController),None:float,None:uint)->void";
  pub const CONTROLLER_LOOP_UNDERFLOW_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
  pub const CONTROLLER_STOP_FUNCTION_POINTER_SIGNATURE: &'static str = "function-pointer(Unmanaged;None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController),None:pointer(global::FFXIVClientStructs.FFXIV.Client.Graphics.Animation.StopControllerParams))->void";
  pub const CONTROLLER_STOP_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
