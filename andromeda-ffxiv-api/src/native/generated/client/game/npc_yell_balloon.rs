// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NpcYellBalloon {
  #[doc = "source-name: Text"]
  pub text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Character"]
  pub character: *mut crate::native::client::game::character::Character,
  #[doc = "source-name: PlayTimer"]
  pub play_timer: f32,
  #[doc = "source-name: DelayTime"]
  pub delay_time: f32,
  #[doc = "source-name: State"]
  pub state: crate::native::client::game::NpcYellBalloonState,
  #[doc = "source-name: CloseType"]
  pub close_type: crate::native::client::game::NpcYellBalloonCloseType,
  #[doc = "source-name: ParentBone"]
  pub parent_bone: u8,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::NpcYellBalloonFlags,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NpcYellBalloonCloseType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonCloseType {
  #[doc = "source-name: HoldOpen"]
  pub const HOLD_OPEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonCloseType {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonCloseType {
  #[doc = "source-name: ReducedCloseChecks"]
  pub const REDUCED_CLOSE_CHECKS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonCloseType {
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
pub struct NpcYellBalloonFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonFlags {
  #[doc = "source-name: IgnoreRangeCheck"]
  pub const IGNORE_RANGE_CHECK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonFlags {
  #[doc = "source-name: PrintToLog"]
  pub const PRINT_TO_LOG: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonFlags {
  #[doc = "source-name: SoftOpen"]
  pub const SOFT_OPEN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonFlags {
  #[doc = "source-name: Valid"]
  pub const VALID: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NpcYellBalloonState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonState {
  #[doc = "source-name: Activating"]
  pub const ACTIVATING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonState {
  #[doc = "source-name: Active"]
  pub const ACTIVE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonState {
  #[doc = "source-name: Inactive"]
  pub const INACTIVE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonState {
  #[doc = "source-name: Waiting"]
  pub const WAITING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NpcYellBalloonState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::NpcYellBalloon {
  /// source-name: CloseBalloon
  /// Generated native callable for CloseBalloon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn close_balloon_80ca2d8152<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_80ca2d8152f6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}