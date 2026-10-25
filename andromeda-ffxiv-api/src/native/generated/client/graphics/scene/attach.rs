// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Attach {
  pub __storage: [u8; 120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: AttachmentCount"]
  pub const ATTACHMENT_COUNT_OFFSET: usize = 104;
  #[doc = "source-name: AttachmentCount"]
  pub unsafe fn attachment_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACHMENT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AttachmentCount"]
  pub unsafe fn set_attachment_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACHMENT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: ExecuteType"]
  pub const EXECUTE_TYPE_OFFSET: usize = 80;
  #[doc = "source-name: ExecuteType"]
  pub unsafe fn execute_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXECUTE_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ExecuteType"]
  pub unsafe fn set_execute_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXECUTE_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: OwnerCharacter"]
  pub const OWNER_CHARACTER_OFFSET: usize = 96;
  #[doc = "source-name: OwnerCharacter"]
  pub unsafe fn owner_character(&self) -> *mut crate::native::client::graphics::scene::CharacterBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_CHARACTER_OFFSET).cast())
  }
  #[doc = "source-name: OwnerCharacter"]
  pub unsafe fn set_owner_character(&mut self, value: *mut crate::native::client::graphics::scene::CharacterBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWNER_CHARACTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: OwnerSkeleton"]
  pub const OWNER_SKELETON_OFFSET: usize = 96;
  #[doc = "source-name: OwnerSkeleton"]
  pub unsafe fn owner_skeleton(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: OwnerSkeleton"]
  pub unsafe fn set_owner_skeleton(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWNER_SKELETON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: SkeletonBoneAttachments"]
  pub const SKELETON_BONE_ATTACHMENTS_OFFSET: usize = 112;
  #[doc = "source-name: SkeletonBoneAttachments"]
  pub unsafe fn skeleton_bone_attachments(
    &self
  ) -> *mut crate::native::client::graphics::scene::attach_members::Attachment {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SKELETON_BONE_ATTACHMENTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SkeletonBoneAttachments"]
  pub unsafe fn set_skeleton_bone_attachments(
    &mut self,
    value: *mut crate::native::client::graphics::scene::attach_members::Attachment
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_BONE_ATTACHMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: TargetSkeleton"]
  pub const TARGET_SKELETON_OFFSET: usize = 88;
  #[doc = "source-name: TargetSkeleton"]
  pub unsafe fn target_skeleton(&self) -> *mut crate::native::client::graphics::render::Skeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: TargetSkeleton"]
  pub unsafe fn set_target_skeleton(&mut self, value: *mut crate::native::client::graphics::render::Skeleton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_SKELETON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Attach {
  #[doc = "source-name: UnkValue"]
  pub const UNK_VALUE_OFFSET: usize = 84;
  #[doc = "source-name: UnkValue"]
  pub unsafe fn unk_value(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: UnkValue"]
  pub unsafe fn set_unk_value(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_VALUE_OFFSET).cast(), value);
  }
}
