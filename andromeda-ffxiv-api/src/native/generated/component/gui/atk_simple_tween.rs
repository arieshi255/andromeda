// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkSimpleTween {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: Animations"]
  pub const ANIMATIONS_OFFSET: usize = 32;
  #[doc = "source-name: Animations"]
  pub unsafe fn animations(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_gui_simpletweenanimation {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATIONS_OFFSET).cast())
  }
  #[doc = "source-name: Animations"]
  pub unsafe fn set_animations(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_component_gui_simpletweenanimation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ANIMATIONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: AtkEventTarget"]
  pub const ATK_EVENT_TARGET_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget"]
  pub unsafe fn atk_event_target(&self) -> crate::native::component::gui::AtkEventTarget {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventTarget"]
  pub unsafe fn set_atk_event_target(&mut self, value: crate::native::component::gui::AtkEventTarget) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: CurrentTimestamp"]
  pub const CURRENT_TIMESTAMP_OFFSET: usize = 24;
  #[doc = "source-name: CurrentTimestamp"]
  pub unsafe fn current_timestamp(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTimestamp"]
  pub unsafe fn set_current_timestamp(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 28;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: EasingFactor"]
  pub const EASING_FACTOR_OFFSET: usize = 72;
  #[doc = "source-name: EasingFactor"]
  pub unsafe fn easing_factor(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EASING_FACTOR_OFFSET).cast())
  }
  #[doc = "source-name: EasingFactor"]
  pub unsafe fn set_easing_factor(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EASING_FACTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: Event"]
  pub const EVENT_OFFSET: usize = 64;
  #[doc = "source-name: Event"]
  pub unsafe fn event(&self) -> *mut crate::native::component::gui::AtkEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_OFFSET).cast())
  }
  #[doc = "source-name: Event"]
  pub unsafe fn set_event(&mut self, value: *mut crate::native::component::gui::AtkEvent) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: EventManager"]
  pub const EVENT_MANAGER_OFFSET: usize = 64;
  #[doc = "source-name: EventManager"]
  pub unsafe fn event_manager(&self) -> crate::native::component::gui::AtkEventManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: EventManager"]
  pub unsafe fn set_event_manager(&mut self, value: crate::native::component::gui::AtkEventManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 56;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: Node"]
  pub const NODE_OFFSET: usize = 16;
  #[doc = "source-name: Node"]
  pub unsafe fn node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_OFFSET).cast())
  }
  #[doc = "source-name: Node"]
  pub unsafe fn set_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 8;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::component::gui::SimpleTweenState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::component::gui::SimpleTweenState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_simple_tween_members::AtkSimpleTweenVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_simple_tween_members::AtkSimpleTweenVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkSimpleTween {
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub const BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub unsafe fn base_atk_event_target_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_target_members::AtkEventTargetVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SimpleTweenAnimation {
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::component::gui::SimpleTweenAnimation,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::component::gui::SimpleTweenAnimation,
  #[doc = "source-name: Type"]
  pub type_: crate::native::component::gui::SimpleTweenValueType,
  #[doc = "source-name: StartValue"]
  pub start_value: f32,
  #[doc = "source-name: Delta"]
  pub delta: f32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SimpleTweenState(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenState {
  #[doc = "source-name: Complete"]
  pub const COMPLETE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenState {
  #[doc = "source-name: Tweening"]
  pub const TWEENING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenState {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SimpleTweenValue {
  #[doc = "source-name: Type"]
  pub type_: crate::native::component::gui::SimpleTweenValueType,
  #[doc = "source-name: Value"]
  pub value: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SimpleTweenValueType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: Alpha"]
  pub const ALPHA: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: Height"]
  pub const HEIGHT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: NodeText"]
  pub const NODE_TEXT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: Scale"]
  pub const SCALE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: ScaleX"]
  pub const SCALE_X: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: ScaleY"]
  pub const SCALE_Y: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: Width"]
  pub const WIDTH: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: X"]
  pub const X: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  #[doc = "source-name: Y"]
  pub const Y: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimpleTweenValueType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkSimpleTween {
  /// source-name: Clear
  /// Generated native callable for Clear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_7d704eea46<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7d704eea46cf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkSimpleTween {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_673cb576e5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkSimpleTween, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_673cb576e5ff>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::component::gui::AtkSimpleTween =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkSimpleTween {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_8cac63f825<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::component::gui::AtkSimpleTween, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8cac63f825f6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      ) -> *mut crate::native::component::gui::AtkSimpleTween =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkSimpleTween {
  /// source-name: Execute
  /// Generated native callable for Execute.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_c892425c0c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c892425c0c11>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkSimpleTween {
  /// source-name: Prepare
  /// Generated native callable for Prepare.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn prepare_15b0654866<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    duration: i32,
    node: *mut crate::native::component::gui::AtkResNode,
    values: *mut crate::native::component::gui::SimpleTweenValue,
    value_count: u32,
    easing_factor: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_15b0654866b5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::component::gui::AtkResNode,
        *mut crate::native::component::gui::SimpleTweenValue,
        u32,
        f32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, duration, node, values, value_count, easing_factor)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkSimpleTween {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_3827b11a2a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3827b11a2a3f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, delta) });
    }
  }
}