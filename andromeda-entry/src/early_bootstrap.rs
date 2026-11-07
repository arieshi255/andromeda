use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use andromeda_common::bootstrap::{BootstrapObservation, EarlyBootstrapAdapter, EarlyBootstrapPlan};

use crate::composition;
use crate::utils::win32::process::Process;

enum PreloadOutcome {
  Ready {
    plans: Vec<Arc<dyn EarlyBootstrapPlan>>
  },
  NotApplicable,
  FailedResident {
    plans: Vec<Arc<dyn EarlyBootstrapPlan>>,
    diagnostic: String
  }
}

enum PreparationState {
  Unprepared,
  Preparing,
  Complete(PreloadOutcome)
}

enum InstallationState {
  NotStarted,
  Installing,
  Succeeded,
  Failed(String)
}

enum PreparationStep {
  Start,
  Wait,
  Ready,
  Return(Result<(), String>)
}

enum InstallationStep {
  Start(Vec<Arc<dyn EarlyBootstrapPlan>>),
  Wait,
  Return(Result<(), String>)
}

struct GateState {
  preparation: PreparationState,
  installation: InstallationState
}

pub(crate) struct PreloadGate {
  state: Mutex<GateState>,
  changed: Condvar
}

impl PreloadGate {
  #[cfg(test)]
  pub(crate) fn new() -> Self {
    Self {
      state: Mutex::new(GateState {
        preparation: PreparationState::Unprepared,
        installation: InstallationState::NotStarted
      }),
      changed: Condvar::new()
    }
  }

  pub(crate) fn ensure<Factories, Install>(
    &self,
    observation: BootstrapObservation,
    factories: Factories,
    install: Install
  ) -> Result<(), String>
  where
    Factories: FnOnce() -> Vec<Arc<dyn EarlyBootstrapAdapter>>,
    Install: Fn(&[Arc<dyn EarlyBootstrapPlan>]) -> Result<(), String>
  {
    let mut observation = Some(observation);
    let mut factories = Some(factories);
    loop {
      let prepare = {
        let mut state = self
          .state
          .lock()
          .map_err(|_| "Preload gate lock poisoned".to_string())?;
        loop {
          let step = match &state.preparation {
            PreparationState::Unprepared => PreparationStep::Start,
            PreparationState::Preparing => PreparationStep::Wait,
            PreparationState::Complete(PreloadOutcome::Ready { .. }) => PreparationStep::Ready,
            PreparationState::Complete(PreloadOutcome::NotApplicable) => PreparationStep::Return(Ok(())),
            PreparationState::Complete(PreloadOutcome::FailedResident { diagnostic, .. }) => {
              PreparationStep::Return(Err(diagnostic.clone()))
            }
          };
          match step {
            PreparationStep::Start => {
              state.preparation = PreparationState::Preparing;
              break true;
            }
            PreparationStep::Wait => {
              state = self
                .changed
                .wait(state)
                .map_err(|_| "Preload gate lock poisoned".to_string())?;
            }
            PreparationStep::Ready => break false,
            PreparationStep::Return(result) => return result
          }
        }
      };

      if prepare {
        let observation = observation
          .take()
          .expect("preload observation consumed before preparation");
        let factories = factories.take().expect("preload factories consumed before preparation");
        let outcome =
          catch_unwind(AssertUnwindSafe(|| prepare_outcome(observation, factories()))).unwrap_or_else(|_| {
            PreloadOutcome::FailedResident {
              plans: Vec::new(),
              diagnostic: "Early-bootstrap factory list panicked".to_string()
            }
          });
        let mut state = self
          .state
          .lock()
          .map_err(|_| "Preload gate lock poisoned".to_string())?;
        state.preparation = PreparationState::Complete(outcome);
        self.changed.notify_all();
        continue;
      }

      let plans = {
        let mut state = self
          .state
          .lock()
          .map_err(|_| "Preload gate lock poisoned".to_string())?;
        loop {
          let step = match &state.preparation {
            PreparationState::Complete(PreloadOutcome::Ready { plans }) => match &state.installation {
              InstallationState::NotStarted => InstallationStep::Start(plans.clone()),
              InstallationState::Installing => InstallationStep::Wait,
              InstallationState::Succeeded => InstallationStep::Return(Ok(())),
              InstallationState::Failed(diagnostic) => InstallationStep::Return(Err(diagnostic.clone()))
            },
            PreparationState::Complete(PreloadOutcome::NotApplicable) => InstallationStep::Return(Ok(())),
            PreparationState::Complete(PreloadOutcome::FailedResident { diagnostic, .. }) => {
              InstallationStep::Return(Err(diagnostic.clone()))
            }
            PreparationState::Unprepared | PreparationState::Preparing => InstallationStep::Wait
          };
          match step {
            InstallationStep::Start(plans) => {
              state.installation = InstallationState::Installing;
              break plans;
            }
            InstallationStep::Wait => {
              state = self
                .changed
                .wait(state)
                .map_err(|_| "Preload gate lock poisoned".to_string())?;
            }
            InstallationStep::Return(result) => return result
          }
        }
      };

      let result = catch_unwind(AssertUnwindSafe(|| install(&plans)))
        .unwrap_or_else(|_| Err("Early-bootstrap plan installation panicked".to_string()));
      let mut state = self
        .state
        .lock()
        .map_err(|_| "Preload gate lock poisoned".to_string())?;
      state.installation = match &result {
        Ok(()) => InstallationState::Succeeded,
        Err(diagnostic) => InstallationState::Failed(diagnostic.clone())
      };
      if let Err(diagnostic) = &result {
        if matches!(
          &state.preparation,
          PreparationState::Complete(PreloadOutcome::Ready { .. })
        ) {
          state.preparation = PreparationState::Complete(PreloadOutcome::FailedResident {
            plans,
            diagnostic: diagnostic.clone()
          });
        }
      }
      self.changed.notify_all();
      return result;
    }
  }
}

fn prepare_outcome(
  observation: BootstrapObservation,
  factories: Vec<Arc<dyn EarlyBootstrapAdapter>>
) -> PreloadOutcome {
  let mut ids = HashSet::new();
  let mut plans = Vec::new();
  let mut diagnostics = Vec::new();

  for factory in factories {
    let id = match catch_unwind(AssertUnwindSafe(|| factory.id().to_string())) {
      Ok(id) => id,
      Err(_) => {
        diagnostics.push("Early-bootstrap factory id panicked".to_string());
        continue;
      }
    };
    if !ids.insert(id.clone()) {
      diagnostics.push(format!("Duplicate early-bootstrap factory id: {id}"));
      continue;
    }
    match catch_unwind(AssertUnwindSafe(|| factory.prepare(&observation))) {
      Ok(Ok(Some(plan))) => plans.push(plan),
      Ok(Ok(None)) => {}
      Ok(Err(error)) => diagnostics.push(format!("Early-bootstrap factory {id} failed: {error}")),
      Err(_) => diagnostics.push(format!("Early-bootstrap factory {id} panicked"))
    }
  }

  if !diagnostics.is_empty() {
    return PreloadOutcome::FailedResident {
      plans,
      diagnostic: diagnostics.join("; ")
    };
  }
  if plans.len() > 1 {
    return PreloadOutcome::FailedResident {
      plans,
      diagnostic: "Multiple early-bootstrap plans were applicable".to_string()
    };
  }
  if plans.is_empty() {
    PreloadOutcome::NotApplicable
  } else {
    PreloadOutcome::Ready { plans }
  }
}

fn current_observation() -> Result<BootstrapObservation, String> {
  let executable_name = Process::current()
    .base_name()
    .and_then(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
    .ok_or_else(|| "Unable to determine current executable name".to_string())?;
  let architecture = match std::env::consts::ARCH {
    "x86_64" => "amd64".to_string(),
    other => other.to_string()
  };
  Ok(BootstrapObservation {
    executable_name,
    architecture
  })
}

fn install_plans(plans: &[Arc<dyn EarlyBootstrapPlan>]) -> Result<(), String> {
  min_hook_rs::initialize().map_err(|error| format!("Early-bootstrap MinHook initialization failed: {error}"))?;
  for plan in plans {
    plan.install()?;
  }
  Ok(())
}

static PRELOAD_GATE: OnceLock<PreloadGate> = OnceLock::new();

pub(crate) fn ensure_preload_gate() -> Result<u32, String> {
  let observation = current_observation()?;
  let gate = PRELOAD_GATE.get_or_init(|| PreloadGate {
    state: Mutex::new(GateState {
      preparation: PreparationState::Unprepared,
      installation: InstallationState::NotStarted
    }),
    changed: Condvar::new()
  });
  gate.ensure(observation, composition::factories, install_plans)?;
  let state = gate
    .state
    .lock()
    .map_err(|_| "Preload gate lock poisoned".to_string())?;
  use andromeda_common::startup::{GATE_COMPLETE, PLAN_INSTALLED, PLAN_NOT_APPLICABLE};
  match &state.preparation {
    PreparationState::Complete(PreloadOutcome::NotApplicable) => Ok(GATE_COMPLETE | PLAN_NOT_APPLICABLE),
    PreparationState::Complete(PreloadOutcome::Ready { .. })
      if matches!(state.installation, InstallationState::Succeeded) =>
    {
      Ok(GATE_COMPLETE | PLAN_INSTALLED)
    }
    _ => Err("Preload gate did not reach a successful terminal state".to_string())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::atomic::{AtomicUsize, Ordering};

  struct TestPlan {
    installs: Arc<AtomicUsize>,
    drops: Arc<AtomicUsize>,
    fail: bool,
    panic: bool
  }

  impl Drop for TestPlan {
    fn drop(&mut self) {
      self.drops.fetch_add(1, Ordering::SeqCst);
    }
  }

  impl EarlyBootstrapPlan for TestPlan {
    fn install(&self) -> Result<(), String> {
      self.installs.fetch_add(1, Ordering::SeqCst);
      if self.panic {
        panic!("synthetic plan panic");
      }
      if self.fail {
        Err("synthetic plan failure".to_string())
      } else {
        Ok(())
      }
    }
  }

  struct TestAdapter {
    name: &'static str,
    prepares: Arc<AtomicUsize>,
    plan: Option<Arc<TestPlan>>,
    error: bool,
    panic: bool
  }

  impl EarlyBootstrapAdapter for TestAdapter {
    fn id(&self) -> &str {
      self.name
    }

    fn prepare(&self, _observation: &BootstrapObservation) -> Result<Option<Arc<dyn EarlyBootstrapPlan>>, String> {
      self.prepares.fetch_add(1, Ordering::SeqCst);
      if self.panic {
        panic!("synthetic factory panic");
      }
      if self.error {
        Err("synthetic factory failure".to_string())
      } else {
        Ok(self.plan.clone().map(|plan| plan as Arc<dyn EarlyBootstrapPlan>))
      }
    }
  }

  fn observation() -> BootstrapObservation {
    BootstrapObservation {
      executable_name: "unrelated.exe".to_string(),
      architecture: "amd64".to_string()
    }
  }

  fn run_gate(
    factories: Vec<Arc<dyn EarlyBootstrapAdapter>>,
    engine_calls: Arc<AtomicUsize>
  ) -> (PreloadGate, Result<(), String>) {
    let gate = PreloadGate::new();
    let result = gate.ensure(
      observation(),
      || factories,
      |plans| {
        engine_calls.fetch_add(1, Ordering::SeqCst);
        for plan in plans {
          plan.install()?;
        }
        Ok(())
      }
    );
    (gate, result)
  }

  #[test]
  fn no_factories_are_not_applicable_without_engine_or_plan_action() {
    let engine_calls = Arc::new(AtomicUsize::new(0));
    let (gate, result) = run_gate(Vec::new(), engine_calls.clone());
    assert!(result.is_ok());
    assert_eq!(engine_calls.load(Ordering::SeqCst), 0);
    drop(gate);
  }

  #[test]
  fn applicable_plan_initializes_engine_then_installs_once() {
    let prepares = Arc::new(AtomicUsize::new(0));
    let installs = Arc::new(AtomicUsize::new(0));
    let drops = Arc::new(AtomicUsize::new(0));
    let plan = Arc::new(TestPlan {
      installs: installs.clone(),
      drops: drops.clone(),
      fail: false,
      panic: false
    });
    let factory = Arc::new(TestAdapter {
      name: "test",
      prepares: prepares.clone(),
      plan: Some(plan),
      error: false,
      panic: false
    });
    let engine_calls = Arc::new(AtomicUsize::new(0));
    let gate = PreloadGate::new();
    let install = |plans: &[Arc<dyn EarlyBootstrapPlan>]| {
      engine_calls.fetch_add(1, Ordering::SeqCst);
      for plan in plans {
        plan.install()?;
      }
      Ok(())
    };
    assert!(gate.ensure(observation(), || vec![factory.clone()], install).is_ok());
    assert!(gate.ensure(observation(), || vec![factory], install).is_ok());
    assert_eq!(prepares.load(Ordering::SeqCst), 1);
    assert_eq!(engine_calls.load(Ordering::SeqCst), 1);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
  }

  #[test]
  fn factory_failures_panic_and_ambiguity_never_start_engine() {
    for (error, panic, count) in [(true, false, 1), (false, true, 1), (false, false, 2)] {
      let prepares = Arc::new(AtomicUsize::new(0));
      let plans = (0..count)
        .map(|index| {
          Arc::new(TestAdapter {
            name: if count == 1 {
              "failure"
            } else if index == 0 {
              "one"
            } else {
              "two"
            },
            prepares: prepares.clone(),
            plan: if count == 1 {
              None
            } else {
              Some(Arc::new(TestPlan {
                installs: Arc::new(AtomicUsize::new(0)),
                drops: Arc::new(AtomicUsize::new(0)),
                fail: false,
                panic: false
              }))
            },
            error,
            panic
          }) as Arc<dyn EarlyBootstrapAdapter>
        })
        .collect::<Vec<_>>();
      let engine_calls = Arc::new(AtomicUsize::new(0));
      let (_, result) = run_gate(plans, engine_calls.clone());
      assert!(result.is_err());
      assert_eq!(engine_calls.load(Ordering::SeqCst), 0);
    }
  }

  #[test]
  fn install_failure_is_not_retried_and_retains_plan_owner() {
    let prepares = Arc::new(AtomicUsize::new(0));
    let installs = Arc::new(AtomicUsize::new(0));
    let drops = Arc::new(AtomicUsize::new(0));
    let factory = Arc::new(TestAdapter {
      name: "failing-plan",
      prepares: prepares.clone(),
      plan: Some(Arc::new(TestPlan {
        installs: installs.clone(),
        drops: drops.clone(),
        fail: true,
        panic: false
      })),
      error: false,
      panic: false
    });
    let engine_calls = Arc::new(AtomicUsize::new(0));
    let (gate, first) = run_gate(vec![factory.clone()], engine_calls.clone());
    assert!(first.is_err());
    let second = gate.ensure(observation(), || vec![factory], |_| Ok(()));
    assert!(second.is_err());
    assert_eq!(engine_calls.load(Ordering::SeqCst), 1);
    assert_eq!(prepares.load(Ordering::SeqCst), 1);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
  }
}
