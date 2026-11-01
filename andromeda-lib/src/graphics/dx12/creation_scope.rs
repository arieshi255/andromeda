//! Thread-local suppression for internal DX12 bridge/native creation.

use std::{cell::Cell, marker::PhantomData, rc::Rc};

thread_local! {
  static DEPTH: Cell<u32> = const { Cell::new(0) };
}

pub(crate) struct CreationScope {
  _not_send: PhantomData<Rc<()>>
}

impl CreationScope {
  pub(crate) fn enter() -> Self {
    DEPTH.with(|depth| depth.set(depth.get().saturating_add(1)));
    Self { _not_send: PhantomData }
  }

  pub(crate) fn active() -> bool {
    DEPTH.with(|depth| depth.get() != 0)
  }
}

impl Drop for CreationScope {
  fn drop(&mut self) {
    DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
  }
}

#[cfg(test)]
mod tests {
  use super::CreationScope;

  #[test]
  fn nested_creation_scope_is_depth_counted() {
    assert!(!CreationScope::active());
    let outer = CreationScope::enter();
    assert!(CreationScope::active());
    let inner = CreationScope::enter();
    assert!(CreationScope::active());
    drop(inner);
    assert!(CreationScope::active());
    drop(outer);
    assert!(!CreationScope::active());
  }
}
