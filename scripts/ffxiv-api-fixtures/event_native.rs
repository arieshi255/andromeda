//! Included only in the complete generated candidate crate by the fixture runner.
//! The fixture owns the callback lifetime, as a native caller does. It does not
//! add a new lifetime policy to the production provider or claim game execution.
use crate::native::application::network::LogoutCallbackInterface;
use crate::native::application::network::logout_callback_interface_members::LogoutParams;
use crate::native::candidate_metadata::{self, Binding_21b1ff199ed6, Binding_5798e28e9281, Binding_bd062a609896};
use crate::native::client::system::framework::Framework;
use crate::native::client::ui::agent::{AgentId, AgentLobbyAddressView, AgentModule};
use crate::native::support::{
  Admission, AdmissionGuard, BindingEntry, BindingProfile, CallError, ContextError, ModuleIdentity,
  NativeExecutionContext, NativeProvider, ProviderError, Signature, TargetDomain
};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

#[repr(C)]
#[derive(Default, Debug, PartialEq, Eq)]
struct Observed {
  tick_receiver: usize,
  agent_receiver: usize,
  logout_receiver: usize,
  params_address: usize,
  tick_calls: u32,
  agent_calls: u32,
  logout_calls: u32,
  invalid_calls: u32,
  agent_id: u32,
  logout_type: i32,
  logout_code: i32,
  null_params: u32
}

#[link(name = "ffxiv_event_native", kind = "static")]
unsafe extern "C" {
  fn event_fixture_reset() -> i32;
  fn event_fixture_enter() -> i32;
  fn event_fixture_leave();
  fn event_fixture_replace() -> i32;
  fn event_fixture_retire() -> i32;
  fn event_fixture_null_slot();
  fn event_fixture_framework() -> usize;
  fn event_fixture_agent_module() -> usize;
  fn event_fixture_lobby() -> usize;
  fn event_fixture_tick() -> usize;
  fn event_fixture_get_agent() -> usize;
  fn event_fixture_logout() -> usize;
  fn event_fixture_signature(kind: u32) -> usize;
  fn event_fixture_observed(output: *mut Observed);
  fn event_fixture_callable_thread() -> i32;
  fn event_fixture_readable(address: usize, length: usize) -> i32;
  fn event_fixture_executable(address: usize) -> i32;
}

// A test-only model of a synchronous native callback. Neither this lease nor
// any native pointer is handed to the deferred plugin-delivery path.
struct CallbackScope(PhantomData<Rc<()>>);
impl CallbackScope {
  fn enter() -> Self {
    assert_eq!(unsafe { event_fixture_enter() }, 1);
    Self(PhantomData)
  }
}
impl Drop for CallbackScope {
  fn drop(&mut self) {
    unsafe { event_fixture_leave() };
  }
}

static ENTRIES: [BindingEntry; 4] = [
  candidate_metadata::ENTRY_5798e28e9281,
  candidate_metadata::ENTRY_bd062a609896,
  candidate_metadata::ENTRY_21b1ff199ed6,
  crate::native::binding_metadata::entries_000::ENTRY_aaf5ef350894
];
static PROFILE: BindingProfile = BindingProfile::new(0xe7e0_0001, &ENTRIES);

struct Provider {
  generation: AtomicU64,
  admission: Admission
}
impl Provider {
  fn new() -> Self {
    PROFILE.validate().unwrap();
    Self {
      generation: AtomicU64::new(1),
      admission: Admission::new()
    }
  }
}
impl NativeProvider for Provider {
  fn identity(&self) -> ModuleIdentity {
    ModuleIdentity {
      profile_id: PROFILE.profile_id,
      module_id: 0x4646_585f_4d41_494e,
      image_base: 1,
      image_size: u32::MAX as u64
    }
  }
  fn generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }
  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    if !self.is_readable(address, output.len() as u64) {
      return Err(ProviderError::ReadFailed);
    }
    unsafe { core::ptr::copy_nonoverlapping(address as *const u8, output.as_mut_ptr(), output.len()) };
    Ok(())
  }
  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    // Deterministic controlled fixture route resolution, not production scan proof.
    for kind in 0..2 {
      let address = unsafe { event_fixture_signature(kind) } as u64;
      if !self.is_readable(address, signature.bytes().len() as u64) {
        continue;
      }
      let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, signature.bytes().len()) };
      if signature.matches(bytes) {
        return Ok(vec![address]);
      }
    }
    Err(ProviderError::ScanFailed)
  }
  fn is_readable(&self, address: u64, length: u64) -> bool {
    unsafe { event_fixture_readable(address as usize, length as usize) != 0 }
  }
  fn is_executable(&self, address: u64, _: TargetDomain) -> bool {
    unsafe { event_fixture_executable(address as usize) != 0 }
  }
  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(&PROFILE)
  }
  fn admit(&self) -> Result<AdmissionGuard, ProviderError> {
    // Fixture policy only: production scopes use native caller guarantees,
    // not this test oracle to discover whether arbitrary objects are alive.
    if unsafe { event_fixture_callable_thread() } == 0 {
      return Err(ProviderError::Unavailable);
    }
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

fn observed() -> Observed {
  let mut result = Observed::default();
  unsafe { event_fixture_observed(&mut result) };
  result
}

#[test]
fn selected_native_calls_preserve_original_live_receivers() {
  assert_eq!(unsafe { event_fixture_reset() }, 1);
  let provider = Provider::new();
  // Safety: the C fixture owns every permitted memory range, code target and
  // callback scope; no unknown addresses are exposed by this provider.
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let initial_address;
  {
    let _callback = CallbackScope::enter();
    assert_eq!(
      unsafe { event_fixture_replace() },
      0,
      "fixture lifetime cannot end inside its callback"
    );
    assert_eq!(unsafe { event_fixture_retire() }, 0);
    let framework = unsafe { Framework::instance_5798e28e92(&context) }.unwrap().unwrap();
    initial_address = framework.address();
    assert_eq!(initial_address as usize, unsafe { event_fixture_framework() });
    assert_eq!(
      unsafe { Framework::tick_bd062a6098(initial_address as *mut Framework, &context) },
      Ok(1)
    );
    let tick_hook = context
      .prepare_hook::<Binding_bd062a609896>(Some(initial_address))
      .unwrap();
    assert_eq!(tick_hook.revalidate(&context).unwrap() as usize, unsafe {
      event_fixture_tick()
    });
    let original: crate::native::candidate_hooks::Binding_bd062a609896Fn =
      unsafe { core::mem::transmute(tick_hook.revalidate(&context).unwrap() as usize) };
    assert_eq!(unsafe { original(initial_address as *mut Framework) }, 1);

    let module = unsafe { event_fixture_agent_module() } as *mut AgentModule;
    let agent = unsafe { AgentModule::get_agent_by_internal_id_21b1ff199e(module, &context, AgentId::LOBBY) }.unwrap();
    assert_eq!(agent as usize, unsafe { event_fixture_lobby() });
    let direct_hook = context.prepare_hook::<Binding_21b1ff199ed6>(None).unwrap();
    assert_eq!(direct_hook.revalidate(&context).unwrap() as usize, unsafe {
      event_fixture_get_agent()
    });
    let values = observed();
    assert_eq!(values.tick_receiver, initial_address as usize);
    assert_eq!(values.agent_receiver, module as usize);
    assert_eq!(values.agent_id, 0);
    assert_eq!(values.tick_calls, 2);
    assert_eq!(values.agent_calls, 1);

    // The actual generated base conversion takes the original address. It does
    // not return a by-value copy of the LogoutCallbackInterface subobject.
    let lobby = unsafe { AgentLobbyAddressView::from_address(agent.cast(), 9176) }.unwrap();
    let logout = unsafe { lobby.base_logout_callback_interface() }.unwrap();
    assert_eq!(logout as usize, agent as usize + 48);
    let logout_hook = context
      .prepare_hook::<crate::native::binding_metadata::Binding_aaf5ef350894>(Some(logout as u64))
      .unwrap();
    assert_eq!(logout_hook.revalidate(&context).unwrap() as usize, unsafe {
      event_fixture_logout()
    });
    let mut parameters = [-17i32, i32::MIN + 37];
    let parameter_address = parameters.as_mut_ptr().cast::<LogoutParams>();
    unsafe { LogoutCallbackInterface::on_logout_aaf5ef3508(logout, &context, parameter_address) }.unwrap();
    let values = observed();
    assert_eq!(values.logout_receiver, logout as usize);
    assert_eq!(values.params_address, parameter_address as usize);
    assert_eq!((values.logout_type, values.logout_code), (-17, i32::MIN + 37));
    assert_eq!(values.logout_calls, 1);
    unsafe { LogoutCallbackInterface::on_logout_aaf5ef3508(logout, &context, core::ptr::null_mut()) }.unwrap();
    assert_eq!(observed().null_params, 1);

    // Full-width enum carriage, not just the zero-valued Lobby enumerator.
    assert!(
      unsafe { AgentModule::get_agent_by_internal_id_21b1ff199e(module, &context, AgentId(0xfedc_ba98)) }
        .unwrap()
        .is_null()
    );
    assert_eq!(observed().agent_id, 0xfedc_ba98);
    assert_eq!(observed().invalid_calls, 0);
    let snapshot = observed();
    std::thread::scope(|threads| {
      threads
        .spawn(|| {
          assert_eq!(unsafe { event_fixture_enter() }, 0);
          assert!(matches!(
            context.prepare_data::<Binding_5798e28e9281>(),
            Err(ContextError::Provider(ProviderError::Unavailable))
          ));
        })
        .join()
        .unwrap();
    });
    assert_eq!(
      observed(),
      snapshot,
      "wrong-thread control never enters a native callee"
    );
  }

  // Reacquire after callback return; never call through the saved old receiver.
  assert_eq!(unsafe { event_fixture_replace() }, 1);
  {
    let _callback = CallbackScope::enter();
    let current = unsafe { Framework::instance_5798e28e92(&context) }.unwrap().unwrap();
    assert_ne!(current.address(), initial_address);
    assert_eq!(current.address() as usize, unsafe { event_fixture_framework() });
    assert_eq!(
      unsafe { Framework::tick_bd062a6098(current.address() as *mut Framework, &context) },
      Ok(1)
    );
    assert_eq!(observed().tick_receiver, current.address() as usize);
    assert!(!provider.is_readable(initial_address, 8));
    let snapshot = observed();
    provider.generation.store(2, Ordering::Release);
    assert_eq!(
      unsafe { Framework::tick_bd062a6098(current.address() as *mut Framework, &context) },
      Err(CallError::Context(ContextError::StaleGeneration))
    );
    assert_eq!(observed(), snapshot);
    provider.generation.store(1, Ordering::Release);
    unsafe { event_fixture_null_slot() };
    assert!(unsafe { Framework::instance_5798e28e92(&context) }.unwrap().is_none());
    provider.admission.close();
    assert!(matches!(
      unsafe {
        AgentModule::get_agent_by_internal_id_21b1ff199e(
          event_fixture_agent_module() as *mut AgentModule,
          &context,
          AgentId::LOBBY
        )
      },
      Err(CallError::Context(ContextError::Provider(ProviderError::Unavailable)))
    ));
    assert_eq!(observed(), snapshot);
  }
  assert_eq!(unsafe { event_fixture_retire() }, 1);
  assert_eq!(unsafe { event_fixture_enter() }, 0);
  assert!(provider.admission.is_quiescent());
  let values = observed();
  assert_eq!(
    (
      values.tick_calls,
      values.agent_calls,
      values.logout_calls,
      values.invalid_calls
    ),
    (3, 2, 2, 0)
  );
  println!(
    "EVENT_NATIVE_BODY_DONE tick=3 agent=2 logout=2 invalid=0 base=48 replacement=observed null=none stale=blocked"
  );
}
