//! Copied equivalent of the recovered UInt getter, with bounded override work.
use super::*;
use andromeda_ffxiv_api::native::recovered33::client::common::configuration::{
  ConfigBasePrefix, ConfigBasePrefixView, ConfigEntry, ConfigEntryView
};

fn lookup<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  address: u64,
  index: u32,
  path: &mut Vec<u64>,
  budget: &mut usize
) -> Result<Option<u32>, ContextError> {
  if *budget == 0 || path.len() >= 8 || path.contains(&address) {
    return Err(ContextError::NotReadable);
  }
  *budget -= 1;
  path.push(address);
  let bytes = field::<_, { ConfigBasePrefix::SOURCE_DECLARED_EXTENT }>(
    context,
    address,
    ConfigBasePrefix::SOURCE_DECLARED_EXTENT,
    0
  )?;
  let view = ConfigBasePrefixView::new(&bytes).ok_or(ContextError::NotReadable)?;
  let mut selected = None;
  for pointer in [view.override0(), view.override1(), view.override2(), view.override3()] {
    let pointer = pointer.ok_or(ContextError::NotReadable)? as u64;
    if pointer != 0 {
      selected = lookup(context, pointer, index, path, budget)?;
      if selected.is_some() {
        break;
      }
    }
  }
  if selected.is_none() {
    let count = view.config_count().ok_or(ContextError::NotReadable)?;
    if count > 4096 {
      return Err(ContextError::NotReadable);
    }
    if index < count {
      let entries = view.entries().ok_or(ContextError::NotReadable)? as u64;
      if entries == 0 {
        return Err(ContextError::NotReadable);
      }
      let entry = entries
        .checked_add(u64::from(index) * ConfigEntry::SOURCE_DECLARED_EXTENT as u64)
        .ok_or(ContextError::NotReadable)?;
      let bytes =
        field::<_, { ConfigEntry::SOURCE_DECLARED_EXTENT }>(context, entry, ConfigEntry::SOURCE_DECLARED_EXTENT, 0)?;
      let entry = ConfigEntryView::new(&bytes).ok_or(ContextError::NotReadable)?;
      selected = match entry.type_() {
        Some(0) => None,
        Some(2) => Some(entry.u_int_value().ok_or(ContextError::NotReadable)?),
        // A nonzero wrong union arm wins native precedence; never skip it.
        _ => return Err(ContextError::NotReadable)
      };
    }
  }
  if bytes !=
    field::<_, { ConfigBasePrefix::SOURCE_DECLARED_EXTENT }>(
      context,
      address,
      ConfigBasePrefix::SOURCE_DECLARED_EXTENT,
      0
    )?
  {
    return Err(ContextError::NotReadable);
  }
  path.pop();
  Ok(selected)
}

fn identity<P: NativeProvider>(context: &NativeExecutionContext<'_, P>, framework: u64) -> Option<(u64, u16)> {
  let root = framework.checked_add(Framework::SYSTEM_CONFIG_SOURCE_OFFSET as u64)?;
  let mut path = Vec::new();
  let mut budget = 96;
  let low = lookup(context, root, 9, &mut path, &mut budget).ok()??;
  let high = lookup(context, root, 10, &mut path, &mut budget).ok()??;
  let world = lookup(context, root, 11, &mut path, &mut budget).ok()??;
  let world = u16::try_from(world).ok().filter(|value| *value != 0)?;
  Some((u64::from(low) | (u64::from(high) << 32), world))
}

pub(super) fn world<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  framework: u64,
  received_content: u64
) -> Option<u16> {
  let before = identity(context, framework)?;
  if before.0 == 0 || before.0 != received_content || identity(context, framework)? != before {
    return None;
  }
  Some(before.1)
}
