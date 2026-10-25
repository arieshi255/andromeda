// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SteamApi {
  pub __storage: [u8; 1232]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: AuthSessionTicketResponseCallback"]
  pub const AUTH_SESSION_TICKET_RESPONSE_CALLBACK_OFFSET: usize = 1184;
  #[doc = "source-name: AuthSessionTicketResponseCallback"]
  pub unsafe fn auth_session_ticket_response_callback(
    &self
  ) -> crate::native::component::steam_api::callbacks::AuthSessionTicketResponseCallback {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AUTH_SESSION_TICKET_RESPONSE_CALLBACK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AuthSessionTicketResponseCallback"]
  pub unsafe fn set_auth_session_ticket_response_callback(
    &mut self,
    value: crate::native::component::steam_api::callbacks::AuthSessionTicketResponseCallback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AUTH_SESSION_TICKET_RESPONSE_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: AuthTicket"]
  pub const AUTH_TICKET_OFFSET: usize = 1068;
  #[doc = "source-name: AuthTicket"]
  pub unsafe fn auth_ticket(
    &self
  ) -> crate::native::component::steam_api::steam_types_members::AuthSessionTicketResponse {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AUTH_TICKET_OFFSET).cast())
  }
  #[doc = "source-name: AuthTicket"]
  pub unsafe fn set_auth_ticket(
    &mut self,
    value: crate::native::component::steam_api::steam_types_members::AuthSessionTicketResponse
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AUTH_TICKET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: AuthTicketPresent"]
  pub const AUTH_TICKET_PRESENT_OFFSET: usize = 1064;
  #[doc = "source-name: AuthTicketPresent"]
  pub unsafe fn auth_ticket_present(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AUTH_TICKET_PRESENT_OFFSET).cast())
  }
  #[doc = "source-name: AuthTicketPresent"]
  pub unsafe fn set_auth_ticket_present(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AUTH_TICKET_PRESENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: FloatingGamepadTextInputDismissedCallback"]
  pub const FLOATING_GAMEPAD_TEXT_INPUT_DISMISSED_CALLBACK_OFFSET: usize = 1200;
  #[doc = "source-name: FloatingGamepadTextInputDismissedCallback"]
  pub unsafe fn floating_gamepad_text_input_dismissed_callback(
    &self
  ) -> crate::native::component::steam_api::callbacks::FloatingGamepadTextInputDismissedCallback {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FLOATING_GAMEPAD_TEXT_INPUT_DISMISSED_CALLBACK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FloatingGamepadTextInputDismissedCallback"]
  pub unsafe fn set_floating_gamepad_text_input_dismissed_callback(
    &mut self,
    value: crate::native::component::steam_api::callbacks::FloatingGamepadTextInputDismissedCallback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FLOATING_GAMEPAD_TEXT_INPUT_DISMISSED_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: GamepadTextInputDismissedCallback"]
  pub const GAMEPAD_TEXT_INPUT_DISMISSED_CALLBACK_OFFSET: usize = 1216;
  #[doc = "source-name: GamepadTextInputDismissedCallback"]
  pub unsafe fn gamepad_text_input_dismissed_callback(
    &self
  ) -> crate::native::component::steam_api::callbacks::GamepadTextInputDismissedCallback {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GAMEPAD_TEXT_INPUT_DISMISSED_CALLBACK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GamepadTextInputDismissedCallback"]
  pub unsafe fn set_gamepad_text_input_dismissed_callback(
    &mut self,
    value: crate::native::component::steam_api::callbacks::GamepadTextInputDismissedCallback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GAMEPAD_TEXT_INPUT_DISMISSED_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: PersonaNamePtr"]
  pub const PERSONA_NAME_PTR_OFFSET: usize = 1056;
  #[doc = "source-name: PersonaNamePtr"]
  pub unsafe fn persona_name_ptr(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PERSONA_NAME_PTR_OFFSET).cast())
  }
  #[doc = "source-name: PersonaNamePtr"]
  pub unsafe fn set_persona_name_ptr(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PERSONA_NAME_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: SteamApiInitialized"]
  pub const STEAM_API_INITIALIZED_OFFSET: usize = 1032;
  #[doc = "source-name: SteamApiInitialized"]
  pub unsafe fn steam_api_initialized(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEAM_API_INITIALIZED_OFFSET).cast())
  }
  #[doc = "source-name: SteamApiInitialized"]
  pub unsafe fn set_steam_api_initialized(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STEAM_API_INITIALIZED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: SteamAppId"]
  pub const STEAM_APP_ID_OFFSET: usize = 1040;
  #[doc = "source-name: SteamAppId"]
  pub unsafe fn steam_app_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEAM_APP_ID_OFFSET).cast())
  }
  #[doc = "source-name: SteamAppId"]
  pub unsafe fn set_steam_app_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STEAM_APP_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: SteamLocalUserId"]
  pub const STEAM_LOCAL_USER_ID_OFFSET: usize = 1044;
  #[doc = "source-name: SteamLocalUserId"]
  pub unsafe fn steam_local_user_id(&self) -> crate::native::component::steam_api::steam_types_members::CSteamId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEAM_LOCAL_USER_ID_OFFSET).cast())
  }
  #[doc = "source-name: SteamLocalUserId"]
  pub unsafe fn set_steam_local_user_id(
    &mut self,
    value: crate::native::component::steam_api::steam_types_members::CSteamId
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STEAM_LOCAL_USER_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: TimeSinceLastCallbackRun"]
  pub const TIME_SINCE_LAST_CALLBACK_RUN_OFFSET: usize = 1036;
  #[doc = "source-name: TimeSinceLastCallbackRun"]
  pub unsafe fn time_since_last_callback_run(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TIME_SINCE_LAST_CALLBACK_RUN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TimeSinceLastCallbackRun"]
  pub unsafe fn set_time_since_last_callback_run(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TIME_SINCE_LAST_CALLBACK_RUN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: VirtualKeyboardEnteredText"]
  pub const VIRTUAL_KEYBOARD_ENTERED_TEXT_OFFSET: usize = 1080;
  #[doc = "source-name: VirtualKeyboardEnteredText"]
  pub unsafe fn virtual_keyboard_entered_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::VIRTUAL_KEYBOARD_ENTERED_TEXT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: VirtualKeyboardEnteredText"]
  pub unsafe fn set_virtual_keyboard_entered_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VIRTUAL_KEYBOARD_ENTERED_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SteamApi {
  #[doc = "source-name: VirtualKeyboardOpened"]
  pub const VIRTUAL_KEYBOARD_OPENED_OFFSET: usize = 1076;
  #[doc = "source-name: VirtualKeyboardOpened"]
  pub unsafe fn virtual_keyboard_opened(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_KEYBOARD_OPENED_OFFSET).cast())
  }
  #[doc = "source-name: VirtualKeyboardOpened"]
  pub unsafe fn set_virtual_keyboard_opened(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VIRTUAL_KEYBOARD_OPENED_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::SteamApi {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_2d34c9cf01<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::steam_api::SteamApi, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2d34c9cf0194>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::component::steam_api::SteamApi =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::SteamApi {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_a0593378ad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a0593378ad66>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::SteamApi {
  /// source-name: GetSteamServerTime
  /// Generated native callable for GetSteamServerTime.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_steam_server_time_d0b8b7165a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d0b8b7165a7f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::SteamApi {
  /// source-name: IsRunningOnSteamDeck
  /// Generated native callable for IsRunningOnSteamDeck.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_running_on_steam_deck_fdec200197<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fdec2001971f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::SteamApi {
  /// source-name: ShowFloatingGamepadTextInput
  /// Generated native callable for ShowFloatingGamepadTextInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn show_floating_gamepad_text_input_933cf445dc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    field_x_position: i32,
    field_y_position: i32,
    text_field_width: i32,
    text_field_height: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_933cf445dcb4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, i32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          field_x_position,
          field_y_position,
          text_field_width,
          text_field_height
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::steam_api::SteamApi {
  /// source-name: ShowGamepadTextInput
  /// Generated native callable for ShowGamepadTextInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn show_gamepad_text_input_f401bf5995<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    max_chars: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f401bf5995da>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, max_chars) });
    }
  }
}