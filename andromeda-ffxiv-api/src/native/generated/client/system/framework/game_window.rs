// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameWindow {
  #[doc = "source-name: ArgumentCount"]
  pub argument_count: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Arguments"]
  pub arguments: *mut *const core::ffi::c_char,
  #[doc = "source-name: FrameDeltaTime"]
  pub frame_delta_time: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: WindowHandle"]
  pub window_handle: isize,
  #[doc = "source-name: WindowWidth"]
  pub window_width: i32,
  #[doc = "source-name: WindowHeight"]
  pub window_height: i32,
  #[doc = "source-name: LastWindowPosX"]
  pub last_window_pos_x: i32,
  #[doc = "source-name: LastWindowPosY"]
  pub last_window_pos_y: i32,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: Borderless"]
  pub borderless: u8,
  pub __pad_3: [u8; 38],
  #[doc = "source-name: MinWidth"]
  pub min_width: i32,
  #[doc = "source-name: MinHeight"]
  pub min_height: i32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::GameWindow {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_5a2edf4bc6<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_5a2edf4bc69f>()?;
    __andromeda_prepared.revalidate(context)
  }
}