//! Typed Win64 call wrappers.
//!
//! There is intentionally no `call(address, args...)` escape hatch.  A
//! wrapper can only be created from a target validated by a live context, and
//! invocation is unsafe because native lifetime/thread contracts remain the
//! caller's responsibility. On non-Windows hosts the placeholder Rust-ABI
//! types below exist only so resolution tests can compile; every call returns
//! [`CallError::UnsupportedPlatform`]. They are not native-compatible fallbacks.

use core::marker::PhantomData;

use super::context::{Address, ContextStamp, NativeExecutionContext, NativeProvider, ValidatedTarget};
use super::error::ContextError;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiFn0<R> = unsafe extern "win64" fn() -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiFn0<R> = unsafe extern "Rust" fn() -> R;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiFn2<A, B, R> = unsafe extern "win64" fn(A, B) -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiFn2<A, B, R> = unsafe extern "Rust" fn(A, B) -> R;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiFn1<A, R> = unsafe extern "win64" fn(A) -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiFn1<A, R> = unsafe extern "Rust" fn(A) -> R;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiFn3<A, B, C, R> = unsafe extern "win64" fn(A, B, C) -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiFn3<A, B, C, R> = unsafe extern "Rust" fn(A, B, C) -> R;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiFn6<A, B, C, D, E, F, R> = unsafe extern "win64" fn(A, B, C, D, E, F) -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiFn6<A, B, C, D, E, F, R> = unsafe extern "Rust" fn(A, B, C, D, E, F) -> R;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiCallback1<A, R> = unsafe extern "win64" fn(A) -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiCallback1<A, R> = unsafe extern "Rust" fn(A) -> R;

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
type AbiCallbackCaller1<A, R> = unsafe extern "win64" fn(AbiCallback1<A, R>, A) -> R;
#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
type AbiCallbackCaller1<A, R> = unsafe extern "Rust" fn(AbiCallback1<A, R>, A) -> R;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallError {
  Context(ContextError),
  UnsupportedPlatform
}

impl From<ContextError> for CallError {
  fn from(value: ContextError) -> Self {
    Self::Context(value)
  }
}

pub struct Direct0<R> {
  target: ValidatedTarget,
  marker: PhantomData<fn() -> R>
}

impl<R> Direct0<R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The target has the exact generated Win64 `fn() -> R` signature, and the
  /// native target/thread/lifetime obligations are satisfied by the caller.
  pub unsafe fn call<P: NativeProvider>(&self, context: &NativeExecutionContext<'_, P>) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn0<R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function() });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = address;
      Err(CallError::UnsupportedPlatform)
    }
  }
}

pub struct Direct2<A, B, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(A, B) -> R>
}

pub struct Direct1<A, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(A) -> R>
}

impl<A, R> Direct1<A, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The target has the exact generated Win64 `(A) -> R` signature; `value`
  /// and the native target's lifetime/thread requirements are valid.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    value: A
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn1<A, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(value) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, value);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

impl<A, B, R> Direct2<A, B, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The target has the exact generated Win64 `(A, B) -> R` signature, with
  /// native representation-compatible arguments and return value.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    first: A,
    second: B
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn2<A, B, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(first, second) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, first, second);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

pub struct Direct3<A, B, C, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(A, B, C) -> R>
}

impl<A, B, C, R> Direct3<A, B, C, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The target has the exact generated Win64 `(A, B, C) -> R` signature and
  /// the caller upholds all native lifetime and thread-affinity obligations.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    first: A,
    second: B,
    third: C
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn3<A, B, C, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(first, second, third) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, first, second, third);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

pub struct Direct6<A, B, C, D, E, F, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(A, B, C, D, E, F) -> R>
}

impl<A, B, C, D, E, F, R> Direct6<A, B, C, D, E, F, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The target has the exact generated Win64 six-argument signature. Every
  /// argument and return type must use the reviewed native ABI lowering.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    first: A,
    second: B,
    third: C,
    fourth: D,
    fifth: E,
    sixth: F
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn6<A, B, C, D, E, F, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(first, second, third, fourth, fifth, sixth) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, first, second, third, fourth, fifth, sixth);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

pub struct Member2<S, A, B, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(*mut S, A, B) -> R>
}

impl<S, A, B, R> Member2<S, A, B, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The target has the exact generated Win64 member signature with `receiver`
  /// as its first parameter; `receiver` is a valid live native object for the
  /// duration of the call.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    receiver: *mut S,
    first: A,
    second: B
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn3<*mut S, A, B, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(receiver, first, second) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, receiver, first, second);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

pub struct Virtual2<S, A, B, R> {
  origin: ContextStamp,
  object: Address,
  base_offset: i64,
  slot: u32,
  domain: super::context::TargetDomain,
  marker: PhantomData<fn(*mut S, A, B) -> R>
}

/// Exact-arity one-argument virtual wrapper used by generated methods whose
/// native signature has one explicit parameter.
pub struct Virtual1<S, A, R> {
  origin: ContextStamp,
  object: Address,
  base_offset: i64,
  slot: u32,
  domain: super::context::TargetDomain,
  marker: PhantomData<fn(*mut S, A) -> R>
}

impl<S, A, R> Virtual1<S, A, R> {
  pub fn new<P: NativeProvider>(
    context: &NativeExecutionContext<'_, P>,
    object: Address,
    base_offset: i64,
    slot: u32,
    domain: super::context::TargetDomain
  ) -> Result<Self, ContextError> {
    context.ensure_live()?;
    Ok(Self {
      origin: context.stamp(),
      object,
      base_offset,
      slot,
      domain,
      marker: PhantomData
    })
  }

  /// # Safety
  /// The generated virtual signature is exactly `(*mut S, A) -> R`; the
  /// selected object/subobject remains live and thread-valid for the call.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    value: A
  ) -> Result<R, CallError> {
    context.ensure_stamp(self.origin)?;
    let (target, adjusted_receiver) = context.virtual_target(self.object, self.base_offset, self.slot, self.domain)?;
    let address = context.revalidate(target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn2<*mut S, A, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(adjusted_receiver as *mut S, value) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, adjusted_receiver, value);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

impl<S, A, B, R> Virtual2<S, A, B, R> {
  pub fn new<P: NativeProvider>(
    context: &NativeExecutionContext<'_, P>,
    object: Address,
    base_offset: i64,
    slot: u32,
    domain: super::context::TargetDomain
  ) -> Result<Self, ContextError> {
    // Construction records the dispatch recipe only. The vtable and target
    // are intentionally reread for every invocation.
    context.ensure_live()?;
    Ok(Self {
      origin: context.stamp(),
      object,
      base_offset,
      slot,
      domain,
      marker: PhantomData
    })
  }

  /// # Safety
  /// The generated virtual signature matches the selected slot, and the
  /// object/subobject remains live and thread-valid for the call.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    first: A,
    second: B
  ) -> Result<R, CallError> {
    // Check the originating provider/generation before any object or vtable
    // read. A wrapper cannot be transplanted to another context.
    context.ensure_stamp(self.origin)?;
    let (target, adjusted_receiver) = context.virtual_target(self.object, self.base_offset, self.slot, self.domain)?;
    // virtual_target validates liveness after rereading the vtable and target;
    // revalidate also checks the target immediately before the call.
    let address = context.revalidate(target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiFn3<*mut S, A, B, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(adjusted_receiver as *mut S, first, second) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, adjusted_receiver, first, second);
      Err(CallError::UnsupportedPlatform)
    }
  }
}

/// A validated address for a native callback target.
///
/// This value validates an address; it does not own or retain callback code,
/// captured state, userdata, or the module backing the address. The caller
/// must keep all of them valid through every subsequent native use, including
/// uses after a registration call returns, and must unregister and quiesce any
/// native registration before releasing them. Callback code must not unwind
/// across the Win64 ABI. There is no safe automatic registration or lifetime
/// guarantee supplied by this wrapper.
pub struct Callback1<A, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(A) -> R>
}

impl<A, R> Callback1<A, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The callback has the exact generated Win64 `(A) -> R` signature. Its
  /// code, captured state, userdata, and backing module must remain valid for
  /// this and every subsequent native use; no callback may unwind across the
  /// ABI. If native code retained the callback, the caller must unregister and
  /// establish quiescence before releasing any of those resources.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    value: A
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiCallback1<A, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(value) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, value);
      Err(CallError::UnsupportedPlatform)
    }
  }

  /// # Safety
  /// The caller must retain the callback target and use it only with the
  /// matching generated Win64 callback signature. This raw function pointer
  /// does not extend code, userdata, captured-state, or module lifetime.
  unsafe fn raw<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>
  ) -> Result<AbiCallback1<A, R>, CallError> {
    let address = context.revalidate(self.target)?;
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      return Ok(unsafe { core::mem::transmute_copy(&address) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = address;
      Err(CallError::UnsupportedPlatform)
    }
  }
}

/// Calls a native entry point that consumes a callback for the duration of a
/// single call. It does not implement registration or lifetime management.
/// Any native API that retains the callback requires an explicit unregister
/// and quiescence protocol before callback state or its backing module is
/// released.
pub struct CallbackCaller1<A, R> {
  target: ValidatedTarget,
  marker: PhantomData<fn(Callback1<A, R>, A) -> R>
}

impl<A, R> CallbackCaller1<A, R> {
  pub fn new(target: ValidatedTarget) -> Self {
    Self {
      target,
      marker: PhantomData
    }
  }

  /// # Safety
  /// The caller retains `callback`, its code/state/userdata, and both backing
  /// modules for the complete native call and any subsequent native use. Both
  /// targets use the exact generated Win64 signatures, and no callback may
  /// unwind across the ABI. This method does not automatically unregister or
  /// quiesce a callback retained by native code.
  pub unsafe fn call<P: NativeProvider>(
    &self,
    context: &NativeExecutionContext<'_, P>,
    callback: &Callback1<A, R>,
    value: A
  ) -> Result<R, CallError> {
    let address = context.revalidate(self.target)?;
    let callback = unsafe { callback.raw(context)? };
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let function: AbiCallbackCaller1<A, R> = unsafe { core::mem::transmute_copy(&address) };
      return Ok(unsafe { function(callback, value) });
    }
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = (address, callback, value);
      Err(CallError::UnsupportedPlatform)
    }
  }
}
