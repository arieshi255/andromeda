// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct DawnContentData {
  pub __storage: [u8; 19952]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: ContentEntryCount"]
  pub const CONTENT_ENTRY_COUNT_OFFSET: usize = 0;
  #[doc = "source-name: ContentEntryCount"]
  pub unsafe fn content_entry_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ENTRY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ContentEntryCount"]
  pub unsafe fn set_content_entry_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_ENTRY_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: ExpansionCount"]
  pub const EXPANSION_COUNT_OFFSET: usize = 2;
  #[doc = "source-name: ExpansionCount"]
  pub unsafe fn expansion_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXPANSION_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ExpansionCount"]
  pub unsafe fn set_expansion_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXPANSION_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: SelectedContentEntry"]
  pub const SELECTED_CONTENT_ENTRY_OFFSET: usize = 1;
  #[doc = "source-name: SelectedContentEntry"]
  pub unsafe fn selected_content_entry(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CONTENT_ENTRY_OFFSET).cast())
  }
  #[doc = "source-name: SelectedContentEntry"]
  pub unsafe fn set_selected_content_entry(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CONTENT_ENTRY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: SelectedExpansion"]
  pub const SELECTED_EXPANSION_OFFSET: usize = 3;
  #[doc = "source-name: SelectedExpansion"]
  pub unsafe fn selected_expansion(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_EXPANSION_OFFSET).cast())
  }
  #[doc = "source-name: SelectedExpansion"]
  pub unsafe fn set_selected_expansion(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_EXPANSION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: _contentEntries"]
  pub const _CONTENT_ENTRIES_OFFSET: usize = 104;
  #[doc = "source-name: _contentEntries"]
  pub unsafe fn _content_entries(
    &self
  ) -> [crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry; 80] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CONTENT_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _contentEntries"]
  pub unsafe fn set__content_entries(
    &mut self,
    value: [crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry; 80]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CONTENT_ENTRIES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: _contentList"]
  pub const _CONTENT_LIST_OFFSET: usize = 19304;
  #[doc = "source-name: _contentList"]
  pub unsafe fn _content_list(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry; 80]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CONTENT_LIST_OFFSET).cast())
  }
  #[doc = "source-name: _contentList"]
  pub unsafe fn set__content_list(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry;
      80]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CONTENT_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DawnContentData {
  #[doc = "source-name: _expansions"]
  pub const _EXPANSIONS_OFFSET: usize = 8;
  #[doc = "source-name: _expansions"]
  pub unsafe fn _expansions(
    &self
  ) -> [crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EXPANSIONS_OFFSET).cast())
  }
  #[doc = "source-name: _expansions"]
  pub unsafe fn set__expansions(
    &mut self,
    value: [crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry; 6]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_EXPANSIONS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DawnContentEntry {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: LevelText"]
  pub level_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ContentFinderConditionId"]
  pub content_finder_condition_id: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: AvgItemLevel"]
  pub avg_item_level: u16,
  #[doc = "source-name: ItemLevelSync"]
  pub item_level_sync: u16,
  #[doc = "source-name: SortOrder"]
  pub sort_order: u16,
  #[doc = "source-name: DawnContentId"]
  pub dawn_content_id: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: MemberCount"]
  pub member_count: u8,
  #[doc = "source-name: ExVersion"]
  pub ex_version: u8,
  #[doc = "source-name: IsSideQuest"]
  pub is_side_quest: u8,
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: IsMemberSelectionAvailable"]
  pub is_member_selection_available: u8,
  #[doc = "source-name: IsTrustAvailable"]
  pub is_trust_available: u8,
  #[doc = "source-name: IsNotYetSupported"]
  pub is_not_yet_supported: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DawnExpansionEntry {
  #[doc = "source-name: ExVersion"]
  pub ex_version: u8,
  #[doc = "source-name: ListOffset"]
  pub list_offset: u8,
  #[doc = "source-name: ContentEntries"]
  pub content_entries: u8,
  pub __pad_0: [u8; 5],
  #[doc = "source-name: Name"]
  pub name: *const core::ffi::c_char
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnMemberData: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct DawnMemberData;
pub struct DawnMemberDataView<'a> {
  bytes: &'a [u8]
}
impl<'a> DawnMemberDataView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field CurrentMembersIndex at source offset 2; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnInterface.cs
impl<'a> DawnMemberDataView<'a> {
  pub fn current_members_index(&self) -> Option<u8> {
    let bytes = self.bytes.get(2..2 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DisplayMemberIndex at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnInterface.cs
impl<'a> DawnMemberDataView<'a> {
  pub fn display_member_index(&self) -> Option<u8> {
    let bytes = self.bytes.get(0..0 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MemberEntriesCount at source offset 3; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnInterface.cs
impl<'a> DawnMemberDataView<'a> {
  pub fn member_entries_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(3..3 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _memberCounts at source offset 5; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnInterface.cs
impl<'a> DawnMemberDataView<'a> {
  pub fn _member_counts(&self) -> Option<[u8; 80]> {
    let bytes = self.bytes.get(5..5 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _memberFlags at source offset 85; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnInterface.cs
impl<'a> DawnMemberDataView<'a> {
  pub fn _member_flags(&self) -> Option<[u8; 80]> {
    let bytes = self.bytes.get(85..85 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _members at source offset 168; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentDawnInterface.cs
impl<'a> DawnMemberDataView<'a> {
  pub fn _members(
    &self
  ) -> Option<[crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry; 960]> {
    let bytes = self.bytes.get(168..168 + 391680)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DawnMemberEntry {
  #[doc = "source-name: MemberId"]
  pub member_id: u8,
  #[doc = "source-name: _memberIdVariants"]
  pub _member_id_variants: [u8; 3],
  #[doc = "source-name: DefaultMemberId"]
  pub default_member_id: u8,
  #[doc = "source-name: Roles"]
  pub roles: u8,
  #[doc = "source-name: BlockedRoles"]
  pub blocked_roles: u8,
  #[doc = "source-name: ClassJob"]
  pub class_job: u8,
  #[doc = "source-name: _classJobVariants"]
  pub _class_job_variants: [u8; 3],
  #[doc = "source-name: ClassJobIcon"]
  pub class_job_icon: u8,
  #[doc = "source-name: _classJobIconVariants"]
  pub _class_job_icon_variants: [u8; 3],
  #[doc = "source-name: CurrentGlamour"]
  pub current_glamour: u8,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Level"]
  pub level: u16,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: Exp"]
  pub exp: u32,
  #[doc = "source-name: MaxExp"]
  pub max_exp: u32,
  #[doc = "source-name: _selectImages"]
  pub _select_images: [u32; 4],
  #[doc = "source-name: _portraitImages"]
  pub _portrait_images: [u32; 4],
  #[doc = "source-name: _glamourUnlocks"]
  pub _glamour_unlocks: [u32; 4],
  #[doc = "source-name: _glamours"]
  pub _glamours: [u8; 4],
  #[doc = "source-name: GlamourCount"]
  pub glamour_count: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: VoiceLine"]
  pub voice_line: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ClassName"]
  pub class_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ClassNameJapanese"]
  pub class_name_japanese: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct DawnPartyData {
  #[doc = "source-name: PlayerClassJobId"]
  pub player_class_job_id: u8,
  #[doc = "source-name: MemberCount"]
  pub member_count: u8,
  #[doc = "source-name: _partyMembers"]
  pub _party_members: [crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyMember; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct DawnPartyMember {
  #[doc = "source-name: MemberIndex"]
  pub member_index: u8,
  #[doc = "source-name: Role"]
  pub role: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData {
  /// source-name: AddMember
  /// Generated native callable for AddMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_member_7c4d42e232<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    member_index: u8,
    member: *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c4d42e2323b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8,
        *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, member_index, member) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData {
  /// source-name: CanAddMember
  /// Generated native callable for CanAddMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn can_add_member_e583b6782d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    member_index: u8,
    member: *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e583b6782dfd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8,
        *mut crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, member_index, member) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData {
  /// source-name: ClearParty
  /// Generated native callable for ClearParty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_party_781d8f62f7<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_781d8f62f744>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData {
  /// source-name: IsFull
  /// Generated native callable for IsFull.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_full_2473dfae3c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2473dfae3cce>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData {
  /// source-name: IsPartyMember
  /// Generated native callable for IsPartyMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_party_member_191743434b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    member_index: u8,
    out_role: *mut u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_191743434b53>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, *mut u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, member_index, out_role) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyData {
  /// source-name: RemoveMember
  /// Generated native callable for RemoveMember.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_member_4178093b70<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    member_index: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4178093b7029>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, member_index) });
    }
  }
}