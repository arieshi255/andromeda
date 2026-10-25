// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyCrossWorldLinkshell {
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub info_proxy_invited_interface: crate::native::client::ui::info::InfoProxyInvitedInterface,
  pub __pad_0: [u8; 32],
  #[doc = "source-name: NumInvites"]
  pub num_invites: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Unk30"]
  pub unk30: u8,
  pub __pad_2: [u8; 7],
  #[doc = "source-name: InvitedName"]
  pub invited_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkString0"]
  pub unk_string0: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _crossWorldLinkshells"]
  pub _cross_world_linkshells:
    [crate::native::client::ui::info::info_proxy_cross_world_linkshell_members::CrossWorldLinkshellEntry; 8],
  pub __tail: [u8; 7712]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossWorldLinkshell {
  /// source-name: GetCrossworldLinkshellName
  /// Generated native callable for GetCrossworldLinkshellName.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_crossworld_linkshell_name_7a2cddd6a3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7a2cddd6a3de>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::system::string::Utf8String =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}