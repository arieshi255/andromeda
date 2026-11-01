//! Borrowed, game-neutral command registration over `game.commands`.
//!
//! A [`Commands`] value is only a view of a host-published table. It does not
//! own registrations: callers must explicitly close, quiesce, and release
//! each returned [`CommandHandle`]. The interface is optional and does not
//! define a game-specific command syntax, chat API, or UI dispatch mechanism.

use andromeda_abi::commands::{
  AnCommandCallback, AnCommandCleanupFn, AnCommandInvocationV1, AnCommandRegisterFn, AnCommandReleaseFn,
  AnCommandSubscription, AnCommandsV1, COMMANDS_ABI_MAJOR, COMMANDS_ABI_MINOR, COMMANDS_MAX_TOKEN_LEN
};
use andromeda_abi::{self as abi, AN_OK, AN_STATUS_FAULT, AnStatus};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{MaybeUninit, offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use crate::interface::{
  borrowed_str, bytes_from_an_str, checked_output_header, checked_table_header, read_field, require_field
};
use crate::status::{Result, Status, invalid, result_from_status, table_version_error};

/// The borrowed, UTF-8 view supplied to a registered Rust callback.
///
/// The token and arguments are spans owned by the native dispatcher. Both are
/// valid only for the duration of the callback; copy any bytes or text that
/// must outlive it. The value deliberately contains no game-native pointer and
/// is not `Send` or `Sync`.
///
/// Callbacks run synchronously on the native caller's thread. Do not use this
/// value to call UI APIs, and do not move it to another thread.
pub struct CommandInvocation<'a> {
  token: &'a str,
  arguments: &'a str,
  _lifetime: PhantomData<&'a ()>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> CommandInvocation<'a> {
  pub(crate) fn new(token: &'a str, arguments: &'a str) -> Self {
    Self {
      token,
      arguments,
      _lifetime: PhantomData,
      _not_send: PhantomData
    }
  }

  /// Returns the normalized command token borrowed from the invocation.
  ///
  /// Copy it before returning if another thread or later frame needs it.
  pub fn token(&self) -> &'a str {
    self.token
  }

  /// Returns the command arguments borrowed from the invocation.
  ///
  /// The string may be empty. Its bytes are valid only until the callback
  /// returns, just like [`Self::token`].
  pub fn arguments(&self) -> &'a str {
    self.arguments
  }
}

/// A non-owning command registration identity.
///
/// Dropping or copying it never unregisters the native registration. The
/// callback and its userdata remain the registration owner's responsibility
/// until explicit cleanup has completed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CommandHandle(AnCommandSubscription);

impl CommandHandle {
  /// Returns the native subscription identity for a raw ABI integration.
  ///
  /// This does not transfer ownership and does not perform cleanup.
  pub const fn raw(self) -> AnCommandSubscription {
    self.0
  }
}

/// The native state observed during explicit command cleanup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandState {
  flags: u32
}

impl CommandState {
  /// Returns the native lifecycle flags returned by cleanup operations.
  pub const fn flags(self) -> u32 {
    self.flags
  }

  /// Returns whether admission is closed for this subscription.
  pub const fn is_closed(self) -> bool {
    self.flags & abi::lifecycle::AN_SUBSCRIPTION_CLOSED != 0
  }

  /// Returns whether no callback remains in flight.
  pub const fn is_quiescent(self) -> bool {
    self.flags & abi::lifecycle::AN_SUBSCRIPTION_QUIESCENT != 0
  }
}

/// A validated borrowed `game.commands` v1 table.
///
/// This service is optional: obtain it through [`crate::Host::commands`], and
/// treat an unsupported/not-found status as a capability absence. It is
/// synchronous and native-thread driven; it is not a queue onto the UI thread.
pub struct Commands<'a> {
  context: *mut c_void,
  register_command: AnCommandRegisterFn,
  unregister: AnCommandCleanupFn,
  quiescence: AnCommandCleanupFn,
  release: AnCommandReleaseFn,
  _lifetime: PhantomData<&'a AnCommandsV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Commands<'a> {
  pub(crate) fn from_raw(ptr: *const AnCommandsV1, size: u32, context: *mut c_void) -> Result<Self> {
    let checked_size = checked_table_header(ptr, COMMANDS_ABI_MAJOR, COMMANDS_ABI_MINOR)?;
    if checked_size != size {
      return Err(table_version_error());
    }
    let bytes = ptr.cast::<u8>();
    require_field::<Option<AnCommandRegisterFn>>(size, offset_of!(AnCommandsV1, register_command))?;
    require_field::<Option<AnCommandCleanupFn>>(size, offset_of!(AnCommandsV1, unregister))?;
    require_field::<Option<AnCommandCleanupFn>>(size, offset_of!(AnCommandsV1, quiescence))?;
    require_field::<Option<AnCommandReleaseFn>>(size, offset_of!(AnCommandsV1, release))?;
    Ok(Self {
      context,
      register_command: read_field::<Option<AnCommandRegisterFn>>(
        bytes,
        size,
        offset_of!(AnCommandsV1, register_command)
      )?
      .ok_or(crate::status::unsupported())?,
      unregister: read_field::<Option<AnCommandCleanupFn>>(bytes, size, offset_of!(AnCommandsV1, unregister))?
        .ok_or(crate::status::unsupported())?,
      quiescence: read_field::<Option<AnCommandCleanupFn>>(bytes, size, offset_of!(AnCommandsV1, quiescence))?
        .ok_or(crate::status::unsupported())?,
      release: read_field::<Option<AnCommandReleaseFn>>(bytes, size, offset_of!(AnCommandsV1, release))?
        .ok_or(crate::status::unsupported())?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  /// Registers a static Rust callback.
  ///
  /// The SDK stores only the non-owning `'static` reference; it does not
  /// allocate, own, or retain a closure. `Send + Sync` are required because
  /// native delivery may occur on a thread other than plugin start and may be
  /// concurrent with other native work. Use a function item or a `static`
  /// function value whose state is itself synchronized (for example, atomics).
  /// Do not capture `&mut self`, and do not use this as a safe owned-closure
  /// registration API.
  ///
  /// The callback receives borrowed [`CommandInvocation`] spans and must not
  /// call UI APIs. A non-OK callback status is returned to the native
  /// dispatcher; a panic or an otherwise invalid callback result is reported
  /// as [`andromeda_abi::AN_STATUS_FAULT`].
  /// The static value must remain available through the complete unregister,
  /// quiescence, and release sequence (a true `static` naturally does so).
  pub fn register_static<F>(&self, token: &str, callback: &'static F) -> Result<CommandHandle>
  where
    F: for<'call> Fn(CommandInvocation<'call>) -> Result<()> + Send + Sync + 'static
  {
    self.register_impl(token, Some(static_callback::<F>), callback as *const F as *mut c_void)
  }

  /// Registers an ABI callback without adapting it to the safe Rust facade.
  ///
  /// # Safety
  ///
  /// `callback` and `userdata` must remain valid and synchronized for every
  /// synchronous native delivery until [`Commands::unregister`] has returned
  /// a closed state and [`Commands::quiescence`] has returned a quiescent
  /// state. The caller must ensure that no callback uses `userdata` while it
  /// is destroyed. [`Commands::release`] must be called only after both
  /// states have been observed. The SDK never frees `userdata`.
  pub unsafe fn register_raw(
    &self,
    token: &str,
    callback: AnCommandCallback,
    userdata: *mut c_void
  ) -> Result<CommandHandle> {
    self.register_impl(token, Some(callback), userdata)
  }

  fn register_impl(
    &self,
    token: &str,
    callback: Option<AnCommandCallback>,
    userdata: *mut c_void
  ) -> Result<CommandHandle> {
    if token.is_empty() || token.len() > COMMANDS_MAX_TOKEN_LEN {
      return Err(invalid());
    }
    let mut output = MaybeUninit::<AnCommandSubscription>::uninit();
    let status = unsafe {
      (self.register_command)(
        self.context,
        borrowed_str(token),
        callback,
        userdata,
        output.as_mut_ptr(),
        size_of::<AnCommandSubscription>() as u32
      )
    };
    result_from_status(status)?;
    Ok(CommandHandle(unsafe { output.assume_init() }))
  }

  fn cleanup(&self, function: AnCommandCleanupFn, handle: CommandHandle) -> Result<CommandState> {
    let mut output = MaybeUninit::<abi::lifecycle::AnSubscriptionStateV1>::uninit();
    let status = unsafe {
      function(
        self.context,
        handle.0,
        output.as_mut_ptr(),
        size_of::<abi::lifecycle::AnSubscriptionStateV1>() as u32
      )
    };
    result_from_status(status)?;
    let state = unsafe { output.assume_init() };
    let size = checked_output_header(&state, size_of::<abi::lifecycle::AnSubscriptionStateV1>() as u32)?;
    let flags = read_field::<u32>(
      (&state as *const abi::lifecycle::AnSubscriptionStateV1).cast::<u8>(),
      size,
      offset_of!(abi::lifecycle::AnSubscriptionStateV1, flags)
    )?;
    Ok(CommandState { flags })
  }

  /// Closes a registration without waiting for native callbacks to finish.
  ///
  /// After this returns with [`CommandState::is_closed`] true, new delivery is
  /// rejected, but callbacks already admitted may still be in flight. Keep the
  /// static callback or raw userdata alive until quiescence is observed.
  pub fn unregister(&self, handle: CommandHandle) -> Result<CommandState> {
    self.cleanup(self.unregister, handle)
  }

  /// Queries whether callback delivery is quiescent after unregistering.
  ///
  /// This call is nonblocking and never drains or joins a callback. Repeat it
  /// later according to the native service's contract; only release after a
  /// result reports both closed and quiescent. Releasing early is rejected and
  /// destroying raw userdata early is unsafe.
  pub fn quiescence(&self, handle: CommandHandle) -> Result<CommandState> {
    self.cleanup(self.quiescence, handle)
  }

  /// Releases native registration storage after explicit quiescence.
  ///
  /// The native service rejects this operation unless the registration is
  /// already closed and quiescent. This method does not unregister, wait, or
  /// free a Rust callback value; the caller owns that sequencing and storage.
  pub fn release(&self, handle: CommandHandle) -> Result<()> {
    result_from_status(unsafe { (self.release)(self.context, handle.0) })
  }
}

unsafe extern "C" fn static_callback<F>(userdata: *mut c_void, invocation: *const AnCommandInvocationV1) -> AnStatus
where
  F: for<'call> Fn(CommandInvocation<'call>) -> Result<()> + Send + Sync + 'static
{
  let result = catch_unwind(AssertUnwindSafe(|| {
    if userdata.is_null() || invocation.is_null() {
      return Err(invalid());
    }
    let size = checked_table_header(invocation, COMMANDS_ABI_MAJOR, COMMANDS_ABI_MINOR)?;
    require_field::<u32>(size, offset_of!(AnCommandInvocationV1, reserved))?;
    require_field::<abi::AnStr>(size, offset_of!(AnCommandInvocationV1, token))?;
    require_field::<abi::AnStr>(size, offset_of!(AnCommandInvocationV1, arguments))?;
    let bytes = invocation.cast::<u8>();
    let reserved = read_field::<u32>(bytes, size, offset_of!(AnCommandInvocationV1, reserved))?;
    if reserved != 0 {
      return Err(invalid());
    }
    let token = read_field::<abi::AnStr>(bytes, size, offset_of!(AnCommandInvocationV1, token))?;
    let arguments = read_field::<abi::AnStr>(bytes, size, offset_of!(AnCommandInvocationV1, arguments))?;
    let token = core::str::from_utf8(unsafe { bytes_from_an_str(token)? }).map_err(|_| invalid())?;
    let arguments = core::str::from_utf8(unsafe { bytes_from_an_str(arguments)? }).map_err(|_| invalid())?;
    let callback = unsafe { &*userdata.cast::<F>() };
    callback(CommandInvocation::new(token, arguments))
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(Status(status))) if status != AN_OK => status,
    Ok(Err(_)) | Err(_) => AN_STATUS_FAULT
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::AnHeader;
  use core::ptr;
  use core::sync::atomic::{AtomicUsize, Ordering};
  use std::sync::Mutex;

  static CALLS: AtomicUsize = AtomicUsize::new(0);
  static CALLBACK: fn(CommandInvocation<'_>) -> Result<()> = |invocation| {
    assert_eq!(invocation.token(), "test");
    assert_eq!(invocation.arguments(), "args");
    CALLS.fetch_add(1, Ordering::Relaxed);
    Ok(())
  };

  fn zero_error(_: CommandInvocation<'_>) -> Result<()> {
    Err(Status(AN_OK))
  }

  fn panicking(_: CommandInvocation<'_>) -> Result<()> {
    panic!("body marker")
  }

  fn unknown_error(_: CommandInvocation<'_>) -> Result<()> {
    Err(Status(-1234))
  }

  static SAVED_CALLBACK: Mutex<Option<AnCommandCallback>> = Mutex::new(None);
  static SAVED_USERDATA: AtomicUsize = AtomicUsize::new(0);
  static COMMAND_TEST_LOCK: Mutex<()> = Mutex::new(());

  fn invocation() -> AnCommandInvocationV1 {
    AnCommandInvocationV1 {
      header: AnHeader {
        struct_size: size_of::<AnCommandInvocationV1>() as u32,
        major: COMMANDS_ABI_MAJOR,
        minor: COMMANDS_ABI_MINOR
      },
      reserved: 0,
      token: borrowed_str("test"),
      arguments: borrowed_str("args")
    }
  }

  unsafe extern "C" fn callback_table_register(
    _: *mut c_void,
    _: abi::AnStr,
    callback: Option<AnCommandCallback>,
    userdata: *mut c_void,
    output: *mut AnCommandSubscription,
    _: u32
  ) -> AnStatus {
    unsafe {
      output.write(AnCommandSubscription {
        interface_tag: 1,
        owner_generation: 1,
        session_generation: 1,
        slot: 1,
        generation: 1
      })
    };
    *SAVED_CALLBACK.lock().unwrap() = callback;
    SAVED_USERDATA.store(userdata as usize, Ordering::Release);
    AN_OK
  }

  unsafe extern "C" fn cleanup_table(
    _: *mut c_void,
    _: AnCommandSubscription,
    output: *mut abi::lifecycle::AnSubscriptionStateV1,
    _: u32
  ) -> AnStatus {
    unsafe {
      output.write(abi::lifecycle::AnSubscriptionStateV1 {
        header: AnHeader {
          struct_size: size_of::<abi::lifecycle::AnSubscriptionStateV1>() as u32,
          major: abi::ABI_MAJOR,
          minor: abi::ABI_MINOR
        },
        flags: abi::lifecycle::AN_SUBSCRIPTION_CLOSED | abi::lifecycle::AN_SUBSCRIPTION_QUIESCENT
      });
    }
    AN_OK
  }

  unsafe extern "C" fn release_table(_: *mut c_void, _: AnCommandSubscription) -> AnStatus {
    AN_OK
  }

  static TABLE: AnCommandsV1 = AnCommandsV1 {
    header: AnHeader {
      struct_size: size_of::<AnCommandsV1>() as u32,
      major: COMMANDS_ABI_MAJOR,
      minor: COMMANDS_ABI_MINOR
    },
    register_command: Some(callback_table_register),
    unregister: Some(cleanup_table),
    quiescence: Some(cleanup_table),
    release: Some(release_table)
  };

  #[test]
  fn static_callback_is_validated_and_invoked() {
    let _lock = COMMAND_TEST_LOCK.lock().unwrap();
    CALLS.store(0, Ordering::Relaxed);
    *SAVED_CALLBACK.lock().unwrap() = None;
    SAVED_USERDATA.store(0, Ordering::Release);
    let commands = Commands::from_raw(&TABLE, size_of::<AnCommandsV1>() as u32, ptr::null_mut()).unwrap();
    let handle = commands.register_static("test", &CALLBACK).unwrap();
    let callback = SAVED_CALLBACK.lock().unwrap().expect("registered callback");
    let userdata = SAVED_USERDATA.load(Ordering::Acquire);
    let invocation = invocation();
    assert_eq!(unsafe { callback(userdata as *mut c_void, &invocation) }, AN_OK);
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    let state = commands.unregister(handle).unwrap();
    assert!(state.is_closed() && state.is_quiescent());
    commands.release(handle).unwrap();
  }

  #[test]
  fn malformed_or_short_tables_are_rejected() {
    let mut short = TABLE;
    short.header.struct_size = offset_of!(AnCommandsV1, release) as u32;
    assert!(matches!(
      Commands::from_raw(&short, short.header.struct_size, ptr::null_mut()),
      Err(Status(abi::AN_STATUS_UNSUPPORTED))
    ));
  }

  #[test]
  fn callback_maps_zero_error_and_panics_to_fault() {
    static ZERO: fn(CommandInvocation<'_>) -> Result<()> = zero_error;
    static PANIC: fn(CommandInvocation<'_>) -> Result<()> = panicking;
    static UNKNOWN: fn(CommandInvocation<'_>) -> Result<()> = unknown_error;
    let invocation = invocation();
    assert_eq!(
      unsafe {
        static_callback::<fn(CommandInvocation<'_>) -> Result<()>>(&ZERO as *const _ as *mut c_void, &invocation)
      },
      AN_STATUS_FAULT
    );
    assert_eq!(
      unsafe {
        static_callback::<fn(CommandInvocation<'_>) -> Result<()>>(&UNKNOWN as *const _ as *mut c_void, &invocation)
      },
      -1234
    );
    assert_eq!(
      unsafe {
        static_callback::<fn(CommandInvocation<'_>) -> Result<()>>(&PANIC as *const _ as *mut c_void, &invocation)
      },
      AN_STATUS_FAULT
    );
  }

  #[test]
  fn malformed_invocations_are_rejected_before_user_code() {
    let mut reserved = invocation();
    reserved.reserved = 1;
    assert_eq!(
      unsafe {
        static_callback::<fn(CommandInvocation<'_>) -> Result<()>>(&CALLBACK as *const _ as *mut c_void, &reserved)
      },
      abi::AN_STATUS_INVALID_ARGUMENT
    );

    let bad_utf8 = [0xff];
    let mut invalid_utf8 = invocation();
    invalid_utf8.token = abi::AnStr {
      ptr: bad_utf8.as_ptr(),
      len: bad_utf8.len() as u64
    };
    assert_eq!(
      unsafe {
        static_callback::<fn(CommandInvocation<'_>) -> Result<()>>(&CALLBACK as *const _ as *mut c_void, &invalid_utf8)
      },
      abi::AN_STATUS_INVALID_ARGUMENT
    );
  }

  #[test]
  fn registered_callback_can_be_delivered_concurrently_after_registration() {
    let _lock = COMMAND_TEST_LOCK.lock().unwrap();
    CALLS.store(0, Ordering::Relaxed);
    *SAVED_CALLBACK.lock().unwrap() = None;
    SAVED_USERDATA.store(0, Ordering::Release);
    let commands = Commands::from_raw(&TABLE, size_of::<AnCommandsV1>() as u32, ptr::null_mut()).unwrap();
    let handle = commands.register_static("test", &CALLBACK).unwrap();
    let callback = SAVED_CALLBACK.lock().unwrap().expect("registered callback");
    let userdata = SAVED_USERDATA.load(Ordering::Acquire);
    std::thread::scope(|scope| {
      for _ in 0..8 {
        scope.spawn(|| {
          let invocation = invocation();
          assert_eq!(unsafe { callback(userdata as *mut c_void, &invocation) }, AN_OK);
        });
      }
    });
    assert_eq!(CALLS.load(Ordering::Relaxed), 8);
    commands.unregister(handle).unwrap();
    commands.quiescence(handle).unwrap();
    commands.release(handle).unwrap();
  }
}
