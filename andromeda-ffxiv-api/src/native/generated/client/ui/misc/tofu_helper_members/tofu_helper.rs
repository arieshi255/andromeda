// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuHelperData {
  #[doc = "source-name: ReceivedBoard"]
  pub received_board: crate::native::client::ui::misc::TofuBoardOverview,
  #[doc = "source-name: ReceivedRealTimeBoard"]
  pub received_real_time_board: crate::native::client::ui::misc::TofuBoardOverview,
  pub __pad_0: [u8; 1880],
  #[doc = "source-name: TofuShareData"]
  pub tofu_share_data: crate::native::client::ui::misc::TofuShareData
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// source-name: HandleSharePacket
  /// Generated native callable for HandleSharePacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_share_packet_98816c2254<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: *mut crate::native::client::system::string::Utf8String,
    packet: *mut core::ffi::c_void
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_98816c225475>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut core::ffi::c_void
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// source-name: SaveBoardAndPlaySound
  /// Generated native callable for SaveBoardAndPlaySound.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn save_board_and_play_sound_597e2b684c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet_data: *mut crate::native::client::game::network::TofuStartSharingPacket,
    board_info: *mut crate::native::client::ui::misc::TofuPackedBoard,
    board_index_in_shared_folder: u32,
    total_boards_in_shared_folder: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_597e2b684cb1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::network::TofuStartSharingPacket,
        *mut crate::native::client::ui::misc::TofuPackedBoard,
        u32,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          packet_data,
          board_info,
          board_index_in_shared_folder,
          total_boards_in_shared_folder
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// source-name: SendVerificationPacket
  /// Generated native callable for SendVerificationPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_verification_packet_160bb04878<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    target_content_id: u64,
    board_index_in_shared_folder: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_160bb04878a4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, target_content_id, board_index_in_shared_folder)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// source-name: ShowSharedNotification
  /// Generated native callable for ShowSharedNotification.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn show_shared_notification_ad34f8acdb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    is_not_real_time_sharing: u8,
    open_notif: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ad34f8acdb7f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, is_not_real_time_sharing, open_notif) });
    }
  }
}