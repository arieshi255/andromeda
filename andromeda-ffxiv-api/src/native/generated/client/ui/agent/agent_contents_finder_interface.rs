// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentContentsFinderInterface {
  pub __storage: [u8; 2176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: AgentContentsFinder"]
  pub const AGENT_CONTENTS_FINDER_OFFSET: usize = 0;
  #[doc = "source-name: AgentContentsFinder"]
  pub unsafe fn agent_contents_finder(&self) -> *mut crate::native::client::ui::agent::AgentContentsFinder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_CONTENTS_FINDER_OFFSET).cast())
  }
  #[doc = "source-name: AgentContentsFinder"]
  pub unsafe fn set_agent_contents_finder(
    &mut self,
    value: *mut crate::native::client::ui::agent::AgentContentsFinder
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_CONTENTS_FINDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> *mut crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: *mut crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: ContentFinderConditionTransientSheet"]
  pub const CONTENT_FINDER_CONDITION_TRANSIENT_SHEET_OFFSET: usize = 2120;
  #[doc = "source-name: ContentFinderConditionTransientSheet"]
  pub unsafe fn content_finder_condition_transient_sheet(
    &self
  ) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_TRANSIENT_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentFinderConditionTransientSheet"]
  pub unsafe fn set_content_finder_condition_transient_sheet(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheet
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_TRANSIENT_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: ContentFinderConditionTransientSheetWaiter"]
  pub const CONTENT_FINDER_CONDITION_TRANSIENT_SHEET_WAITER_OFFSET: usize = 2144;
  #[doc = "source-name: ContentFinderConditionTransientSheetWaiter"]
  pub unsafe fn content_finder_condition_transient_sheet_waiter(
    &self
  ) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_TRANSIENT_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentFinderConditionTransientSheetWaiter"]
  pub unsafe fn set_content_finder_condition_transient_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_TRANSIENT_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: Description"]
  pub const DESCRIPTION_OFFSET: usize = 16;
  #[doc = "source-name: Description"]
  pub unsafe fn description(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_OFFSET).cast())
  }
  #[doc = "source-name: Description"]
  pub unsafe fn set_description(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DESCRIPTION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: EventKind"]
  pub const EVENT_KIND_OFFSET: usize = 8;
  #[doc = "source-name: EventKind"]
  pub unsafe fn event_kind(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_KIND_OFFSET).cast())
  }
  #[doc = "source-name: EventKind"]
  pub unsafe fn set_event_kind(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: ExcelSheetWaiterContentFinderConditionTransient"]
  pub const EXCEL_SHEET_WAITER_CONTENT_FINDER_CONDITION_TRANSIENT_OFFSET: usize = 2144;
  #[doc = "source-name: ExcelSheetWaiterContentFinderConditionTransient"]
  pub unsafe fn excel_sheet_waiter_content_finder_condition_transient(&self) -> isize {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXCEL_SHEET_WAITER_CONTENT_FINDER_CONDITION_TRANSIENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExcelSheetWaiterContentFinderConditionTransient"]
  pub unsafe fn set_excel_sheet_waiter_content_finder_condition_transient(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_SHEET_WAITER_CONTENT_FINDER_CONDITION_TRANSIENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: ExcelSheetWaiterInstanceContent"]
  pub const EXCEL_SHEET_WAITER_INSTANCE_CONTENT_OFFSET: usize = 2136;
  #[doc = "source-name: ExcelSheetWaiterInstanceContent"]
  pub unsafe fn excel_sheet_waiter_instance_content(&self) -> isize {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXCEL_SHEET_WAITER_INSTANCE_CONTENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExcelSheetWaiterInstanceContent"]
  pub unsafe fn set_excel_sheet_waiter_instance_content(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_SHEET_WAITER_INSTANCE_CONTENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: ExcelSheetWaiterInstanceContentRewardItem"]
  pub const EXCEL_SHEET_WAITER_INSTANCE_CONTENT_REWARD_ITEM_OFFSET: usize = 2152;
  #[doc = "source-name: ExcelSheetWaiterInstanceContentRewardItem"]
  pub unsafe fn excel_sheet_waiter_instance_content_reward_item(&self) -> isize {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXCEL_SHEET_WAITER_INSTANCE_CONTENT_REWARD_ITEM_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExcelSheetWaiterInstanceContentRewardItem"]
  pub unsafe fn set_excel_sheet_waiter_instance_content_reward_item(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_SHEET_WAITER_INSTANCE_CONTENT_REWARD_ITEM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: InstanceContentRewardItemSheet"]
  pub const INSTANCE_CONTENT_REWARD_ITEM_SHEET_OFFSET: usize = 2128;
  #[doc = "source-name: InstanceContentRewardItemSheet"]
  pub unsafe fn instance_content_reward_item_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSTANCE_CONTENT_REWARD_ITEM_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InstanceContentRewardItemSheet"]
  pub unsafe fn set_instance_content_reward_item_sheet(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheet
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_REWARD_ITEM_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: InstanceContentRewardItemSheetWaiter"]
  pub const INSTANCE_CONTENT_REWARD_ITEM_SHEET_WAITER_OFFSET: usize = 2152;
  #[doc = "source-name: InstanceContentRewardItemSheetWaiter"]
  pub unsafe fn instance_content_reward_item_sheet_waiter(
    &self
  ) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSTANCE_CONTENT_REWARD_ITEM_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InstanceContentRewardItemSheetWaiter"]
  pub unsafe fn set_instance_content_reward_item_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_REWARD_ITEM_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: InstanceContentSheet"]
  pub const INSTANCE_CONTENT_SHEET_OFFSET: usize = 2112;
  #[doc = "source-name: InstanceContentSheet"]
  pub unsafe fn instance_content_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE_CONTENT_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: InstanceContentSheet"]
  pub unsafe fn set_instance_content_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: InstanceContentSheetWaiter"]
  pub const INSTANCE_CONTENT_SHEET_WAITER_OFFSET: usize = 2136;
  #[doc = "source-name: InstanceContentSheetWaiter"]
  pub unsafe fn instance_content_sheet_waiter(&self) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSTANCE_CONTENT_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InstanceContentSheetWaiter"]
  pub unsafe fn set_instance_content_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: Rewards"]
  pub const REWARDS_OFFSET: usize = 120;
  #[doc = "source-name: Rewards"]
  pub unsafe fn rewards(
    &self
  ) -> crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARDS_OFFSET).cast())
  }
  #[doc = "source-name: Rewards"]
  pub unsafe fn set_rewards(
    &mut self,
    value: crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsContainer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REWARDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: SelectedDutyId"]
  pub const SELECTED_DUTY_ID_OFFSET: usize = 2160;
  #[doc = "source-name: SelectedDutyId"]
  pub unsafe fn selected_duty_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_DUTY_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedDutyId"]
  pub unsafe fn set_selected_duty_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_DUTY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: Unk878"]
  pub const UNK878_OFFSET: usize = 2168;
  #[doc = "source-name: Unk878"]
  pub unsafe fn unk878(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK878_OFFSET).cast())
  }
  #[doc = "source-name: Unk878"]
  pub unsafe fn set_unk878(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK878_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: Unk879"]
  pub const UNK879_OFFSET: usize = 2169;
  #[doc = "source-name: Unk879"]
  pub unsafe fn unk879(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK879_OFFSET).cast())
  }
  #[doc = "source-name: Unk879"]
  pub unsafe fn set_unk879(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK879_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: Unk87A"]
  pub const UNK87A_OFFSET: usize = 2170;
  #[doc = "source-name: Unk87A"]
  pub unsafe fn unk87a(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK87A_OFFSET).cast())
  }
  #[doc = "source-name: Unk87A"]
  pub unsafe fn set_unk87a(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK87A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinderInterface {
  #[doc = "source-name: _unkMaxReceivedRewardValues"]
  pub const _UNK_MAX_RECEIVED_REWARD_VALUES_OFFSET: usize = 2164;
  #[doc = "source-name: _unkMaxReceivedRewardValues"]
  pub unsafe fn _unk_max_received_reward_values(&self) -> [i8; 4] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_UNK_MAX_RECEIVED_REWARD_VALUES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _unkMaxReceivedRewardValues"]
  pub unsafe fn set__unk_max_received_reward_values(&mut self, value: [i8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_UNK_MAX_RECEIVED_REWARD_VALUES_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinderInterface {
  /// source-name: GetMaxReceivedRewardCount
  /// Generated native callable for GetMaxReceivedRewardCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_max_received_reward_count_2d33689fb9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2d33689fb965>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinderInterface {
  /// source-name: GetReceivedRewardCount
  /// Generated native callable for GetReceivedRewardCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_received_reward_count_54326e45b7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_54326e45b728>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinderInterface {
  /// source-name: LoadContentFinderCondition
  /// Generated native callable for LoadContentFinderCondition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_content_finder_condition_4a6f9e79c2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4a6f9e79c2f3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, row_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinderInterface {
  /// source-name: LoadContentRoulette
  /// Generated native callable for LoadContentRoulette.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_content_roulette_6bdae5d931<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6bdae5d931da>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, row_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinderInterface {
  /// source-name: LoadInstanceContent
  /// Generated native callable for LoadInstanceContent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_instance_content_69e8468718<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_69e846871894>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, row_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinderInterface {
  /// source-name: SetAgent
  /// Generated native callable for SetAgent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_agent_0597fb967b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    agent: *mut crate::native::client::ui::agent::AgentInterface,
    event_kind: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0597fb967b43>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::agent::AgentInterface,
        u64
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, agent, event_kind) });
    }
  }
}