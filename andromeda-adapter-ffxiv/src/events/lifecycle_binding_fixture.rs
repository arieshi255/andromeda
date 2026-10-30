//! Genuine metadata→generated wrapper→independent C native preflight.
use super::integration_tests::export;
use andromeda_common::services::{CommonServices, VerifiedNativeIdentity};
use andromeda_ffxiv_api::native::{
  client::ui::agent::{AgentGameEvent, AgentInterface},
  component::gui::{AtkEventListener, AtkEventType},
  lifecycle_bindings::{hooks::*, metadata::*},
  support::*
};
use windows::{Win32::System::LibraryLoader::LoadLibraryW, core::PCWSTR};

#[test]
#[ignore = "requires independent lifecycle binding DLL"]
fn selected_static_table_prepares_initialize_without_fabricated_receiver() {
  use andromeda_ffxiv_api::native::{
    addon_initialization::*,
    binding_metadata::{Binding_b1b8f47102d5 as Initialize, entries_026::ENTRY_b1b8f47102d5},
    hook_bindings::component::gui::atk_unit_base::initialize_b1b8f47102Fn as InitializeFn
  };
  let path = std::env::var("ANDROMEDA_LIFECYCLE_BINDING_DLL").unwrap();
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let _module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.unwrap();
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0xe733, "lifecycle-bindings.dll").unwrap();
  let entries = Box::leak(Box::new([ENTRY_b7d2467b214c, ENTRY_b1b8f47102d5]));
  let profile = BindingProfile::new(0xe733, entries);
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: 0xe733,
      module_id: 0x4646_585f_4d41_494e,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(0xe733, module.clone(), identity, &profile)
    .unwrap();
  let c = unsafe { NativeExecutionContext::new(&provider) };
  let object =
    unsafe { export::<unsafe extern "C" fn() -> u64>(metadata.handle, b"initialization_binding_object\0")() };
  assert_ne!(object, 0);
  let table = unsafe { export::<unsafe extern "C" fn() -> u64>(metadata.handle, b"addon_initialization_table\0")() };
  let setups = unsafe { export::<unsafe extern "C" fn() -> u32>(metadata.handle, b"initialization_binding_setups\0") };
  let data = c.prepare_data::<Binding_b7d2467b214c>().unwrap();
  assert_eq!(data.revalidate(&c).unwrap().unwrap().address(), table);
  let hook = c.prepare_table_hook::<Initialize, Binding_b7d2467b214c>().unwrap();
  hook.validate_for::<Initialize>(&c).unwrap();
  let f: InitializeFn = unsafe { std::mem::transmute_copy(&hook.revalidate(&c).unwrap()) };
  unsafe { f(object as *mut _) };
  assert_eq!(unsafe { setups() }, 1);
  assert!(
    c.prepare_table_hook::<Binding_b7d2467b214c, Binding_b7d2467b214c>()
      .is_err()
  );
  assert!(c.prepare_hook::<Binding_b7d2467b214c>(None).is_err());
  assert!(c.prepare_table_hook::<Initialize, Initialize>().is_err());
  let mut short_entry = ENTRY_b7d2467b214c;
  if let BindingRoute::Static(ref mut route) = short_entry.route {
    route.length = 8;
  }
  let short_profile = BindingProfile::new(0xe734, Box::leak(Box::new([short_entry, ENTRY_b1b8f47102d5])));
  let short_identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: 0xe734,
      module_id: 0x4646_585f_4d41_494e,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let short_provider = services
    .native_provider(
      0xe734,
      services
        .open_module_retained(0xe734, "lifecycle-bindings.dll")
        .unwrap()
        .1,
      short_identity,
      &short_profile
    )
    .unwrap();
  let short_context = unsafe { NativeExecutionContext::new(&short_provider) };
  assert!(matches!(
    short_context.prepare_table_hook::<Initialize, Binding_b7d2467b214c>(),
    Err(ContextError::VtableSlotOverflow)
  ));
  drop(hook);
  drop(data);
  provider.admission().close();
  assert!(c.prepare_table_hook::<Initialize, Binding_b7d2467b214c>().is_err());
  assert_eq!(unsafe { setups() }, 1);
  println!(
    "ADDON_INITIALIZATION_BINDING_BODY_DONE data=592 slot=41 receiver=real_c_object setup=once short_table=blocked data_not_code=blocked revoke=blocked"
  );
}
#[test]
#[ignore = "requires independent lifecycle binding DLL"]
fn actual_selected_wrappers_and_enum_hook_types_call_c_originals() {
  let path = std::env::var("ANDROMEDA_LIFECYCLE_BINDING_DLL").unwrap();
  let wide = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
  let _module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.unwrap();
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0xe732, "lifecycle-bindings.dll").unwrap();
  let profile = BindingProfile::new(0xe732, LIFECYCLE_ENTRIES);
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: 0xe732,
      module_id: 0x4646_585f_4d41_494e,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services.native_provider(0xe732, module, identity, &profile).unwrap();
  let c = unsafe { NativeExecutionContext::new(&provider) };
  let object = unsafe { export::<unsafe extern "C" fn(u32) -> u64>(metadata.handle, b"lifecycle_binding_object\0") };
  let probe = unsafe { export::<unsafe extern "C" fn(*mut u64)>(metadata.handle, b"lifecycle_binding_probe\0") };
  let agent = unsafe { object(0) } as *mut AgentInterface;
  let listener = unsafe { object(1) } as *mut AtkEventListener;
  let mut event = [0u64; 8];
  let mut data = [0u64; 8];
  unsafe { AgentInterface::on_game_event_a307cf4948(agent, &c, AgentGameEvent::from_raw(-77)) }.unwrap();
  unsafe {
    AtkEventListener::receive_event_7d5cf48eaa(
      listener,
      &c,
      AtkEventType::from_raw(0x81),
      -123,
      event.as_mut_ptr().cast(),
      data.as_mut_ptr().cast()
    )
  }
  .unwrap();
  let mut generated = [0; 8];
  unsafe { probe(generated.as_mut_ptr()) };
  assert_eq!(
    generated,
    [
      1,
      (-77i32) as u32 as u64,
      agent as u64,
      1,
      0x81,
      (-123i32) as u32 as u64,
      event.as_ptr() as u64,
      data.as_ptr() as u64
    ]
  );
  struct WrongEnum;
  impl Binding for WrongEnum {
    const SPEC: BindingSpec = BindingSpec::new(
      ID_a307cf494866,
      BindingKind::Virtual,
      AbiContract::new(
        CallingConvention::Win64,
        ReceiverPlacement::FirstArgument,
        HiddenReturn::None,
        &[ValueCarrier::Integer(8)],
        ValueCarrier::Void
      ),
      LAYOUT_a307cf494866
    );
  }
  assert!(
    c.prepare::<WrongEnum>(agent as u64).is_err(),
    "compiled enum-carrier mutation rejected before native invocation"
  );
  let game = c.prepare_hook::<Binding_a307cf494866>(Some(agent as u64)).unwrap();
  let f: Binding_a307cf494866Fn = unsafe { std::mem::transmute_copy(&game.revalidate(&c).unwrap()) };
  unsafe { f(agent, (-99i32) as u32) };
  let receive = c.prepare_hook::<Binding_7d5cf48eaa6a>(Some(listener as u64)).unwrap();
  let f: Binding_7d5cf48eaa6aFn = unsafe { std::mem::transmute_copy(&receive.revalidate(&c).unwrap()) };
  unsafe {
    f(
      listener,
      0xfe,
      (-321i32) as u32,
      event.as_mut_ptr().cast(),
      data.as_mut_ptr().cast()
    )
  };
  let mut seen = [0; 8];
  unsafe { probe(seen.as_mut_ptr()) };
  assert_eq!(
    seen,
    [
      2,
      (-99i32) as u32 as u64,
      agent as u64,
      2,
      0xfe,
      (-321i32) as u32 as u64,
      event.as_ptr() as u64,
      data.as_ptr() as u64
    ]
  );
  provider.admission().close();
  assert!(unsafe { AgentInterface::on_game_event_a307cf4948(agent, &c, AgentGameEvent::from_raw(1)) }.is_err());
  let mut closed = [0; 8];
  unsafe { probe(closed.as_mut_ptr()) };
  assert_eq!(closed, seen);
  println!(
    "LIFECYCLE_BINDINGS_NATIVE_BODY_DONE wrappers=2 hooks=2 enum_bits=32,8 signed_and_pointer_args=preserved original_receivers=verified revoke=blocked"
  );
}
