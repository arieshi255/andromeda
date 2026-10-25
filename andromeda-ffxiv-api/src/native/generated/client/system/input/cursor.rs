// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Cursor {
  pub __pad_0: [u8; 9],
  #[doc = "source-name: UseSoftwareCursor"]
  pub use_software_cursor: u8,
  #[doc = "source-name: SoftwareCursorScale"]
  pub software_cursor_scale: u8,
  #[doc = "source-name: IsCursorVisible"]
  pub is_cursor_visible: u8,
  #[doc = "source-name: MouseNotCpatured"]
  pub mouse_not_cpatured: u8,
  #[doc = "source-name: IsCursorOutsideViewPort"]
  pub is_cursor_outside_view_port: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: ActiveCursorType"]
  pub active_cursor_type: u32,
  pub __pad_2: [u8; 412],
  #[doc = "source-name: _cursorHandles"]
  pub _cursor_handles: [u64; 16],
  pub __pad_3: [u8; 8],
  #[doc = "source-name: _cursorNames"]
  pub _cursor_names: [*const core::ffi::c_char; 16],
  pub __pad_4: [u8; 8],
  #[doc = "source-name: HardwareCursorSize"]
  pub hardware_cursor_size: i32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: SoftwareCursorTexture"]
  pub software_cursor_texture: *mut crate::native::client::system::resource::handle::TextureResourceHandle,
  pub __pad_6: [u8; 152],
  #[doc = "source-name: ShowSoftwareCursorTrajectory"]
  pub show_software_cursor_trajectory: u8,
  pub __pad_7: [u8; 7],
  #[doc = "source-name: UseOsHardwareCursor"]
  pub use_os_hardware_cursor: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::input::Cursor {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_cbb0da1a84<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_cbb0da1a8408>()?;
    __andromeda_prepared.revalidate(context)
  }
}