// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoModule {
  pub __pad_0: [u8; 6520],
  #[doc = "source-name: _infoProxies"]
  pub _info_proxies: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_info_infoproxyinterface; 35],
  #[doc = "source-name: LocalContentId"]
  pub local_content_id: u64,
  #[doc = "source-name: LocalCharName"]
  pub local_char_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkString1"]
  pub unk_string1: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkString2"]
  pub unk_string2: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkString3"]
  pub unk_string3: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: OnlineStatusFlags"]
  pub online_status_flags: u64,
  pub __tail: [u8; 56]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InfoProxyId(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: Blacklist"]
  pub const BLACKLIST: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: CatalogSearch"]
  pub const CATALOG_SEARCH: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: Chat"]
  pub const CHAT: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: Circle"]
  pub const CIRCLE: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: CircleFinder"]
  pub const CIRCLE_FINDER: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: CircleList"]
  pub const CIRCLE_LIST: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: ContentMember"]
  pub const CONTENT_MEMBER: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: CrossRealmParty"]
  pub const CROSS_REALM_PARTY: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: CrossWorldLinkshell"]
  pub const CROSS_WORLD_LINKSHELL: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: CrossWorldLinkshellMember"]
  pub const CROSS_WORLD_LINKSHELL_MEMBER: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: Detail"]
  pub const DETAIL: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FreeCompany"]
  pub const FREE_COMPANY: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FreeCompanyCreate"]
  pub const FREE_COMPANY_CREATE: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FreeCompanyInvite"]
  pub const FREE_COMPANY_INVITE: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FreeCompanyMember"]
  pub const FREE_COMPANY_MEMBER: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FreeCompanyMemberMji"]
  pub const FREE_COMPANY_MEMBER_MJI: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FriendList"]
  pub const FRIEND_LIST: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: FriendListMji"]
  pub const FRIEND_LIST_MJI: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: ItemSearch"]
  pub const ITEM_SEARCH: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: Letter"]
  pub const LETTER: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: Linkshell"]
  pub const LINKSHELL: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: LinkshellMember"]
  pub const LINKSHELL_MEMBER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: NoviceNetwork"]
  pub const NOVICE_NETWORK: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: NoviceNetworkMember"]
  pub const NOVICE_NETWORK_MEMBER: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: NoviceNetworkMentor"]
  pub const NOVICE_NETWORK_MENTOR: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: PartyInvite"]
  pub const PARTY_INVITE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: PartyMember"]
  pub const PARTY_MEMBER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: PartyMemberMji"]
  pub const PARTY_MEMBER_MJI: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  #[doc = "source-name: PlayerSearch"]
  pub const PLAYER_SEARCH: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyId {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoModule {
  /// source-name: GetLocalContentId
  /// Generated native callable for GetLocalContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_local_content_id_2f9a64cb79<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u64, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2f9a64cb795c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u64 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoModule {
  /// source-name: IsInCrossWorldDuty
  /// Generated native callable for IsInCrossWorldDuty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_cross_world_duty_5856d2ac94<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5856d2ac940b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoModule {
  /// source-name: IsOnlineStatusSet
  /// Generated native callable for IsOnlineStatusSet.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_online_status_set_b2e7d13fc6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b2e7d13fc609>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoModule {
  /// source-name: SetOnlineStatusFlags
  /// Generated native callable for SetOnlineStatusFlags.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_online_status_flags_378bd817ad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    flags: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_378bd817ad39>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, flags) });
    }
  }
}