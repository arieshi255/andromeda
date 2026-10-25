// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Skeleton {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: AnimationResourceHandles"]
  pub const ANIMATION_RESOURCE_HANDLES_OFFSET: usize = 96;
  #[doc = "source-name: AnimationResourceHandles"]
  pub unsafe fn animation_resource_handles(
    &self
  ) -> *mut *mut crate::native::client::graphics::animation::AnimationResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ANIMATION_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AnimationResourceHandles"]
  pub unsafe fn set_animation_resource_handles(
    &mut self,
    value: *mut *mut crate::native::client::graphics::animation::AnimationResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANIMATION_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: AttachBoneCount"]
  pub const ATTACH_BONE_COUNT_OFFSET: usize = 160;
  #[doc = "source-name: AttachBoneCount"]
  pub unsafe fn attach_bone_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACH_BONE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AttachBoneCount"]
  pub unsafe fn set_attach_bone_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACH_BONE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: AttachBoneMasks"]
  pub const ATTACH_BONE_MASKS_OFFSET: usize = 152;
  #[doc = "source-name: AttachBoneMasks"]
  pub unsafe fn attach_bone_masks(
    &self
  ) -> *mut crate::native::client::graphics::render::skeleton_members::BoneIndexMask {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACH_BONE_MASKS_OFFSET).cast())
  }
  #[doc = "source-name: AttachBoneMasks"]
  pub unsafe fn set_attach_bone_masks(
    &mut self,
    value: *mut crate::native::client::graphics::render::skeleton_members::BoneIndexMask
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACH_BONE_MASKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: AttachBones"]
  pub const ATTACH_BONES_OFFSET: usize = 136;
  #[doc = "source-name: AttachBones"]
  pub unsafe fn attach_bones(&self) -> *mut crate::native::client::graphics::render::skeleton_members::Bone {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACH_BONES_OFFSET).cast())
  }
  #[doc = "source-name: AttachBones"]
  pub unsafe fn set_attach_bones(
    &mut self,
    value: *mut crate::native::client::graphics::render::skeleton_members::Bone
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTACH_BONES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: LinkedListNext"]
  pub const LINKED_LIST_NEXT_OFFSET: usize = 24;
  #[doc = "source-name: LinkedListNext"]
  pub unsafe fn linked_list_next(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_LIST_NEXT_OFFSET).cast())
  }
  #[doc = "source-name: LinkedListNext"]
  pub unsafe fn set_linked_list_next(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINKED_LIST_NEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: LinkedListPrevious"]
  pub const LINKED_LIST_PREVIOUS_OFFSET: usize = 16;
  #[doc = "source-name: LinkedListPrevious"]
  pub unsafe fn linked_list_previous(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_LIST_PREVIOUS_OFFSET).cast())
  }
  #[doc = "source-name: LinkedListPrevious"]
  pub unsafe fn set_linked_list_previous(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LINKED_LIST_PREVIOUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: Owner"]
  pub const OWNER_OFFSET: usize = 184;
  #[doc = "source-name: Owner"]
  pub unsafe fn owner(&self) -> *mut crate::native::client::graphics::scene::CharacterBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_OFFSET).cast())
  }
  #[doc = "source-name: Owner"]
  pub unsafe fn set_owner(&mut self, value: *mut crate::native::client::graphics::scene::CharacterBase) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: PartialSkeletonCount"]
  pub const PARTIAL_SKELETON_COUNT_OFFSET: usize = 80;
  #[doc = "source-name: PartialSkeletonCount"]
  pub unsafe fn partial_skeleton_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTIAL_SKELETON_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: PartialSkeletonCount"]
  pub unsafe fn set_partial_skeleton_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PARTIAL_SKELETON_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: PartialSkeletons"]
  pub const PARTIAL_SKELETONS_OFFSET: usize = 104;
  #[doc = "source-name: PartialSkeletons"]
  pub unsafe fn partial_skeletons(&self) -> *mut crate::native::client::graphics::render::PartialSkeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTIAL_SKELETONS_OFFSET).cast())
  }
  #[doc = "source-name: PartialSkeletons"]
  pub unsafe fn set_partial_skeletons(&mut self, value: *mut crate::native::client::graphics::render::PartialSkeleton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTIAL_SKELETONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: ReferencedClassBase"]
  pub const REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn referenced_class_base(&self) -> crate::native::client::graphics::ReferencedClassBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCED_CLASS_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn set_referenced_class_base(&mut self, value: crate::native::client::graphics::ReferencedClassBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_CLASS_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: SkeletonResourceHandles"]
  pub const SKELETON_RESOURCE_HANDLES_OFFSET: usize = 88;
  #[doc = "source-name: SkeletonResourceHandles"]
  pub unsafe fn skeleton_resource_handles(
    &self
  ) -> *mut *mut crate::native::client::system::resource::handle::SkeletonResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKELETON_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkeletonResourceHandles"]
  pub unsafe fn set_skeleton_resource_handles(
    &mut self,
    value: *mut *mut crate::native::client::system::resource::handle::SkeletonResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 32;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> crate::native::client::graphics::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: crate::native::client::graphics::Transform) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub const BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub unsafe fn base_referenced_class_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Skeleton {
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub const BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub unsafe fn base_referenced_class_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::Skeleton {
  /// source-name: FinishAnimation
  /// Generated native callable for FinishAnimation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn finish_animation_97e5954a02<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta_time: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_97e5954a02c7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, delta_time) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::Skeleton {
  /// source-name: SortedSkeletonCount
  /// Generated static data accessor for SortedSkeletonCount.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn sorted_skeleton_count_7c05c0505f<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_7c05c0505fbc>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::Skeleton {
  /// source-name: SortedSkeletons
  /// Generated static data accessor for SortedSkeletons.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn sorted_skeletons_2c384023bb<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_2c384023bb61>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::Skeleton {
  /// source-name: UpdateAnimations
  /// Generated native callable for UpdateAnimations.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_animations_6a3f77a9ee<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    first: *mut crate::native::client::graphics::render::Skeleton,
    delta_time: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6a3f77a9ee59>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::client::graphics::render::Skeleton,
        f32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(first, delta_time) });
    }
  }
}