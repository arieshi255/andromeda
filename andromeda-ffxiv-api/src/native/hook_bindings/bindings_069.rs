//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_32cb88d0ca2cFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, i32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_32cb88d0ca2c {
  type Function = Binding_32cb88d0ca2cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_600df466b085Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentList,
  i16,
  *mut *const core::ffi::c_char,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_600df466b085 {
  type Function = Binding_600df466b085Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d68e8aa513caFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, u32, u8, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d68e8aa513ca {
  type Function = Binding_d68e8aa513caFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_700694fc2be1Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, u16, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_700694fc2be1 {
  type Function = Binding_700694fc2be1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e5ce2be61c3bFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, i16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e5ce2be61c3b {
  type Function = Binding_e5ce2be61c3bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_68da08c6253cFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, i16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_68da08c6253c {
  type Function = Binding_68da08c6253cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e8bd47b09dc0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentList,
  *mut crate::native::component::gui::AtkComponentListItemPopulator,
  *mut crate::native::component::gui::atk_component_list_members::ColumnNodeInfo,
  u8,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e8bd47b09dc0 {
  type Function = Binding_e8bd47b09dc0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b1f9c62e3166Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b1f9c62e3166 {
  type Function = Binding_b1f9c62e3166Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a25bbdbc8cebFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a25bbdbc8ceb {
  type Function = Binding_a25bbdbc8cebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d8650bb9c1d0Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d8650bb9c1d0 {
  type Function = Binding_d8650bb9c1d0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fcdf8deb1570Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentList) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fcdf8deb1570 {
  type Function = Binding_fcdf8deb1570Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8e5febea2865Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkComponentListItemPopulator,
    *mut crate::native::component::gui::AtkEventListener,
    Option<
      unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkEventListener,
        *mut crate::native::component::gui::atk_component_list_item_populator_members::ListItemInfo,
        *mut *mut crate::native::component::gui::AtkResNode
      ) -> ()
    >
  ) -> *mut crate::native::component::gui::AtkComponentListItemPopulator;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8e5febea2865 {
  type Function = Binding_8e5febea2865Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1cec16566660Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkComponentListItemPopulator,
    *mut crate::native::component::gui::AtkEventListener,
    Option<
      unsafe extern "win64" fn(
        *mut crate::native::component::gui::AtkEventListener,
        i32,
        *mut *mut crate::native::component::gui::AtkResNode,
        *mut crate::native::component::gui::AtkComponentListItemRenderer
      ) -> ()
    >
  ) -> *mut crate::native::component::gui::AtkComponentListItemPopulator;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1cec16566660 {
  type Function = Binding_1cec16566660Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c2334dc53902Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkComponentListItemRenderer
  ) -> *mut crate::native::component::gui::AtkComponentListItemRenderer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c2334dc53902 {
  type Function = Binding_c2334dc53902Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b28c8e199598Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentListItemRenderer,
  i32,
  u32,
  i32
) -> *mut crate::native::component::gui::AtkComponentDragDrop;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b28c8e199598 {
  type Function = Binding_b28c8e199598Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_93d4d01ee1a3Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentMap
) -> *mut crate::native::component::gui::AtkComponentMap;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_93d4d01ee1a3 {
  type Function = Binding_93d4d01ee1a3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f5899b0a481fFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentMap, f32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f5899b0a481f {
  type Function = Binding_f5899b0a481fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e740bb8e6ec6Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentMap, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e740bb8e6ec6 {
  type Function = Binding_e740bb8e6ec6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e4905401f947Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentMap, f32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e4905401f947 {
  type Function = Binding_e4905401f947Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ac89d0234cdfFn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkComponentNumericInput
  ) -> *mut crate::native::component::gui::AtkComponentNumericInput;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ac89d0234cdf {
  type Function = Binding_ac89d0234cdfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_12afee581e3aFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentNumericInput, i32, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_12afee581e3a {
  type Function = Binding_12afee581e3aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ed02e517dbddFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentNumericInput, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ed02e517dbdd {
  type Function = Binding_ed02e517dbddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8bc1cc126ffaFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentNumericInput) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8bc1cc126ffa {
  type Function = Binding_8bc1cc126ffaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bc5cd20991e0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentPortrait
) -> *mut crate::native::component::gui::AtkComponentPortrait;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bc5cd20991e0 {
  type Function = Binding_bc5cd20991e0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0f2f1cf65d2aFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentPreview
) -> *mut crate::native::component::gui::AtkCollisionNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0f2f1cf65d2a {
  type Function = Binding_0f2f1cf65d2aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2727df99df1fFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentPreview, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2727df99df1f {
  type Function = Binding_2727df99df1fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_12840f029425Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentPreview,
  *mut crate::native::client::graphics::kernel::Texture
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_12840f029425 {
  type Function = Binding_12840f029425Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eb29311d7583Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkComponentRadioButton
  ) -> *mut crate::native::component::gui::AtkComponentRadioButton;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eb29311d7583 {
  type Function = Binding_eb29311d7583Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_24d25728009bFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentRadioButton) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_24d25728009b {
  type Function = Binding_24d25728009bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d4d48435949cFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentScrollBar
)
  -> *mut crate::native::component::gui::AtkComponentScrollBar;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d4d48435949c {
  type Function = Binding_d4d48435949cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_68e52fb55b60Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentScrollBar,
  *mut crate::native::component::gui::AtkResNode,
  *mut crate::native::component::gui::AtkCollisionNode,
  u16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_68e52fb55b60 {
  type Function = Binding_68e52fb55b60Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1dcf34af0131Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentScrollBar,
  *mut crate::native::component::gui::AtkComponentNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1dcf34af0131 {
  type Function = Binding_1dcf34af0131Fn;
}
