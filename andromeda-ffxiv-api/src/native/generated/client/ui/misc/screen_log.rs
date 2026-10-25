// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ScreenLog {
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ScreenLogEntry {
  #[doc = "source-name: ScreenLogKind"]
  pub screen_log_kind: i32,
  #[doc = "source-name: SourceRelation"]
  pub source_relation: crate::native::client::ui::misc::ScreenLogRelationKind,
  #[doc = "source-name: TargetRelation"]
  pub target_relation: crate::native::client::ui::misc::ScreenLogRelationKind,
  #[doc = "source-name: Option"]
  pub option: u8,
  #[doc = "source-name: ActionKind"]
  pub action_kind: u8,
  #[doc = "source-name: ActionId"]
  pub action_id: u32,
  #[doc = "source-name: Value1"]
  pub value1: i32,
  #[doc = "source-name: Value2"]
  pub value2: i32,
  #[doc = "source-name: Value3"]
  pub value3: i32,
  #[doc = "source-name: Timestamp"]
  pub timestamp: u64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ScreenLogOption(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  #[doc = "source-name: Blocked"]
  pub const BLOCKED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  #[doc = "source-name: Default"]
  pub const DEFAULT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  #[doc = "source-name: Parried"]
  pub const PARRIED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  #[doc = "source-name: PercentageIncrease"]
  pub const PERCENTAGE_INCREASE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  #[doc = "source-name: Resisted"]
  pub const RESISTED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogOption {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ScreenLogRelationKind(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogRelationKind {
  #[doc = "source-name: Enemy"]
  pub const ENEMY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogRelationKind {
  #[doc = "source-name: LocalPlayer"]
  pub const LOCAL_PLAYER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogRelationKind {
  #[doc = "source-name: Other"]
  pub const OTHER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogRelationKind {
  #[doc = "source-name: PartyMember"]
  pub const PARTY_MEMBER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenLogRelationKind {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ScreenLog {
  /// source-name: AddLootedItemScreenLogMessage
  /// Generated native callable for AddLootedItemScreenLogMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_looted_item_screen_log_message_cc62e5f5a9<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    quantity: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cc62e5f5a9f3>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(item_id, quantity) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ScreenLog {
  /// source-name: AddScreenLogEntry
  /// Generated native callable for AddScreenLogEntry.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_screen_log_entry_2612b0e709<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    queue: *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry,
    entry: *mut crate::native::client::ui::misc::ScreenLogEntry
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2612b0e709e2>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry,
        *mut crate::native::client::ui::misc::ScreenLogEntry
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(queue, entry) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ScreenLog {
  /// source-name: AddScreenLogMessage
  /// Generated native callable for AddScreenLogMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_screen_log_message_1bed76da7e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    target: *mut crate::native::client::game::character::Character,
    screen_log_kind: i32,
    value: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1bed76da7e0f>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::client::game::character::Character,
        i32,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(target, screen_log_kind, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::ScreenLog {
  /// source-name: ConvertLogMessageIdToScreenLogKind
  /// Generated native callable for ConvertLogMessageIdToScreenLogKind.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn convert_log_message_id_to_screen_log_kind_d9e0b0029d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    log_message_id: i32,
    out_option: *mut i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d9e0b0029d36>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(i32, *mut i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(log_message_id, out_option) });
    }
  }
}