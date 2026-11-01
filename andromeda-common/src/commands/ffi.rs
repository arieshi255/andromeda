use super::*;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  panic::{AssertUnwindSafe, catch_unwind},
  sync::{Arc, Mutex, OnceLock}
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<CommandService>>>> = OnceLock::new();

pub(super) fn bind(context: usize, service: Arc<CommandService>) -> Result<(), AnStatus> {
  let mut routes = ROUTES
    .get_or_init(|| Mutex::new(HashMap::new()))
    .lock()
    .map_err(|_| AN_STATUS_FAULT)?;
  if routes.get(&context).is_some_and(|old| !Arc::ptr_eq(old, &service)) {
    return Err(AN_STATUS_STALE);
  }
  routes.insert(context, service);
  Ok(())
}

fn owner(context: *mut c_void) -> Result<Arc<CommandService>, AnStatus> {
  ROUTES
    .get()
    .and_then(|routes| routes.lock().ok()?.get(&(context as usize)).cloned())
    .ok_or(AN_STATUS_REVOKED)
}

unsafe fn output<T: Default>(pointer: *mut T, capacity: u32) -> Result<(), AnStatus> {
  if pointer.is_null() || (pointer as usize) % align_of::<T>() != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if capacity < size_of::<T>() as u32 {
    return Err(AN_STATUS_BUFFER_TOO_SMALL);
  }
  unsafe { pointer.write(T::default()) };
  Ok(())
}

fn guarded(operation: impl FnOnce() -> Result<(), AnStatus>) -> AnStatus {
  catch_unwind(AssertUnwindSafe(operation))
    .unwrap_or(Err(AN_STATUS_FAULT))
    .map_or_else(|status| status, |_| AN_OK)
}

unsafe extern "C" fn register(
  context: *mut c_void,
  token: AnStr,
  callback: Option<AnCommandCallback>,
  userdata: *mut c_void,
  output_handle: *mut AnCommandSubscription,
  capacity: u32
) -> AnStatus {
  guarded(|| {
    unsafe { output(output_handle, capacity) }?;
    let callback = callback.ok_or(AN_STATUS_INVALID_ARGUMENT)?;
    if token.ptr.is_null() ||
      token.len == 0 ||
      token.len > COMMANDS_MAX_TOKEN_LEN as u64 ||
      token.len > usize::MAX as u64
    {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let bytes = unsafe { std::slice::from_raw_parts(token.ptr, token.len as usize) };
    let name = canonical_token(bytes)?.to_string();
    let handle = owner(context)?.register(context, name, callback, userdata as usize)?;
    unsafe { output_handle.write(handle) };
    Ok(())
  })
}

unsafe fn cleanup(
  context: *mut c_void,
  handle: AnCommandSubscription,
  output_state: *mut AnSubscriptionStateV1,
  capacity: u32,
  cancel: bool
) -> AnStatus {
  guarded(|| {
    unsafe { output(output_state, capacity) }?;
    let state = owner(context)?.cleanup(context, handle, cancel, false)?;
    unsafe { output_state.write(state) };
    Ok(())
  })
}

unsafe extern "C" fn unregister(
  context: *mut c_void,
  handle: AnCommandSubscription,
  output_state: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus {
  unsafe { cleanup(context, handle, output_state, capacity, true) }
}

unsafe extern "C" fn quiescence(
  context: *mut c_void,
  handle: AnCommandSubscription,
  output_state: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus {
  unsafe { cleanup(context, handle, output_state, capacity, false) }
}

unsafe extern "C" fn release(context: *mut c_void, handle: AnCommandSubscription) -> AnStatus {
  guarded(|| owner(context)?.cleanup(context, handle, false, true).map(|_| ()))
}

pub(super) static TABLE: AnCommandsV1 = AnCommandsV1 {
  header: AnHeader {
    struct_size: size_of::<AnCommandsV1>() as u32,
    major: COMMANDS_ABI_MAJOR,
    minor: COMMANDS_ABI_MINOR
  },
  register_command: Some(register),
  unregister: Some(unregister),
  quiescence: Some(quiescence),
  release: Some(release)
};

#[cfg(test)]
mod tests {
  use super::*;
  use std::mem::size_of;

  unsafe extern "C" fn callback(_: *mut c_void, _: *const AnCommandInvocationV1) -> AnStatus {
    AN_OK
  }

  #[test]
  fn oversized_token_is_rejected_before_pointer_slice() {
    let mut output = AnCommandSubscription::default();
    let token = AnStr {
      ptr: 1usize as *const u8,
      len: (COMMANDS_MAX_TOKEN_LEN + 1) as u64
    };
    let status = unsafe {
      register(
        std::ptr::null_mut(),
        token,
        Some(callback),
        std::ptr::null_mut(),
        &mut output,
        size_of::<AnCommandSubscription>() as u32
      )
    };
    assert_eq!(status, AN_STATUS_INVALID_ARGUMENT);
  }
}
