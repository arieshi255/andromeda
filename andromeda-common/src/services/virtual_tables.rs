//! Resident vtable routing. No live receiver is retained or revisited on shutdown.
use super::{HookFn, RetainedModuleHandle};
use andromeda_native::support::{
  Admission, AdmissionGuard, BindingRoute, ContextError, HookBinding, ModuleIdentity, NativeExecutionContext,
  NativeProvider, PreparedHook, ProviderError
};
use std::{
  any::Any,
  collections::BTreeMap,
  sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicU64, Ordering}
  }
};

const MAX_ENTRIES: usize = 256;
const MAX_TABLES: usize = 4096;
static TABLES: OnceLock<Mutex<BTreeMap<u64, Arc<VirtualTable>>>> = OnceLock::new();
fn tables() -> &'static Mutex<BTreeMap<u64, Arc<VirtualTable>>> {
  TABLES.get_or_init(|| Mutex::new(BTreeMap::new()))
}
pub struct VirtualSlot {
  slot: usize,
  detour: u64,
  prepared: PreparedHook
}
pub struct VirtualTable {
  source: u64,
  original: Box<[u64]>,
  routed: Box<[u64]>,
  provider: usize,
  identity: ModuleIdentity,
  generation: u64,
  owner: Arc<dyn Any + Send + Sync>,
  gate: Admission,
  _module: RetainedModuleHandle
}
impl VirtualTable {
  pub fn owner<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
    self.owner.clone().downcast().ok()
  }
  pub fn admit(&self) -> Result<AdmissionGuard, ProviderError> {
    self.gate.admit().map_err(|_| ProviderError::NotReady)
  }
  pub fn address(&self) -> u64 {
    self.routed.as_ptr() as u64
  }
  /// # Safety
  /// F must be the exact generated native function type for this table slot.
  pub unsafe fn original<F: HookFn>(&self, slot: usize) -> F {
    unsafe { std::mem::transmute_copy(&self.original[slot]) }
  }
}
/// Lookup retained routing state from a native caller's current table.
/// # Safety
/// Receiver must be a live native address with an accessible vptr on this thread.
pub unsafe fn lookup(receiver: u64) -> Option<Arc<VirtualTable>> {
  if receiver == 0 {
    return None;
  }
  let address = unsafe { std::ptr::read_unaligned(receiver as *const u64) };
  tables().lock().ok()?.get(&address).cloned()
}
/// Resolve only this provider/generation's owned tables for generated calls.
/// The returned original entry copy stays resident and still undergoes normal
/// native target/domain checks; unknown vtables receive no authorization.
pub(super) fn original_table<P: NativeProvider>(provider: &P, observed: u64) -> Result<u64, ProviderError> {
  let identity = provider.identity();
  let generation = provider.generation();
  let tables = tables().lock().map_err(|_| ProviderError::Unavailable)?;
  let Some(table) = tables.get(&observed) else {
    return Ok(observed);
  };
  if table.provider != provider as *const P as usize || table.identity != identity || table.generation != generation {
    return Err(ProviderError::NotReady);
  }
  Ok(table.original.as_ptr() as u64)
}
/// Prepare a typed, profile-selected virtual entry, without changing any memory.
pub fn prepare_slot<B: HookBinding, P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  receiver: u64,
  detour: B::Function
) -> Result<VirtualSlot, ContextError>
where
  B::Function: HookFn
{
  let prepared = context.prepare_hook::<B>(Some(receiver))?;
  let route = context.provider().binding_profile()?.entry(B::SPEC.id)?.route;
  let BindingRoute::Virtual(route) = route else {
    return Err(ContextError::InvalidVirtualObject);
  };
  if route.receiver_adjustment != 0 {
    return Err(ContextError::InvalidVirtualObject);
  }
  prepared.validate_for::<B>(context)?;
  Ok(VirtualSlot {
    slot: route.slot as usize,
    detour: detour.address(),
    prepared
  })
}
/// Publish a complete retained table, then atomically exchange one caller-owned
/// object's vptr. Tables are cached by original contents/context/owner, not by
/// receiver. Cancellation closes admission; it never dereferences old objects.
/// # Safety
/// Real native thread must exclusively own receiver/table lifetime for install.
/// Extent must include every slot the concrete object may invoke (not just its
/// base type). No concurrent native/foreign vptr mutation is supported. All
/// detours must chain their matching original exactly once when policy is closed.
/// This process-resident API deliberately does not support unload/table freeing.
pub unsafe fn install<P: NativeProvider, T: Any + Send + Sync>(
  context: &NativeExecutionContext<'_, P>,
  receiver: u64,
  extent: usize,
  slots: Vec<VirtualSlot>,
  owner: Arc<T>,
  gate: Admission,
  module: RetainedModuleHandle
) -> Result<Arc<VirtualTable>, ContextError> {
  let _admission = context.provider().acquire_admission()?;
  context.ensure_live()?;
  if receiver == 0 || receiver % 8 != 0 || extent == 0 || extent > MAX_ENTRIES || slots.is_empty() || gate.is_closed() {
    return Err(ContextError::InvalidVirtualObject);
  }
  let mut pointer = [0; 8];
  context.provider().read_exact(receiver, &mut pointer)?;
  let source = u64::from_le_bytes(pointer);
  let metadata = module.metadata();
  let identity = context.provider().identity();
  if metadata.base != identity.image_base ||
    metadata.size != identity.image_size ||
    metadata.generation != context.generation()
  {
    return Err(ContextError::StaleGeneration);
  }
  let existing = {
    tables()
      .lock()
      .map_err(|_| ProviderError::Unavailable)?
      .get(&source)
      .cloned()
  };
  if let Some(existing) = existing {
    if existing.gate.is_closed() {
      return Err(ProviderError::NotReady.into());
    }
    if existing.provider == context.provider() as *const P as usize &&
      existing.identity == context.provider().identity() &&
      existing.generation == context.generation() &&
      existing.original.len() == extent &&
      Arc::ptr_eq(&existing.owner, &(owner.clone() as Arc<dyn Any + Send + Sync>))
    {
      for slot in &slots {
        if slot.slot >= extent ||
          existing.routed[slot.slot] != slot.detour ||
          slot.prepared.revalidate(context)? != existing.original[slot.slot]
        {
          return Err(ContextError::InvalidVirtualObject);
        }
      }
      return Ok(existing);
    }
    return Err(ContextError::InvalidVirtualObject);
  }
  let mut bytes = vec![0u8; extent * 8];
  context.provider().read_exact(source, &mut bytes)?;
  let original = bytes
    .chunks_exact(8)
    .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    .collect::<Vec<_>>()
    .into_boxed_slice();
  let mut routed = original.clone();
  for slot in &slots {
    if slot.slot >= extent ||
      routed[slot.slot] != original[slot.slot] ||
      slot.prepared.revalidate(context)? != original[slot.slot]
    {
      return Err(ContextError::InvalidVirtualObject);
    }
    routed[slot.slot] = slot.detour;
  }
  let provider = context.provider() as *const P as usize;
  let owner: Arc<dyn Any + Send + Sync> = owner;
  let table = {
    let mut map = tables().lock().map_err(|_| ProviderError::Unavailable)?;
    if let Some(old) = map.values().find(|t| {
      t.source == source &&
        t.provider == provider &&
        t.identity == identity &&
        t.generation == context.generation() &&
        t.original == original &&
        t.routed == routed &&
        Arc::ptr_eq(&t.owner, &owner)
    }) {
      old.clone()
    } else {
      if map.len() >= MAX_TABLES {
        return Err(ProviderError::Unavailable.into());
      }
      let table = Arc::new(VirtualTable {
        source,
        original,
        routed,
        provider,
        identity,
        generation: context.generation(),
        owner,
        gate,
        _module: module
      });
      map.insert(table.address(), table.clone());
      table
    }
  };
  // Publication happens before mutation; an immediately dispatched call can
  // always find a complete owner/original table. A failed CAS changes nothing.
  context.ensure_live()?;
  for slot in &slots {
    slot.prepared.revalidate(context)?;
  }
  if table.gate.is_closed() {
    return Err(ProviderError::NotReady.into());
  }
  let pointer = unsafe { &*(receiver as *const AtomicU64) };
  pointer
    .compare_exchange(source, table.address(), Ordering::AcqRel, Ordering::Acquire)
    .map_err(|_| ContextError::InvalidVirtualObject)?;
  Ok(table)
}

#[cfg(test)]
#[path = "virtual_table_tests.rs"]
mod tests;
