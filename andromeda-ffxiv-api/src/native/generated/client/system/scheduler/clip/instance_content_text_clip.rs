// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InstanceContentTextClip {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: AddonId"]
  pub const ADDON_ID_OFFSET: usize = 180;
  #[doc = "source-name: AddonId"]
  pub unsafe fn addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AddonId"]
  pub unsafe fn set_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: BaseClip"]
  pub const BASE_CLIP_OFFSET: usize = 0;
  #[doc = "source-name: BaseClip"]
  pub unsafe fn base_clip(&self) -> crate::native::client::system::scheduler::clip::BaseClip {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_CLIP_OFFSET).cast())
  }
  #[doc = "source-name: BaseClip"]
  pub unsafe fn set_base_clip(&mut self, value: crate::native::client::system::scheduler::clip::BaseClip) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_CLIP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: ElapsedTime"]
  pub const ELAPSED_TIME_OFFSET: usize = 184;
  #[doc = "source-name: ElapsedTime"]
  pub unsafe fn elapsed_time(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ELAPSED_TIME_OFFSET).cast())
  }
  #[doc = "source-name: ElapsedTime"]
  pub unsafe fn set_elapsed_time(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ELAPSED_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: Finished"]
  pub const FINISHED_OFFSET: usize = 176;
  #[doc = "source-name: Finished"]
  pub unsafe fn finished(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FINISHED_OFFSET).cast())
  }
  #[doc = "source-name: Finished"]
  pub unsafe fn set_finished(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FINISHED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: ResolvedBNpcNameRowId"]
  pub const RESOLVED_B_NPC_NAME_ROW_ID_OFFSET: usize = 172;
  #[doc = "source-name: ResolvedBNpcNameRowId"]
  pub unsafe fn resolved_b_npc_name_row_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESOLVED_B_NPC_NAME_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ResolvedBNpcNameRowId"]
  pub unsafe fn set_resolved_b_npc_name_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOLVED_B_NPC_NAME_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: ResolvedRowId"]
  pub const RESOLVED_ROW_ID_OFFSET: usize = 168;
  #[doc = "source-name: ResolvedRowId"]
  pub unsafe fn resolved_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOLVED_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: ResolvedRowId"]
  pub unsafe fn set_resolved_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOLVED_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: Speaker"]
  pub const SPEAKER_OFFSET: usize = 160;
  #[doc = "source-name: Speaker"]
  pub unsafe fn speaker(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPEAKER_OFFSET).cast())
  }
  #[doc = "source-name: Speaker"]
  pub unsafe fn set_speaker(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPEAKER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: SubtitlePositionX"]
  pub const SUBTITLE_POSITION_X_OFFSET: usize = 196;
  #[doc = "source-name: SubtitlePositionX"]
  pub unsafe fn subtitle_position_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBTITLE_POSITION_X_OFFSET).cast())
  }
  #[doc = "source-name: SubtitlePositionX"]
  pub unsafe fn set_subtitle_position_x(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBTITLE_POSITION_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: SubtitlePositionY"]
  pub const SUBTITLE_POSITION_Y_OFFSET: usize = 200;
  #[doc = "source-name: SubtitlePositionY"]
  pub unsafe fn subtitle_position_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBTITLE_POSITION_Y_OFFSET).cast())
  }
  #[doc = "source-name: SubtitlePositionY"]
  pub unsafe fn set_subtitle_position_y(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBTITLE_POSITION_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: SubtitleScaleX"]
  pub const SUBTITLE_SCALE_X_OFFSET: usize = 188;
  #[doc = "source-name: SubtitleScaleX"]
  pub unsafe fn subtitle_scale_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBTITLE_SCALE_X_OFFSET).cast())
  }
  #[doc = "source-name: SubtitleScaleX"]
  pub unsafe fn set_subtitle_scale_x(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBTITLE_SCALE_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: SubtitleScaleY"]
  pub const SUBTITLE_SCALE_Y_OFFSET: usize = 192;
  #[doc = "source-name: SubtitleScaleY"]
  pub unsafe fn subtitle_scale_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBTITLE_SCALE_Y_OFFSET).cast())
  }
  #[doc = "source-name: SubtitleScaleY"]
  pub unsafe fn set_subtitle_scale_y(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBTITLE_SCALE_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: Text"]
  pub const TEXT_OFFSET: usize = 152;
  #[doc = "source-name: Text"]
  pub unsafe fn text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Text"]
  pub unsafe fn set_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::scheduler::clip::instance_content_text_clip_members::InstanceContentTextClipVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::clip::instance_content_text_clip_members::InstanceContentTextClipVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: BaseClip.Data"]
  pub const BASE_BASE_CLIP_DATA_OFFSET: usize = 72;
  #[doc = "source-name: BaseClip.Data"]
  pub unsafe fn base_base_clip_data_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: BaseClip.List"]
  pub const BASE_BASE_CLIP_LIST_OFFSET: usize = 24;
  #[doc = "source-name: BaseClip.List"]  pub unsafe fn base_base_clip_list_ptr(&self) -> *const crate::native::client::system::scheduler::base::LinkedList__ffxivclientstructs_ffxiv_client_system_scheduler_clip_baseclip{
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: BaseClip.SchedulerState"]
  pub const BASE_BASE_CLIP_SCHEDULER_STATE_OFFSET: usize = 0;
  #[doc = "source-name: BaseClip.SchedulerState"]
  pub unsafe fn base_base_clip_scheduler_state_ptr(
    &self
  ) -> *const crate::native::client::system::scheduler::base::SchedulerState {
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_SCHEDULER_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentTextClip {
  #[doc = "source-name: BaseClip.VirtualTable"]
  pub const BASE_BASE_CLIP_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: BaseClip.VirtualTable"]
  pub unsafe fn base_base_clip_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::scheduler::clip::base_clip_members::BaseClipVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_BASE_CLIP_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::clip::InstanceContentTextClip {
  /// source-name: OpenOrUpdateTalkSubtitle
  /// Generated native callable for OpenOrUpdateTalkSubtitle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_or_update_talk_subtitle_80f5ce202c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_kind: i32,
    values: *mut crate::native::component::gui::AtkValue,
    value_count: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_80f5ce202c55>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::component::gui::AtkValue,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_kind, values, value_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::clip::InstanceContentTextClip {
  /// source-name: UpdateTalkSubtitleLayout
  /// Generated native callable for UpdateTalkSubtitleLayout.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_talk_subtitle_layout_7c7900729d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    scale_x: *mut f32,
    scale_y: *mut f32,
    position_y: *mut f32,
    position_x: *mut f32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c7900729d82>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut f32, *mut f32, *mut f32, *mut f32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, scale_x, scale_y, position_y, position_x) });
    }
  }
}