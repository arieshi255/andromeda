//! Generic, game-neutral native endpoint transport.
//!
//! The only unsafe operation in this module is the final call into an
//! endpoint's typed dispatcher (and the required C buffer access).  Endpoint
//! implementations own all ABI correspondence and native pointer semantics;
//! this module only performs wire, session, and lifetime admission.

use crate::adapters::{InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess};
use crate::services::CommonServices;
use andromeda_abi::native::{
  AN_NATIVE_KIND_ADDRESS, AN_NATIVE_KIND_F32, AN_NATIVE_KIND_F64, AN_NATIVE_KIND_I8, AN_NATIVE_KIND_I16,
  AN_NATIVE_KIND_I32, AN_NATIVE_KIND_I64, AN_NATIVE_KIND_U8, AN_NATIVE_KIND_U16, AN_NATIVE_KIND_U32,
  AN_NATIVE_KIND_U64, AN_NATIVE_KIND_VOID, AN_NATIVE_MAX_ARGUMENTS, AN_NATIVE_MAX_COPY, AnNativeAddress, AnNativeApiV1,
  AnNativeBindingId, AnNativeBindingInfoV1, AnNativeCloseFn, AnNativeContext, AnNativeCopyFromNativeFn,
  AnNativeDescribeFn, AnNativeHash, AnNativeInvokeFn, AnNativeOpenFn, AnNativeValueV1
};
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND,
  AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_VERSION, AnHeader, AnStatus
};
use andromeda_native::support::{Admission, AdmissionGuard};
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

const NATIVE_MAJOR: u32 = 1;
const NATIVE_MINOR: u32 = 0;

/// The game-owned typed dispatcher behind a generic native table.
///
/// `typed_dispatch` is intentionally unsafe: the endpoint is the reviewed
/// owner of generated wrapper calls and of the native pointer/thread contract.
/// It is never called until the transport has validated every wire shape.
pub trait NativeEndpoint: Send + Sync + 'static {
  fn schema(&self) -> AnNativeHash;
  fn build_digest(&self) -> AnNativeHash;
  fn binding_count(&self) -> u32;
  fn describe(&self, binding: &AnNativeBindingId) -> Option<AnNativeBindingInfoV1>;

  /// A runtime/profile generation captured by contexts.  A replacement must
  /// use a new endpoint and therefore cannot be followed by an old context.
  fn runtime_generation(&self) -> u64 {
    0
  }

  /// Validate generated argument kinds and any generated ABI/layout identity.
  /// The default validates the transport shape; generated endpoints should add
  /// per-argument checks before returning `AN_OK`.
  fn validate_arguments(
    &self,
    _binding: &AnNativeBindingId,
    arguments: &[AnNativeValueV1],
    _receiver: AnNativeAddress
  ) -> AnStatus {
    if arguments.iter().all(valid_value) {
      AN_OK
    } else {
      AN_STATUS_INVALID_ARGUMENT
    }
  }

  /// Dispatch through the endpoint's generated, typed Rust wrapper.
  unsafe fn typed_dispatch(
    &self,
    binding: &AnNativeBindingId,
    receiver: AnNativeAddress,
    arguments: &[AnNativeValueV1],
    out_result: &mut AnNativeValueV1
  ) -> AnStatus;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeOwnerError {
  TokenExhausted
}

struct ContextRecord {
  session_id: u64,
  runtime_generation: u64,
  endpoint: Arc<dyn NativeEndpoint>,
  gate: Admission
}

struct NativeInterfaceOwnerInner {
  endpoint: Arc<dyn NativeEndpoint>,
  services: CommonServices,
  sessions: Arc<dyn SessionAccess>,
  token: u64,
  endpoint_gate: Admission,
  next_context: AtomicU64,
  contexts: Mutex<HashMap<u64, Arc<ContextRecord>>>,
  table: AnNativeApiV1
}

/// A retained publication of one endpoint generation.
///
/// The global token registry intentionally retains this owner for process
/// lifetime.  Consequently cached table pointers and callback code remain
/// valid after provider retirement; the callbacks still return `STALE` after
/// `deactivate`.
pub struct NativeInterfaceOwner {
  inner: Arc<NativeInterfaceOwnerInner>
}

static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);
static OWNERS: OnceLock<Mutex<HashMap<u64, Arc<NativeInterfaceOwner>>>> = OnceLock::new();

impl NativeInterfaceOwner {
  pub fn new(
    endpoint: Arc<dyn NativeEndpoint>,
    services: CommonServices,
    sessions: Arc<dyn SessionAccess>
  ) -> Result<Arc<Self>, NativeOwnerError> {
    let token = allocate_id(&NEXT_TOKEN).ok_or(NativeOwnerError::TokenExhausted)?;
    let table = AnNativeApiV1 {
      header: AnHeader {
        struct_size: size_of::<AnNativeApiV1>() as u32,
        major: NATIVE_MAJOR,
        minor: NATIVE_MINOR
      },
      binding_count: endpoint.binding_count(),
      flags: 0,
      reserved: 0,
      interface_token: token,
      schema: endpoint.schema(),
      build_digest: endpoint.build_digest(),
      open: Some(native_open as AnNativeOpenFn),
      close: Some(native_close as AnNativeCloseFn),
      describe: Some(native_describe as AnNativeDescribeFn),
      invoke: Some(native_invoke as AnNativeInvokeFn),
      copy_from_native: Some(native_copy_from_native as AnNativeCopyFromNativeFn)
    };
    let owner = Arc::new(Self {
      inner: Arc::new(NativeInterfaceOwnerInner {
        endpoint,
        services,
        sessions,
        token,
        endpoint_gate: Admission::new(),
        next_context: AtomicU64::new(1),
        contexts: Mutex::new(HashMap::new()),
        table
      })
    });
    OWNERS
      .get_or_init(|| Mutex::new(HashMap::new()))
      .lock()
      .map_err(|_| NativeOwnerError::TokenExhausted)?
      .insert(token, owner.clone());
    Ok(owner)
  }

  pub fn interface_token(&self) -> u64 {
    self.inner.token
  }

  pub fn table(&self) -> &AnNativeApiV1 {
    &self.inner.table
  }

  pub fn deactivate(&self) {
    self.inner.endpoint_gate.close();
  }

  pub fn is_active(&self) -> bool {
    !self.inner.endpoint_gate.is_closed()
  }

  /// Publish through the existing adapter/provider registry.
  pub fn publication(self: &Arc<Self>, namespace: impl Into<String>, major: u32) -> InterfacePublication {
    InterfacePublication {
      namespace: namespace.into(),
      major,
      provider: self.clone()
    }
  }

  fn resolve_for_session(&self, session: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    let session_id = self.validate_session(session)?;
    let _session_guard = self.inner.services.admit_session(session_id)?;
    if self.inner.endpoint_gate.is_closed() {
      return Err(AN_STATUS_STALE);
    }
    unsafe { InterfaceTable::from_raw((&self.inner.table as *const AnNativeApiV1).cast()) }
  }

  fn validate_session(&self, session: *mut c_void) -> Result<u64, AnStatus> {
    self.inner.sessions.validate(session)
  }

  fn open(
    &self,
    session: *mut c_void,
    token: u64,
    expected: *const AnNativeHash,
    out: *mut AnNativeContext
  ) -> Result<u64, AnStatus> {
    if token != self.inner.token {
      return Err(AN_STATUS_STALE);
    }
    if expected.is_null() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let session_id = self.validate_session(session)?;
    let session_guard = self.inner.services.admit_session(session_id)?;
    let endpoint_guard = self.inner.endpoint_gate.admit().map_err(|_| AN_STATUS_NOT_READY)?;
    unsafe { ptr::write(out, 0) };
    let expected = unsafe { *expected };
    if expected != self.inner.endpoint.schema() {
      return Err(AN_STATUS_VERSION);
    }
    let context = allocate_id(&self.inner.next_context).ok_or(AN_STATUS_NOT_READY)?;
    let record = Arc::new(ContextRecord {
      session_id,
      runtime_generation: self.inner.endpoint.runtime_generation(),
      endpoint: self.inner.endpoint.clone(),
      gate: Admission::new()
    });
    self
      .inner
      .contexts
      .lock()
      .map_err(|_| AN_STATUS_NOT_READY)?
      .insert(context, record);
    unsafe { ptr::write(out, context) };
    drop(endpoint_guard);
    drop(session_guard);
    Ok(context)
  }

  fn close(&self, session: *mut c_void, token: u64, context: u64) -> Result<(), AnStatus> {
    let session_id = self.validate_session(session)?;
    if token != self.inner.token || context == 0 {
      return Err(AN_STATUS_STALE);
    }
    let record = self
      .inner
      .contexts
      .lock()
      .map_err(|_| AN_STATUS_NOT_READY)?
      .get(&context)
      .cloned()
      .ok_or(AN_STATUS_STALE)?;
    if record.session_id != session_id {
      return Err(AN_STATUS_REVOKED);
    }
    record.gate.close();
    let removed = self
      .inner
      .contexts
      .lock()
      .map_err(|_| AN_STATUS_NOT_READY)?
      .remove(&context);
    drop(removed);
    Ok(())
  }

  fn describe(
    &self,
    session: *mut c_void,
    token: u64,
    context: u64,
    binding: *const AnNativeBindingId,
    out: *mut AnNativeBindingInfoV1
  ) -> AnStatus {
    let (_session_id, record, _session_guard, _endpoint_guard, _context_guard) =
      match self.admit_context_full(session, token, context) {
        Ok(value) => value,
        Err(status) => return status
      };
    unsafe { ptr::write(out, AnNativeBindingInfoV1::default()) };
    let binding = unsafe { *binding };
    let info = match record.endpoint.describe(&binding).ok_or(AN_STATUS_NOT_FOUND) {
      Ok(info) => info,
      Err(status) => return status
    };
    match validate_info(info, &binding) {
      Ok(info) => {
        unsafe { ptr::write(out, info) };
        AN_OK
      }
      Err(status) => status
    }
  }

  fn invoke(
    &self,
    session: *mut c_void,
    token: u64,
    context: u64,
    binding: *const AnNativeBindingId,
    expected_contract: *const AnNativeHash,
    receiver: AnNativeAddress,
    arguments: *const AnNativeValueV1,
    count: u32,
    out: *mut AnNativeValueV1
  ) -> AnStatus {
    let (_session_id, record, _session_guard, _endpoint_guard, _context_guard) =
      match self.admit_context_full(session, token, context) {
        Ok(value) => value,
        Err(status) => return status
      };
    unsafe { ptr::write(out, AnNativeValueV1::default()) };
    let binding = unsafe { *binding };
    let expected_contract = unsafe { *expected_contract };
    let arguments = if count == 0 {
      &[]
    } else {
      unsafe { std::slice::from_raw_parts(arguments, count as usize) }
    };
    if arguments.len() > AN_NATIVE_MAX_ARGUMENTS as usize || arguments.iter().any(|value| !valid_value(value)) {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let info = match record
      .endpoint
      .describe(&binding)
      .ok_or(AN_STATUS_NOT_FOUND)
      .and_then(|info| validate_info(info, &binding))
    {
      Ok(info) => info,
      Err(status) => return status
    };
    if expected_contract != info.wire_contract {
      return AN_STATUS_VERSION;
    }
    if info.marshal_status != AN_OK {
      return info.marshal_status;
    }
    if arguments.len() != info.argument_count as usize {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let validation = record.endpoint.validate_arguments(&binding, arguments, receiver);
    if validation != AN_OK {
      return validation;
    }
    let mut result = AnNativeValueV1::default();
    let status = unsafe {
      record
        .endpoint
        .typed_dispatch(&binding, receiver, arguments, &mut result)
    };
    if status == AN_OK && (!valid_value(&result) || result.kind != info.result_kind) {
      AN_STATUS_FAULT
    } else {
      if status == AN_OK {
        #[cfg(test)]
        BEFORE_RESULT_WRITE.with(|slot| {
          let probe = slot.borrow_mut().take();
          if let Some(probe) = probe {
            probe();
          }
        });
        unsafe { ptr::write(out, result) };
      }
      status
    }
  }

  fn copy_from_native(
    &self,
    session: *mut c_void,
    token: u64,
    context: u64,
    address: u64,
    output: *mut c_void,
    length: u64,
    out_copied: *mut u64
  ) -> Result<u64, AnStatus> {
    let (session_id, _record, _session_guard, _endpoint_guard, _context_guard) =
      self.admit_context_full(session, token, context)?;
    unsafe { ptr::write(out_copied, 0) };
    if length > AN_NATIVE_MAX_COPY || (length != 0 && output.is_null()) || length > isize::MAX as u64 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let (status, copied) = unsafe { self.inner.services.copy_from_native(address, output.cast(), length) };
    let _ = session_id;
    unsafe { ptr::write(out_copied, copied) };
    if status == AN_OK || status == andromeda_abi::AN_STATUS_PARTIAL {
      Ok(copied)
    } else {
      Err(status)
    }
  }

  fn admit_context_full(
    &self,
    session: *mut c_void,
    token: u64,
    context: u64
  ) -> Result<(u64, Arc<ContextRecord>, AdmissionGuard, AdmissionGuard, AdmissionGuard), AnStatus> {
    let session_id = self.validate_session(session)?;
    if token != self.inner.token || context == 0 {
      return Err(AN_STATUS_STALE);
    }
    let record = self
      .inner
      .contexts
      .lock()
      .map_err(|_| AN_STATUS_NOT_READY)?
      .get(&context)
      .cloned()
      .ok_or(AN_STATUS_STALE)?;
    if record.session_id != session_id {
      return Err(AN_STATUS_REVOKED);
    }
    if record.runtime_generation != record.endpoint.runtime_generation() {
      return Err(AN_STATUS_STALE);
    }
    let session_guard = self.inner.services.admit_session(session_id)?;
    let endpoint_guard = self.inner.endpoint_gate.admit().map_err(|_| AN_STATUS_STALE)?;
    let context_guard = record.gate.admit().map_err(|_| AN_STATUS_STALE)?;
    Ok((session_id, record, session_guard, endpoint_guard, context_guard))
  }
}

impl InterfaceProvider for NativeInterfaceOwner {
  fn resolve(&self, session_context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.resolve_for_session(session_context)
  }
}

fn owners() -> Option<&'static Mutex<HashMap<u64, Arc<NativeInterfaceOwner>>>> {
  OWNERS.get()
}

fn owner_for(token: u64) -> Result<Arc<NativeInterfaceOwner>, AnStatus> {
  if token == 0 {
    return Err(AN_STATUS_STALE);
  }
  owners()
    .and_then(|owners| owners.lock().ok()?.get(&token).cloned())
    .ok_or(AN_STATUS_STALE)
}

fn allocate_id(counter: &AtomicU64) -> Option<u64> {
  let mut current = counter.load(Ordering::Relaxed);
  loop {
    if current == 0 || current == u64::MAX {
      return None;
    }
    match counter.compare_exchange_weak(current, current + 1, Ordering::Relaxed, Ordering::Relaxed) {
      Ok(_) => return Some(current),
      Err(next) => current = next
    }
  }
}

fn canonical_info(mut info: AnNativeBindingInfoV1) -> AnNativeBindingInfoV1 {
  info.header = AnHeader {
    struct_size: size_of::<AnNativeBindingInfoV1>() as u32,
    major: NATIVE_MAJOR,
    minor: NATIVE_MINOR
  };
  info
}

fn validate_info(info: AnNativeBindingInfoV1, binding: &AnNativeBindingId) -> Result<AnNativeBindingInfoV1, AnStatus> {
  let info = canonical_info(info);
  if info.binding != *binding ||
    info.reserved != 0 ||
    info.argument_count > AN_NATIVE_MAX_ARGUMENTS ||
    !valid_kind(info.result_kind)
  {
    return Err(AN_STATUS_FAULT);
  }
  Ok(info)
}

fn valid_kind(kind: u32) -> bool {
  matches!(
    kind,
    AN_NATIVE_KIND_VOID |
      AN_NATIVE_KIND_U8 |
      AN_NATIVE_KIND_I8 |
      AN_NATIVE_KIND_U16 |
      AN_NATIVE_KIND_I16 |
      AN_NATIVE_KIND_U32 |
      AN_NATIVE_KIND_I32 |
      AN_NATIVE_KIND_U64 |
      AN_NATIVE_KIND_I64 |
      AN_NATIVE_KIND_F32 |
      AN_NATIVE_KIND_F64 |
      AN_NATIVE_KIND_ADDRESS
  )
}

fn valid_value(value: &AnNativeValueV1) -> bool {
  if value.reserved != 0 || !valid_kind(value.kind) {
    return false;
  }
  match value.kind {
    AN_NATIVE_KIND_VOID => value.bits == 0,
    AN_NATIVE_KIND_U8 | AN_NATIVE_KIND_I8 => value.bits <= u8::MAX as u64,
    AN_NATIVE_KIND_U16 | AN_NATIVE_KIND_I16 => value.bits <= u16::MAX as u64,
    AN_NATIVE_KIND_U32 | AN_NATIVE_KIND_I32 | AN_NATIVE_KIND_F32 => value.bits <= u32::MAX as u64,
    _ => true
  }
}

unsafe extern "C" fn native_open(
  session: *mut c_void,
  token: u64,
  expected: *const AnNativeHash,
  out: *mut AnNativeContext
) -> AnStatus {
  if out.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  catch_unwind(AssertUnwindSafe(|| {
    owner_for(token).and_then(|owner| owner.open(session, token, expected, out))
  }))
  .map_or(AN_STATUS_FAULT, |result| match result {
    Ok(_) => AN_OK,
    Err(status) => status
  })
}

unsafe extern "C" fn native_close(session: *mut c_void, token: u64, context: AnNativeContext) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| {
    owner_for(token).and_then(|owner| owner.close(session, token, context))
  }))
  .map_or(AN_STATUS_FAULT, |result| result.map_or_else(|status| status, |_| AN_OK))
}

unsafe extern "C" fn native_describe(
  session: *mut c_void,
  token: u64,
  context: AnNativeContext,
  binding: *const AnNativeBindingId,
  out: *mut AnNativeBindingInfoV1,
  capacity: u32
) -> AnStatus {
  if out.is_null() || binding.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if capacity < size_of::<AnNativeBindingInfoV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  catch_unwind(AssertUnwindSafe(|| {
    owner_for(token).map(|owner| owner.describe(session, token, context, binding, out))
  }))
  .map_or(AN_STATUS_FAULT, |result| match result {
    Ok(status) => status,
    Err(status) => status
  })
}

unsafe extern "C" fn native_invoke(
  session: *mut c_void,
  token: u64,
  context: AnNativeContext,
  binding: *const AnNativeBindingId,
  expected: *const AnNativeHash,
  receiver: u64,
  arguments: *const AnNativeValueV1,
  count: u32,
  out: *mut AnNativeValueV1
) -> AnStatus {
  if binding.is_null() ||
    expected.is_null() ||
    out.is_null() ||
    count > AN_NATIVE_MAX_ARGUMENTS ||
    (count != 0 && arguments.is_null())
  {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  catch_unwind(AssertUnwindSafe(|| {
    owner_for(token).map(|owner| {
      owner.invoke(
        session, token, context, binding, expected, receiver, arguments, count, out
      )
    })
  }))
  .map_or(AN_STATUS_FAULT, |result| {
    result.map_or_else(|status| status, |status| status)
  })
}

unsafe extern "C" fn native_copy_from_native(
  session: *mut c_void,
  token: u64,
  context: AnNativeContext,
  address: u64,
  output: *mut c_void,
  length: u64,
  out_copied: *mut u64
) -> AnStatus {
  if out_copied.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  catch_unwind(AssertUnwindSafe(|| {
    owner_for(token)
      .and_then(|owner| owner.copy_from_native(session, token, context, address, output, length, out_copied))
  }))
  .map_or(AN_STATUS_FAULT, |result| match result {
    Ok(copied) => {
      if copied < length {
        andromeda_abi::AN_STATUS_PARTIAL
      } else {
        AN_OK
      }
    }
    Err(status) => status
  })
}

#[cfg(test)]
thread_local! {
  static BEFORE_RESULT_WRITE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::atomic::{AtomicU32, Ordering};

  struct Endpoint {
    calls: AtomicU32,
    panic: bool,
    schema: AnNativeHash,
    contract: AnNativeHash
  }

  impl NativeEndpoint for Endpoint {
    fn schema(&self) -> AnNativeHash {
      self.schema
    }
    fn build_digest(&self) -> AnNativeHash {
      AnNativeHash { bytes: [2; 32] }
    }
    fn binding_count(&self) -> u32 {
      1
    }
    fn describe(&self, binding: &AnNativeBindingId) -> Option<AnNativeBindingInfoV1> {
      Some(AnNativeBindingInfoV1 {
        binding: *binding,
        wire_contract: self.contract,
        argument_count: 0,
        result_kind: AN_NATIVE_KIND_VOID,
        ..Default::default()
      })
    }
    unsafe fn typed_dispatch(
      &self,
      _binding: &AnNativeBindingId,
      _receiver: u64,
      _arguments: &[AnNativeValueV1],
      result: &mut AnNativeValueV1
    ) -> AnStatus {
      if self.panic {
        panic!("fixture endpoint panic");
      }
      self.calls.fetch_add(1, Ordering::Relaxed);
      *result = AnNativeValueV1 {
        kind: AN_NATIVE_KIND_VOID,
        reserved: 0,
        bits: 0
      };
      AN_OK
    }
  }

  struct Sessions;
  impl SessionAccess for Sessions {
    fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
      if context.is_null() {
        Err(AN_STATUS_INVALID_ARGUMENT)
      } else {
        Ok(context as usize as u64)
      }
    }
  }

  #[test]
  fn native_session_stays_admitted_after_dispatch_until_final_output_store() {
    let services = CommonServices::new();
    let schema = AnNativeHash { bytes: [3; 32] };
    let contract = AnNativeHash { bytes: [4; 32] };
    let endpoint = Arc::new(Endpoint {
      calls: AtomicU32::new(0),
      panic: false,
      schema,
      contract
    });
    let owner = NativeInterfaceOwner::new(endpoint.clone(), services.clone(), Arc::new(Sessions)).unwrap();
    let session = 51usize as *mut c_void;
    let mut context = 0;
    assert_eq!(
      unsafe { owner.table().open.unwrap()(session, owner.interface_token(), &schema, &mut context) },
      AN_OK
    );
    let copy = services.clone();
    let observed = Arc::new(AtomicU32::new(0));
    let witness = observed.clone();
    BEFORE_RESULT_WRITE.with(|slot| {
      *slot.borrow_mut() = Some(Box::new(move || {
        assert_eq!(endpoint.calls.load(Ordering::Acquire), 1, "dispatch body has finished");
        copy.close_session_admission(51).unwrap();
        assert!(
          !copy.session_quiescent(51),
          "final output write must still own admission"
        );
        witness.fetch_add(1, Ordering::Release);
      }))
    });
    let mut result = AnNativeValueV1::default();
    assert_eq!(
      unsafe {
        owner.table().invoke.unwrap()(
          session,
          owner.interface_token(),
          context,
          &AnNativeBindingId { bytes: [8; 16] },
          &contract,
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_OK
    );
    assert_eq!(observed.load(Ordering::Acquire), 1);
    assert!(services.session_quiescent(51));
    println!("NATIVE_OUTPUT_TAIL_BODY_DONE dispatch=finished close=nonquiet final-output=guarded returned=quiet");
  }

  #[test]
  fn value_shapes_are_strict() {
    assert!(valid_value(&AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U8,
      reserved: 0,
      bits: 255
    }));
    assert!(!valid_value(&AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U8,
      reserved: 0,
      bits: 256
    }));
    assert!(!valid_value(&AnNativeValueV1 {
      kind: 99,
      reserved: 0,
      bits: 0
    }));
  }

  #[test]
  fn contexts_are_session_bound_and_cached_tables_stale_after_deactivate() {
    let schema = AnNativeHash { bytes: [1; 32] };
    let contract = AnNativeHash { bytes: [9; 32] };
    let endpoint = Arc::new(Endpoint {
      calls: AtomicU32::new(0),
      panic: false,
      schema,
      contract
    });
    let owner = NativeInterfaceOwner::new(endpoint.clone(), CommonServices::new(), Arc::new(Sessions)).expect("owner");
    let table = owner.table();
    let session_a = 1usize as *mut c_void;
    let session_b = 2usize as *mut c_void;
    let mut context = 0;
    assert_eq!(
      unsafe { table.open.unwrap()(session_a, owner.interface_token(), &schema, &mut context) },
      AN_OK
    );
    assert_ne!(context, 0);
    let binding = AnNativeBindingId { bytes: [7; 16] };
    let mut result = AnNativeValueV1::default();
    assert_eq!(
      unsafe {
        table.invoke.unwrap()(
          session_b,
          owner.interface_token(),
          context,
          &binding,
          &contract,
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_STATUS_REVOKED
    );
    assert_eq!(
      unsafe {
        table.invoke.unwrap()(
          session_a,
          owner.interface_token(),
          context,
          &binding,
          &contract,
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_OK
    );
    assert_eq!(endpoint.calls.load(Ordering::Relaxed), 1);
    owner.deactivate();
    assert_eq!(
      unsafe {
        table.invoke.unwrap()(
          session_a,
          owner.interface_token(),
          context,
          &binding,
          &contract,
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_STATUS_STALE
    );
  }

  #[test]
  fn common_revocation_closes_native_admission() {
    let services = CommonServices::new();
    let schema = AnNativeHash { bytes: [3; 32] };
    let endpoint = Arc::new(Endpoint {
      calls: AtomicU32::new(0),
      panic: false,
      schema,
      contract: AnNativeHash { bytes: [4; 32] }
    });
    let owner = NativeInterfaceOwner::new(endpoint, services.clone(), Arc::new(Sessions)).expect("owner");
    let mut context = 0;
    let session = 3usize as *mut c_void;
    assert_eq!(
      unsafe { owner.table().open.unwrap()(session, owner.interface_token(), &schema, &mut context) },
      AN_OK
    );
    services.revoke_session(3);
    let binding = AnNativeBindingId { bytes: [8; 16] };
    let mut result = AnNativeValueV1::default();
    assert_eq!(
      unsafe {
        owner.table().invoke.unwrap()(
          session,
          owner.interface_token(),
          context,
          &binding,
          &AnNativeHash { bytes: [4; 32] },
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_STATUS_REVOKED
    );
  }

  #[test]
  fn cached_native_table_is_denied_after_common_close_without_touching_outputs() {
    let services = CommonServices::new();
    let schema = AnNativeHash { bytes: [0x31; 32] };
    let contract = AnNativeHash { bytes: [0x32; 32] };
    let owner = NativeInterfaceOwner::new(
      Arc::new(Endpoint {
        calls: AtomicU32::new(0),
        panic: false,
        schema,
        contract
      }),
      services.clone(),
      Arc::new(Sessions)
    )
    .expect("owner");
    let session = 17usize as *mut c_void;
    let mut context = 0;
    assert_eq!(
      unsafe { owner.table().open.unwrap()(session, owner.interface_token(), &schema, &mut context) },
      AN_OK
    );
    services.close_session_admission(17).expect("close admission");

    let binding = AnNativeBindingId { bytes: [0x33; 16] };
    let mut result = AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U64,
      reserved: 0,
      bits: 0xA5A5_A5A5_A5A5_A5A5
    };
    assert_eq!(
      unsafe {
        owner.table().invoke.unwrap()(
          session,
          owner.interface_token(),
          context,
          &binding,
          &contract,
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_STATUS_REVOKED
    );
    assert_eq!(result.bits, 0xA5A5_A5A5_A5A5_A5A5);

    let mut info = AnNativeBindingInfoV1 {
      binding: AnNativeBindingId { bytes: [0xA5; 16] },
      ..Default::default()
    };
    assert_eq!(
      unsafe {
        owner.table().describe.unwrap()(
          session,
          owner.interface_token(),
          context,
          &binding,
          &mut info,
          size_of::<AnNativeBindingInfoV1>() as u32
        )
      },
      AN_STATUS_REVOKED
    );
    assert_eq!(info.binding.bytes, [0xA5; 16]);

    let mut output = [0xA5u8; 8];
    let mut copied = 0xA5A5_A5A5_A5A5_A5A5;
    assert_eq!(
      unsafe {
        owner.table().copy_from_native.unwrap()(
          session,
          owner.interface_token(),
          context,
          output.as_ptr() as usize as u64,
          output.as_mut_ptr().cast(),
          output.len() as u64,
          &mut copied
        )
      },
      AN_STATUS_REVOKED
    );
    assert_eq!(output, [0xA5; 8]);
    assert_eq!(copied, 0xA5A5_A5A5_A5A5_A5A5);

    let mut denied_context = 0xA5A5_A5A5_A5A5_A5A5;
    assert_eq!(
      unsafe { owner.table().open.unwrap()(session, owner.interface_token(), &schema, &mut denied_context) },
      AN_STATUS_REVOKED
    );
    assert_eq!(denied_context, 0xA5A5_A5A5_A5A5_A5A5);

    assert_eq!(
      unsafe { owner.table().close.unwrap()(session, owner.interface_token(), context) },
      AN_OK,
      "native cleanup remains available after admission closes"
    );
  }

  #[test]
  fn endpoint_panics_are_contained_and_output_stays_deterministic() {
    let schema = AnNativeHash { bytes: [5; 32] };
    let contract = AnNativeHash { bytes: [6; 32] };
    let endpoint = Arc::new(Endpoint {
      calls: AtomicU32::new(0),
      panic: true,
      schema,
      contract
    });
    let owner = NativeInterfaceOwner::new(endpoint, CommonServices::new(), Arc::new(Sessions)).expect("owner");
    let session = 4usize as *mut c_void;
    let mut context = 0;
    assert_eq!(
      unsafe { owner.table().open.unwrap()(session, owner.interface_token(), &schema, &mut context) },
      AN_OK
    );
    let binding = AnNativeBindingId { bytes: [1; 16] };
    let mut result = AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U64,
      reserved: 0,
      bits: 99
    };
    assert_eq!(
      unsafe {
        owner.table().invoke.unwrap()(
          session,
          owner.interface_token(),
          context,
          &binding,
          &contract,
          0,
          ptr::null(),
          0,
          &mut result
        )
      },
      AN_STATUS_FAULT
    );
    assert_eq!(result, AnNativeValueV1::default());
  }
}
