//! Typed family adapters around the shared command policy and hook lifetime.
//! Pointers are converted only at their own generated ABI boundary.
use super::ChatCommandFn;
use andromeda_common::services::{HookAccess, HookLease, InstalledHook};
use andromeda_ffxiv_api::native::recovered33::candidate_hooks::Binding_fba0b11602baFn as RecoveredFn;
use std::ffi::c_void;

#[derive(Clone, Copy)]
pub(super) enum Original {
  Pinned(ChatCommandFn),
  Recovered33(RecoveredFn)
}

impl Original {
  pub fn same(self, other: Self) -> bool {
    match (self, other) {
      (Self::Pinned(a), Self::Pinned(b)) => a as usize == b as usize,
      (Self::Recovered33(a), Self::Recovered33(b)) => a as usize == b as usize,
      _ => false
    }
  }

  pub unsafe fn call(self, receiver: *mut c_void, message: *const c_void, ui: *mut c_void) -> i32 {
    match self {
      Self::Pinned(function) => unsafe { function(receiver.cast(), message.cast_mut().cast(), ui.cast()) },
      Self::Recovered33(function) => unsafe { function(receiver.cast(), message.cast_mut().cast(), ui) }
    }
  }
}

pub(super) enum Access {
  Pinned(HookAccess<ChatCommandFn>),
  Recovered33(HookAccess<RecoveredFn>)
}

pub(super) enum Lease {
  Pinned(HookLease<ChatCommandFn>),
  Recovered33(HookLease<RecoveredFn>)
}

impl Access {
  pub fn enter(&self) -> Option<Lease> {
    match self {
      Self::Pinned(access) => access.enter().map(Lease::Pinned),
      Self::Recovered33(access) => access.enter().map(Lease::Recovered33)
    }
  }
}

impl Lease {
  pub fn original(&self) -> Original {
    match self {
      Self::Pinned(lease) => Original::Pinned(lease.original()),
      Self::Recovered33(lease) => Original::Recovered33(lease.original())
    }
  }

  pub fn policy_allowed(&self) -> bool {
    match self {
      Self::Pinned(lease) => lease.policy_allowed(),
      Self::Recovered33(lease) => lease.policy_allowed()
    }
  }
}

pub(super) enum Installed {
  Pinned(InstalledHook<ChatCommandFn>),
  Recovered33(InstalledHook<RecoveredFn>)
}

impl Installed {
  pub fn cancel(&self) {
    match self {
      Self::Pinned(hook) => hook.cancel(),
      Self::Recovered33(hook) => hook.cancel()
    }
  }
}

impl From<HookAccess<ChatCommandFn>> for Access {
  fn from(access: HookAccess<ChatCommandFn>) -> Self {
    Self::Pinned(access)
  }
}
impl From<HookAccess<RecoveredFn>> for Access {
  fn from(access: HookAccess<RecoveredFn>) -> Self {
    Self::Recovered33(access)
  }
}
impl From<InstalledHook<ChatCommandFn>> for Installed {
  fn from(hook: InstalledHook<ChatCommandFn>) -> Self {
    Self::Pinned(hook)
  }
}
impl From<InstalledHook<RecoveredFn>> for Installed {
  fn from(hook: InstalledHook<RecoveredFn>) -> Self {
    Self::Recovered33(hook)
  }
}
