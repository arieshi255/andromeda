// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PartialSkeleton {
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: AnimationControllers"]
  pub const ANIMATION_CONTROLLERS_OFFSET: usize = 408;
  #[doc = "source-name: AnimationControllers"]
  pub unsafe fn animation_controllers(&self) -> crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_CONTROLLERS_OFFSET).cast())
  }
  #[doc = "source-name: AnimationControllers"]
  pub unsafe fn set_animation_controllers(
    &mut self,
    value: crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_CONTROLLERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: AnimationControllersEasedOut"]
  pub const ANIMATION_CONTROLLERS_EASED_OUT_OFFSET: usize = 440;
  #[doc = "source-name: AnimationControllersEasedOut"]
  pub unsafe fn animation_controllers_eased_out(&self) -> crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMATION_CONTROLLERS_EASED_OUT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimationControllersEasedOut"]
  pub unsafe fn set_animation_controllers_eased_out(
    &mut self,
    value: crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_CONTROLLERS_EASED_OUT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: AnimationControllersEasingOut"]
  pub const ANIMATION_CONTROLLERS_EASING_OUT_OFFSET: usize = 424;
  #[doc = "source-name: AnimationControllersEasingOut"]
  pub unsafe fn animation_controllers_easing_out(&self) -> crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMATION_CONTROLLERS_EASING_OUT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimationControllersEasingOut"]
  pub unsafe fn set_animation_controllers_easing_out(
    &mut self,
    value: crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_CONTROLLERS_EASING_OUT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: ConnectedBoneIndex"]
  pub const CONNECTED_BONE_INDEX_OFFSET: usize = 290;
  #[doc = "source-name: ConnectedBoneIndex"]
  pub unsafe fn connected_bone_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONNECTED_BONE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ConnectedBoneIndex"]
  pub unsafe fn set_connected_bone_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONNECTED_BONE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: ConnectedParentBoneIndex"]
  pub const CONNECTED_PARENT_BONE_INDEX_OFFSET: usize = 288;
  #[doc = "source-name: ConnectedParentBoneIndex"]
  pub unsafe fn connected_parent_bone_index(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONNECTED_PARENT_BONE_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConnectedParentBoneIndex"]
  pub unsafe fn set_connected_parent_bone_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONNECTED_PARENT_BONE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: IAnimationControllerListener"]
  pub const I_ANIMATION_CONTROLLER_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: IAnimationControllerListener"]
  pub unsafe fn i_animation_controller_listener(
    &self
  ) -> crate::native::client::graphics::animation::IAnimationControllerListener {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::I_ANIMATION_CONTROLLER_LISTENER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IAnimationControllerListener"]
  pub unsafe fn set_i_animation_controller_listener(
    &mut self,
    value: crate::native::client::graphics::animation::IAnimationControllerListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::I_ANIMATION_CONTROLLER_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: Skeleton"]
  pub const SKELETON_OFFSET: usize = 360;
  #[doc = "source-name: Skeleton"]
  pub unsafe fn skeleton(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: Skeleton"]
  pub unsafe fn set_skeleton(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKELETON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: SkeletonParamResourceHandle"]
  pub const SKELETON_PARAM_RESOURCE_HANDLE_OFFSET: usize = 392;
  #[doc = "source-name: SkeletonParamResourceHandle"]
  pub unsafe fn skeleton_param_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SkeletonParamResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKELETON_PARAM_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkeletonParamResourceHandle"]
  pub unsafe fn set_skeleton_param_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SkeletonParamResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_PARAM_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: SkeletonParameterResourceHandle"]
  pub const SKELETON_PARAMETER_RESOURCE_HANDLE_OFFSET: usize = 392;
  #[doc = "source-name: SkeletonParameterResourceHandle"]
  pub unsafe fn skeleton_parameter_resource_handle(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKELETON_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkeletonParameterResourceHandle"]
  pub unsafe fn set_skeleton_parameter_resource_handle(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_PARAMETER_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: SkeletonResourceHandle"]
  pub const SKELETON_RESOURCE_HANDLE_OFFSET: usize = 400;
  #[doc = "source-name: SkeletonResourceHandle"]
  pub unsafe fn skeleton_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SkeletonResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKELETON_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkeletonResourceHandle"]
  pub unsafe fn set_skeleton_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SkeletonResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: _havokAnimatedSkeletons"]
  pub const _HAVOK_ANIMATED_SKELETONS_OFFSET: usize = 312;
  #[doc = "source-name: _havokAnimatedSkeletons"]
  pub unsafe fn _havok_animated_skeletons(&self) -> [u64; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_HAVOK_ANIMATED_SKELETONS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _havokAnimatedSkeletons"]
  pub unsafe fn set__havok_animated_skeletons(&mut self, value: [u64; 2]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_HAVOK_ANIMATED_SKELETONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: _havokPoses"]
  pub const _HAVOK_POSES_OFFSET: usize = 328;
  #[doc = "source-name: _havokPoses"]
  pub unsafe fn _havok_poses(&self) -> [u64; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HAVOK_POSES_OFFSET).cast())
  }
  #[doc = "source-name: _havokPoses"]
  pub unsafe fn set__havok_poses(&mut self, value: [u64; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_HAVOK_POSES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: _jobs"]
  pub const _JOBS_OFFSET: usize = 32;
  #[doc = "source-name: _jobs"]
  pub unsafe fn _jobs(&self) -> [crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_JOBS_OFFSET).cast())
  }
  #[doc = "source-name: _jobs"]
  pub unsafe fn set__jobs(
    &mut self,
    value: [crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_JOBS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialSkeleton {
  #[doc = "source-name: IAnimationControllerListener.VirtualTable"]
  pub const BASE_I_ANIMATION_CONTROLLER_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IAnimationControllerListener.VirtualTable"]  pub unsafe fn base_i_animation_controller_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_I_ANIMATION_CONTROLLER_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
