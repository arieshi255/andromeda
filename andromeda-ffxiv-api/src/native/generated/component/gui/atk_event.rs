// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkEvent {
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Target"]
  pub target: *mut crate::native::component::gui::AtkEventTarget,
  #[doc = "source-name: Listener"]
  pub listener: *mut crate::native::component::gui::AtkEventListener,
  #[doc = "source-name: Param"]
  pub param: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: NextEvent"]
  pub next_event: *mut crate::native::component::gui::AtkEvent,
  #[doc = "source-name: State"]
  pub state: crate::native::component::gui::AtkEventState,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AtkEventState {
  #[doc = "source-name: EventType"]
  pub event_type: crate::native::component::gui::AtkEventType,
  #[doc = "source-name: ReturnFlags"]
  pub return_flags: u8,
  #[doc = "source-name: StateFlags"]
  pub state_flags: crate::native::component::gui::AtkEventStateFlags,
  #[doc = "source-name: UnkFlags3"]
  pub unk_flags3: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkEventStateFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: Handled"]
  pub const HANDLED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: HasReturnFlags"]
  pub const HAS_RETURN_FLAGS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: IsGlobalEvent"]
  pub const IS_GLOBAL_EVENT: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: Pooled"]
  pub const POOLED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: SuppressViewportDispatch"]
  pub const SUPPRESS_VIEWPORT_DISPATCH: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: Unk7"]
  pub const UNK7: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
  #[doc = "source-name: ViewportDispatchSuppressed"]
  pub const VIEWPORT_DISPATCH_SUPPRESSED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventStateFlags {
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
pub struct AtkEventType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ButtonClick"]
  pub const BUTTON_CLICK: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ButtonPress"]
  pub const BUTTON_PRESS: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ButtonRelease"]
  pub const BUTTON_RELEASE: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ChildAddonAttached"]
  pub const CHILD_ADDON_ATTACHED: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DialogueClose"]
  pub const DIALOGUE_CLOSE: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DialogueSubmit"]
  pub const DIALOGUE_SUBMIT: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropBegin"]
  pub const DRAG_DROP_BEGIN: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropCanAcceptCheck"]
  pub const DRAG_DROP_CAN_ACCEPT_CHECK: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropClick"]
  pub const DRAG_DROP_CLICK: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropDiscard"]
  pub const DRAG_DROP_DISCARD: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropEnd"]
  pub const DRAG_DROP_END: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropInsert"]
  pub const DRAG_DROP_INSERT: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropInsertAttempt"]
  pub const DRAG_DROP_INSERT_ATTEMPT: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropRollOut"]
  pub const DRAG_DROP_ROLL_OUT: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: DragDropRollOver"]
  pub const DRAG_DROP_ROLL_OVER: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: FocusStart"]
  pub const FOCUS_START: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: FocusStop"]
  pub const FOCUS_STOP: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: IconTextClick"]
  pub const ICON_TEXT_CLICK: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: IconTextRollOut"]
  pub const ICON_TEXT_ROLL_OUT: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: IconTextRollOver"]
  pub const ICON_TEXT_ROLL_OVER: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: InputBaseInputReceived"]
  pub const INPUT_BASE_INPUT_RECEIVED: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: InputNavigation"]
  pub const INPUT_NAVIGATION: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: InputReceived"]
  pub const INPUT_RECEIVED: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: LinkMouseClick"]
  pub const LINK_MOUSE_CLICK: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: LinkMouseOut"]
  pub const LINK_MOUSE_OUT: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: LinkMouseOver"]
  pub const LINK_MOUSE_OVER: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListButtonPress"]
  pub const LIST_BUTTON_PRESS: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemClick"]
  pub const LIST_ITEM_CLICK: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemDoubleClick"]
  pub const LIST_ITEM_DOUBLE_CLICK: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemHighlight"]
  pub const LIST_ITEM_HIGHLIGHT: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemPadDragDropBegin"]
  pub const LIST_ITEM_PAD_DRAG_DROP_BEGIN: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemPadDragDropEnd"]
  pub const LIST_ITEM_PAD_DRAG_DROP_END: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemPadDragDropInsert"]
  pub const LIST_ITEM_PAD_DRAG_DROP_INSERT: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemRollOut"]
  pub const LIST_ITEM_ROLL_OUT: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemRollOver"]
  pub const LIST_ITEM_ROLL_OVER: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ListItemSelect"]
  pub const LIST_ITEM_SELECT: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseClick"]
  pub const MOUSE_CLICK: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseDoubleClick"]
  pub const MOUSE_DOUBLE_CLICK: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseDown"]
  pub const MOUSE_DOWN: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseMove"]
  pub const MOUSE_MOVE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseOut"]
  pub const MOUSE_OUT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseOver"]
  pub const MOUSE_OVER: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseUp"]
  pub const MOUSE_UP: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: MouseWheel"]
  pub const MOUSE_WHEEL: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: RawInputData"]
  pub const RAW_INPUT_DATA: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: Resize"]
  pub const RESIZE: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: SliderReleased"]
  pub const SLIDER_RELEASED: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: SliderValueUpdate"]
  pub const SLIDER_VALUE_UPDATE: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: TimelineActiveLabelChanged"]
  pub const TIMELINE_ACTIVE_LABEL_CHANGED: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: TimerEnd"]
  pub const TIMER_END: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: TimerStart"]
  pub const TIMER_START: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: TimerTick"]
  pub const TIMER_TICK: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: TweenComplete"]
  pub const TWEEN_COMPLETE: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: TweenProgress"]
  pub const TWEEN_PROGRESS: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: UnregisterAll"]
  pub const UNREGISTER_ALL: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: ValueUpdate"]
  pub const VALUE_UPDATE: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: WindowChangeScale"]
  pub const WINDOW_CHANGE_SCALE: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: WindowRollOut"]
  pub const WINDOW_ROLL_OUT: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  #[doc = "source-name: WindowRollOver"]
  pub const WINDOW_ROLL_OVER: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkEventType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkEvent {
  /// source-name: SetEventIsHandled
  /// Generated native callable for SetEventIsHandled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_event_is_handled_747ee3d72b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    suppress_viewport_dispatch: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_747ee3d72b44>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, suppress_viewport_dispatch) });
    }
  }
}