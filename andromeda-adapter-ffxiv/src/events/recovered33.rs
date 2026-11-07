//! Typed 3.3 ingress; the shared producer owns publication and cancellation.
use super::*;
use crate::profiles::NativeImplementation;
use crate::recovered33::native::{self, Observation};
use andromeda_ffxiv_api::native::recovered33::{
  binding_metadata::{Binding_3cab855d1479, Binding_bcbe98c13595, Binding_d3e5ecf18e2f},
  client::client::system::framework::Framework as Framework33
};
use std::{
  cell::Cell,
  panic::{AssertUnwindSafe, catch_unwind}
};

#[cfg(test)]
mod tests;

pub(super) type TickFn = andromeda_ffxiv_api::native::recovered33::candidate_hooks::Binding_d3e5ecf18e2fFn;

struct Handler {
  owner: Arc<Producer>,
  access: HookAccess<TickFn>,
  original: TickFn
}
static TICK33: OnceLock<Arc<Handler>> = OnceLock::new();
thread_local! { static IN_TICK: Cell<bool> = const { Cell::new(false) }; }
struct Reentry(bool);
impl Drop for Reentry {
  fn drop(&mut self) {
    IN_TICK.with(|active| active.set(self.0));
  }
}

impl Producer {
  pub(super) fn warm_recovered33(&self) -> Result<(), String> {
    let context = self.runtime.context().map_err(|error| format!("{error:?}"))?;
    context
      .prepare_data::<Binding_3cab855d1479>()
      .map_err(|error| format!("local-player: {error:?}"))?;
    context
      .prepare_data::<Binding_bcbe98c13595>()
      .map_err(|error| format!("GameMain: {error:?}"))?;
    Ok(())
  }

  pub(super) fn install_recovered33_tick(self: &Arc<Self>) -> Result<bool, String> {
    let context = self.runtime.context().map_err(|error| format!("{error:?}"))?;
    let Some(framework) =
      (unsafe { Framework33::instance_e1ee960843(&context) }).map_err(|error| format!("{error:?}"))?
    else {
      return Ok(false);
    };
    let prepared = context
      .prepare_hook::<Binding_d3e5ecf18e2f>(Some(framework.address()))
      .map_err(|error| format!("{error:?}"))?;
    let installed = unsafe {
      install_binding::<Binding_d3e5ecf18e2f, _, _, _, _>(
        &self.tick_group,
        &prepared,
        &context,
        self.runtime.module().clone(),
        Arc::new(MinHookBackend::<TickFn>::new()),
        Arc::clone(self),
        tick_detour,
        |access| {
          let original = access.enter().expect("new hook retains original").original();
          Arc::new(Handler {
            owner: Arc::clone(self),
            access,
            original
          })
        },
        |handler| TICK33.set(handler).map_err(|_| PublishError)
      )
    }
    .map_err(|error| format!("{error:?}"))?;
    self
      .recovered_tick_hook
      .set(installed)
      .map_err(|_| "3.3 tick already retained".to_owned())?;
    self.trace.state("recovered-33-framework-hook-installed");
    if !self.active.load(Ordering::Acquire) {
      self.deactivate();
    }
    Ok(true)
  }

  unsafe fn recovered33_tick(&self, receiver: u64) {
    self.trace.tick();
    let NativeImplementation::Recovered33 { lobby_vtable_rva } = self.runtime.selected_families().implementation()
    else {
      self.deactivate();
      return;
    };
    let Ok(context) = self.runtime.context() else {
      self.deactivate();
      return;
    };
    let Some(epoch) = self.stream.epoch() else { return };
    let Ok(mut instance) = self.recovered_instance.lock() else {
      self.deactivate();
      return;
    };
    let observation = match unsafe { native::sample(&context, receiver, lobby_vtable_rva) } {
      Ok(observation) => observation,
      Err(error) => {
        instance.reset();
        self.trace.context("recovered-33-native-sample", error);
        if let Some(presence) = self.presence_state.get() {
          presence.clear_sample(epoch);
        }
        if is_context_liveness_context(&error) {
          self.deactivate();
        }
        return;
      }
    };
    if !matches!(observation, Observation::Ready(_)) {
      instance.reset();
    }
    if matches!(observation, Observation::LobbyMissing) {
      if let Some(presence) = self.presence_state.get() {
        presence.clear_sample(epoch);
      }
      return;
    }
    let logged_in = !matches!(observation, Observation::LoggedOut);
    let Some((epoch, logout_transition)) = self.stream.observe_lobby(epoch, logged_in) else {
      return;
    };
    let Some(presence) = self.presence_state.get() else {
      return;
    };
    if logout_transition {
      presence.logout();
    }
    match observation {
      Observation::LoggedOut => {
        presence.logged_out(epoch);
      }
      Observation::PlayerMissing => {
        presence.local_character_missing(epoch);
      }
      Observation::Ready(mut sample) => {
        instance.apply(epoch, &mut sample);
        presence.sample(epoch, sample);
        self.trace.state("recovered-33-native-sample-ready");
      }
      Observation::LobbyMissing => unreachable!()
    }
  }
}

unsafe extern "win64" fn tick_detour(this: *mut Framework33) -> u8 {
  let handler = TICK33.get().unwrap_or_else(|| std::process::abort());
  let lease = handler.access.enter();
  let original = lease.as_ref().map_or(handler.original, |lease| lease.original());
  let guard = Reentry(IN_TICK.with(|active| active.replace(true)));
  let result = unsafe { original(this) };
  if guard.0 ||
    !handler.owner.active.load(Ordering::Acquire) ||
    !lease.as_ref().is_some_and(|lease| lease.policy_allowed())
  {
    return result;
  }
  if catch_unwind(AssertUnwindSafe(|| unsafe {
    handler.owner.recovered33_tick(this as u64);
    if handler.owner.active.load(Ordering::Acquire) {
      if let Some(framework) = handler.owner.framework.get() {
        let _ = framework.tick();
      }
    }
  }))
  .is_err()
  {
    handler.owner.deactivate();
    log::error!("3.3 framework sampling panicked; retained hook now chains original only");
  }
  result
}
