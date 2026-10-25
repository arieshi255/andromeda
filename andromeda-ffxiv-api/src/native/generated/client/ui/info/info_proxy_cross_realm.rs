// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CrossRealmGroup {
  pub __storage: [u8; 840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossRealmGroup {
  #[doc = "source-name: GroupMemberCount"]
  pub const GROUP_MEMBER_COUNT_OFFSET: usize = 0;
  #[doc = "source-name: GroupMemberCount"]
  pub unsafe fn group_member_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUP_MEMBER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: GroupMemberCount"]
  pub unsafe fn set_group_member_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GROUP_MEMBER_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossRealmGroup {
  #[doc = "source-name: _groupMembers"]
  pub const _GROUP_MEMBERS_OFFSET: usize = 8;
  #[doc = "source-name: _groupMembers"]
  pub unsafe fn _group_members(&self) -> [crate::native::client::ui::info::CrossRealmMember; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GROUP_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _groupMembers"]
  pub unsafe fn set__group_members(&mut self, value: [crate::native::client::ui::info::CrossRealmMember; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_GROUP_MEMBERS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrossRealmMember {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: Level"]
  pub level: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: HomeWorld"]
  pub home_world: i16,
  #[doc = "source-name: CurrentWorld"]
  pub current_world: i16,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  pub __pad_5: [u8; 5],
  #[doc = "source-name: NameOverride"]
  pub name_override: *const core::ffi::c_char,
  #[doc = "source-name: MemberIndex"]
  pub member_index: u8,
  #[doc = "source-name: GroupIndex"]
  pub group_index: u8,
  pub __pad_6: [u8; 1],
  #[doc = "source-name: IsPartyLeader"]
  pub is_party_leader: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyCrossRealm {
  pub __storage: [u8; 6744]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: GroupCount"]
  pub const GROUP_COUNT_OFFSET: usize = 1158;
  #[doc = "source-name: GroupCount"]
  pub unsafe fn group_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUP_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: GroupCount"]
  pub unsafe fn set_group_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GROUP_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: InfoProxyInterface"]
  pub const INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn info_proxy_interface(&self) -> crate::native::client::ui::info::InfoProxyInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn set_info_proxy_interface(&mut self, value: crate::native::client::ui::info::InfoProxyInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: IsCrossRealm"]
  pub const IS_CROSS_REALM_OFFSET: usize = 1160;
  #[doc = "source-name: IsCrossRealm"]
  pub unsafe fn is_cross_realm(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_CROSS_REALM_OFFSET).cast())
  }
  #[doc = "source-name: IsCrossRealm"]
  pub unsafe fn set_is_cross_realm(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_CROSS_REALM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: IsInAllianceRaid"]
  pub const IS_IN_ALLIANCE_RAID_OFFSET: usize = 1161;
  #[doc = "source-name: IsInAllianceRaid"]
  pub unsafe fn is_in_alliance_raid(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_IN_ALLIANCE_RAID_OFFSET).cast())
  }
  #[doc = "source-name: IsInAllianceRaid"]
  pub unsafe fn set_is_in_alliance_raid(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_IN_ALLIANCE_RAID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: IsInCrossRealmParty"]
  pub const IS_IN_CROSS_REALM_PARTY_OFFSET: usize = 1163;
  #[doc = "source-name: IsInCrossRealmParty"]
  pub unsafe fn is_in_cross_realm_party(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_IN_CROSS_REALM_PARTY_OFFSET).cast())
  }
  #[doc = "source-name: IsInCrossRealmParty"]
  pub unsafe fn set_is_in_cross_realm_party(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_IN_CROSS_REALM_PARTY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: IsPartyLeader"]
  pub const IS_PARTY_LEADER_OFFSET: usize = 1162;
  #[doc = "source-name: IsPartyLeader"]
  pub unsafe fn is_party_leader(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_PARTY_LEADER_OFFSET).cast())
  }
  #[doc = "source-name: IsPartyLeader"]
  pub unsafe fn set_is_party_leader(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_PARTY_LEADER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: LocalPlayerGroupIndex"]
  pub const LOCAL_PLAYER_GROUP_INDEX_OFFSET: usize = 1157;
  #[doc = "source-name: LocalPlayerGroupIndex"]
  pub unsafe fn local_player_group_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOCAL_PLAYER_GROUP_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LocalPlayerGroupIndex"]
  pub unsafe fn set_local_player_group_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOCAL_PLAYER_GROUP_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_cross_realm_members::InfoProxyCrossRealmVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_cross_realm_members::InfoProxyCrossRealmVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: _crossRealmGroups"]
  pub const _CROSS_REALM_GROUPS_OFFSET: usize = 1176;
  #[doc = "source-name: _crossRealmGroups"]
  pub unsafe fn _cross_realm_groups(&self) -> [crate::native::client::ui::info::CrossRealmGroup; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CROSS_REALM_GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: _crossRealmGroups"]
  pub unsafe fn set__cross_realm_groups(&mut self, value: [crate::native::client::ui::info::CrossRealmGroup; 6]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CROSS_REALM_GROUPS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub const BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub unsafe fn base_info_proxy_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub const BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub unsafe fn base_info_proxy_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCrossRealm {
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_interface_members::InfoProxyInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: GetGroupIndex
  /// Generated native callable for GetGroupIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_group_index_103725979f<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    group: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_103725979fd2>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(group) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: GetGroupMember
  /// Generated native callable for GetGroupMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_group_member_54327f0c43<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    member_index: u32,
    group_index: i32
  ) -> Result<*mut crate::native::client::ui::info::CrossRealmMember, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_54327f0c43e1>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        i32
      )
        -> *mut crate::native::client::ui::info::CrossRealmMember =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(member_index, group_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: GetGroupMemberCount
  /// Generated native callable for GetGroupMemberCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_group_member_count_769bdea8fe<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    group_index: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_769bdea8fe47>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(group_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: GetMemberByContentId
  /// Generated native callable for GetMemberByContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_member_by_content_id_d998f3c991<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64
  ) -> Result<*mut crate::native::client::ui::info::CrossRealmMember, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d998f3c99179>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u64
      )
        -> *mut crate::native::client::ui::info::CrossRealmMember =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(content_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: GetMemberByEntityId
  /// Generated native callable for GetMemberByEntityId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_member_by_entity_id_116e945e6c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32
  ) -> Result<*mut crate::native::client::ui::info::CrossRealmMember, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_116e945e6c1d>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32
      )
        -> *mut crate::native::client::ui::info::CrossRealmMember =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(entity_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: GetPartyMemberCount
  /// Generated native callable for GetPartyMemberCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_party_member_count_50f9c676df<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_50f9c676df7a>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: IsAllianceRaid
  /// Generated native callable for IsAllianceRaid.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_alliance_raid_9e1d008e78<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9e1d008e788d>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: IsContentIdInParty
  /// Generated native callable for IsContentIdInParty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_content_id_in_party_66dbdc9d88<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_66dbdc9d889f>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u64) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(content_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: IsCrossRealmParty
  /// Generated native callable for IsCrossRealmParty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_cross_realm_party_7978c74c54<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7978c74c5472>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: IsLocalPlayerInParty
  /// Generated native callable for IsLocalPlayerInParty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_local_player_in_party_2c332682db<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2c332682db06>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: IsLocalPlayerPartyLeader
  /// Generated native callable for IsLocalPlayerPartyLeader.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_local_player_party_leader_1ab2dc6391<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1ab2dc6391f8>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyCrossRealm {
  /// source-name: ReceiveListing
  /// Generated native callable for ReceiveListing.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn receive_listing_e61db01e25<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e61db01e25ae>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}