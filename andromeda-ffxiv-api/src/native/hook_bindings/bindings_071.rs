//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2ab10c5458adFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentWindow
) -> *mut crate::native::component::gui::AtkComponentWindow;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2ab10c5458ad {
  type Function = Binding_2ab10c5458adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_007bbee8eedcFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkCounterNode, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_007bbee8eedc {
  type Function = Binding_007bbee8eedcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2682eaba7ac2Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkCounterNode) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2682eaba7ac2 {
  type Function = Binding_2682eaba7ac2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4f8288c23b83Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkCursor) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4f8288c23b83 {
  type Function = Binding_4f8288c23b83Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c78d6b312d98Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkCursor, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c78d6b312d98 {
  type Function = Binding_c78d6b312d98Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d7cf29f6a184Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkCursor) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d7cf29f6a184 {
  type Function = Binding_d7cf29f6a184Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c6e0df493907Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkDragDropInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c6e0df493907 {
  type Function = Binding_c6e0df493907Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_37e87ae2c27fFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkDragDropInterface
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_37e87ae2c27f {
  type Function = Binding_37e87ae2c27fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_60d86f375edbFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkDragDropInterface
) -> *mut crate::native::component::gui::AtkComponentNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_60d86f375edb {
  type Function = Binding_60d86f375edbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a053456cfcfdFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkDragDropInterface
) -> *mut crate::native::component::gui::AtkComponentBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a053456cfcfd {
  type Function = Binding_a053456cfcfdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1e0e4164ce85Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkDragDropInterface
  ) -> *mut crate::native::component::gui::AtkDragDropPayloadContainer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1e0e4164ce85 {
  type Function = Binding_1e0e4164ce85Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6fa75d8de604Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkDragDropInterface, *mut f32, *mut f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6fa75d8de604 {
  type Function = Binding_6fa75d8de604Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5f78f8edf2f0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkDragDropInterface,
  *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5f78f8edf2f0 {
  type Function = Binding_5f78f8edf2f0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9a24f4e39cf4Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkDragDropInterface,
  *mut crate::native::component::gui::AtkComponentNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9a24f4e39cf4 {
  type Function = Binding_9a24f4e39cf4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_560fcf3e4885Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkDragDropManager, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_560fcf3e4885 {
  type Function = Binding_560fcf3e4885Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a7936862e3cbFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkDragDropManager, u8, u8, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a7936862e3cb {
  type Function = Binding_a7936862e3cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a5980492e026Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkDragDropManager,
  *mut crate::native::component::gui::AtkDragDropInterface,
  i16,
  i16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a5980492e026 {
  type Function = Binding_a5980492e026Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e619d1d36297Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkDragDropPayloadContainer) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e619d1d36297 {
  type Function = Binding_e619d1d36297Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_747ee3d72b44Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkEvent, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_747ee3d72b44 {
  type Function = Binding_747ee3d72b44Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4de64f9bc715Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkEventDispatcher,
  *mut crate::native::component::gui::atk_event_dispatcher_members::Event
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4de64f9bc715 {
  type Function = Binding_4de64f9bc715Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_302ad1ed6520Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkEventDispatcher,
  *mut crate::native::component::gui::AtkEvent
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_302ad1ed6520 {
  type Function = Binding_302ad1ed6520Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5cf5d919a4c7Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkEventListener,
  u8
) -> *mut crate::native::component::gui::AtkEventListener;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5cf5d919a4c7 {
  type Function = Binding_5cf5d919a4c7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f137ede4cc41Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkEventManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f137ede4cc41 {
  type Function = Binding_f137ede4cc41Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8e19d6f3a7f6Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkExternalInterface,
  *mut crate::native::component::gui::AtkValue,
  u32,
  u32,
  *mut crate::native::component::gui::AtkValue
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8e19d6f3a7f6 {
  type Function = Binding_8e19d6f3a7f6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e9e6e4c10548Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkExternalInterface,
  *mut crate::native::component::gui::AtkValue,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e9e6e4c10548 {
  type Function = Binding_e9e6e4c10548Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_48202c9ae893Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkFontAnalyzerBase,
  *mut *mut u8,
  *mut crate::native::component::gui::AtkFontAnalyzerState
) -> *mut u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_48202c9ae893 {
  type Function = Binding_48202c9ae893Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e78157cb1df3Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkFontCodeModule, *mut u8, i32, i32, *mut i32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e78157cb1df3 {
  type Function = Binding_e78157cb1df3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bb2ffa28bc75Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkFontCodeModule,
  i32,
  i32,
  *mut u8,
  *mut u8,
  u8
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bb2ffa28bc75 {
  type Function = Binding_bb2ffa28bc75Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_71c2f3c9b2b6Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkFontManager, u16) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_71c2f3c9b2b6 {
  type Function = Binding_71c2f3c9b2b6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c955a61cfcd2Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::atk_font_manager_members::FontSet,
    u32,
    *mut crate::native::component::gui::atk_font_manager_members::Font
  ) -> *mut crate::native::component::gui::atk_font_manager_members::Glyph;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c955a61cfcd2 {
  type Function = Binding_c955a61cfcd2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_291eb4d27a70Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::atk_font_manager_members::FontSet,
    u8
  ) -> *mut crate::native::component::gui::atk_font_manager_members::Font;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_291eb4d27a70 {
  type Function = Binding_291eb4d27a70Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fb9b676ba8bbFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkFontManager) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fb9b676ba8bb {
  type Function = Binding_fb9b676ba8bbFn;
}
