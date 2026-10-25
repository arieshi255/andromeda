//! Associated-function hook installation for generated `HookBinding` markers.

use super::{HookAccess, HookCreationBackend, HookFn, HookGroup, InstallError, InstalledHook, PublishError, install};
use crate::services::RetainedModuleHandle;
use andromeda_native::support::{HookBinding, NativeExecutionContext, NativeProvider, PreparedHook};
use std::any::Any;
use std::sync::Arc;

/// Install a generated binding without manually repeating its function-pointer
/// association. The expert `install` entry point remains available for callers
/// that intentionally work outside a generated `HookBinding` marker.
///
/// # Safety
///
/// The `HookBinding` implementation must uphold the exact native ABI contract
/// documented on that unsafe trait. The caller also retains the existing
/// `install` obligations for native pointer provenance, thread affinity,
/// receiver lifetime, and trusted selected profile data.
pub unsafe fn install_binding<B, C, P, O, S>(
  group: &HookGroup,
  prepared: &PreparedHook,
  context: &NativeExecutionContext<'_, P>,
  module: RetainedModuleHandle,
  backend: Arc<C>,
  lifetime_owner: Arc<O>,
  detour: B::Function,
  make_state: impl FnOnce(HookAccess<B::Function>) -> Arc<S>,
  publish: impl FnOnce(Arc<S>) -> Result<(), PublishError>
) -> Result<InstalledHook<B::Function>, InstallError<C::Error, PublishError>>
where
  B: HookBinding,
  B::Function: HookFn,
  C: HookCreationBackend<B::Function>,
  P: NativeProvider,
  O: Any + Send + Sync + 'static,
  S: Any + Send + Sync + 'static
{
  unsafe {
    install::<C, B::Function, P, O, S, B>(
      group,
      prepared,
      context,
      module,
      backend,
      lifetime_owner,
      detour,
      make_state,
      publish
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_native::support::{
    AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, LayoutContract,
    ReceiverPlacement, ValueCarrier
  };

  struct GameA;
  struct GameB;
  const SPEC: BindingSpec = BindingSpec::new(
    BindingId::new("fixture", "Thing", "value", "() -> u32"),
    BindingKind::Direct,
    AbiContract::new(
      CallingConvention::Win64,
      ReceiverPlacement::None,
      HiddenReturn::None,
      &[],
      ValueCarrier::Integer(32)
    ),
    LayoutContract::new(1, 4, 4, 4)
  );

  impl Binding for GameA {
    const SPEC: BindingSpec = SPEC;
  }
  impl Binding for GameB {
    const SPEC: BindingSpec = SPEC;
  }
  unsafe impl HookBinding for GameA {
    type Function = unsafe extern "system" fn() -> u32;
  }
  unsafe impl HookBinding for GameB {
    type Function = unsafe extern "system" fn() -> u32;
  }

  unsafe extern "system" fn detour() -> u32 {
    7
  }

  fn accepts_typed_function<B: HookBinding>(function: B::Function) -> B::Function {
    function
  }

  #[test]
  fn associated_function_type_is_the_consumer_contract() {
    let _a: <GameA as HookBinding>::Function = accepts_typed_function::<GameA>(detour);
    let _b: <GameB as HookBinding>::Function = accepts_typed_function::<GameB>(detour);
  }
}
