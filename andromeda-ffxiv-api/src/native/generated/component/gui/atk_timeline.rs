// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTimeline {
  #[doc = "source-name: Resource"]
  pub resource: *mut crate::native::component::gui::AtkTimelineResource,
  #[doc = "source-name: LabelResource"]
  pub label_resource: *mut crate::native::component::gui::AtkTimelineResource,
  #[doc = "source-name: ActiveAnimation"]
  pub active_animation: *mut crate::native::component::gui::AtkTimelineAnimation,
  #[doc = "source-name: OwnerNode"]
  pub owner_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FrameTime"]
  pub frame_time: f32,
  #[doc = "source-name: ParentFrameTime"]
  pub parent_frame_time: f32,
  #[doc = "source-name: LabelFrameIdxDuration"]
  pub label_frame_idx_duration: u16,
  #[doc = "source-name: LabelEndFrameIdx"]
  pub label_end_frame_idx: u16,
  #[doc = "source-name: ActiveLabelId"]
  pub active_label_id: u16,
  #[doc = "source-name: Mask"]
  pub mask: crate::native::component::gui::AtkTimelineMask,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::component::gui::AtkTimelineFlags
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkTimelineFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineFlags {
  #[doc = "source-name: IsAnimated"]
  pub const IS_ANIMATED: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineFlags {
  #[doc = "source-name: UnknownFlag"]
  pub const UNKNOWN_FLAG: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineFlags {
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
pub struct AtkTimelineJumpBehavior(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineJumpBehavior {
  #[doc = "source-name: Initialize"]
  pub const INITIALIZE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineJumpBehavior {
  #[doc = "source-name: LoopForever"]
  pub const LOOP_FOREVER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineJumpBehavior {
  #[doc = "source-name: PlayOnce"]
  pub const PLAY_ONCE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineJumpBehavior {
  #[doc = "source-name: Start"]
  pub const START: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineJumpBehavior {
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
pub struct AtkTimelineMask(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: ActiveLabel"]
  pub const ACTIVE_LABEL: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: Alpha"]
  pub const ALPHA: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: NodeTint"]
  pub const NODE_TINT: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: Position"]
  pub const POSITION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: Rotation"]
  pub const ROTATION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: Scale"]
  pub const SCALE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: VendorSpecific1"]
  pub const VENDOR_SPECIFIC1: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  #[doc = "source-name: VendorSpecific2"]
  pub const VENDOR_SPECIFIC2: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineMask {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTimeline {
  /// source-name: UpdateChildTimelines
  /// Generated native callable for UpdateChildTimelines.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_child_timelines_c8cad30123<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    frame_time: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c8cad3012361>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, frame_time) });
    }
  }
}