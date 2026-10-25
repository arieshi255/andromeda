// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InputDeviceManager {
  #[doc = "source-name: PadDevice"]
  pub pad_device: *mut crate::native::client::system::input::PadDevice,
  #[doc = "source-name: MouseDevice"]
  pub mouse_device: *mut crate::native::client::system::input::MouseDevice,
  #[doc = "source-name: KeyboardDevice"]
  pub keyboard_device: *mut crate::native::client::system::input::KeyboardDevice,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: VibrationControl"]
  pub vibration_control: *mut crate::native::client::system::input::VibrationControl,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::input::InputDeviceManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_66cbb1411a<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_66cbb1411a64>()?;
    __andromeda_prepared.revalidate(context)
  }
}