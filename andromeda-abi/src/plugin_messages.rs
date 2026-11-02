//! Versioned, host-owned `plugin.messages` declarations.

use crate::{AnHeader, AnStatus, AnStr};
use core::ffi::c_void;

pub const PLUGIN_MESSAGES_NAMESPACE: &str = "plugin.messages";
pub const PLUGIN_MESSAGES_ABI_MAJOR: u32 = 1;
pub const PLUGIN_MESSAGES_ABI_MINOR: u32 = 0;
pub const PLUGIN_MESSAGES_TAG: u64 = 0x414e_504d_5347_3131;
pub const PLUGIN_MESSAGES_MAX_SESSIONS: usize = 128;
pub const PLUGIN_MESSAGES_MAX_RECORDS: usize = 128;
pub const PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES: usize = 16 * 1024;
pub const PLUGIN_MESSAGES_MAX_QUEUED_BYTES: usize = 2 * 1024 * 1024;

/// One host-owned message copied into caller-provided storage.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnPluginMessageV1 {
  pub header: AnHeader,
  pub publisher_id: u64,
  pub publisher_generation: u64,
  pub mailbox_generation: u64,
  pub inbox_sequence: u64,
  pub skipped: u64,
  pub avatar_offset: u32,
  pub avatar_len: u32,
  pub message_offset: u32,
  pub message_len: u32,
  pub buffer_len: u32,
  pub reserved: u32
}

pub type AnPluginMessagesSendFn =
  unsafe extern "C" fn(session_context: *mut c_void, avatar_url: AnStr, message: AnStr) -> AnStatus;
pub type AnPluginMessagesPullFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  out_record: *mut AnPluginMessageV1,
  out_capacity: u32,
  buffer: *mut u8,
  buffer_capacity: u32
) -> AnStatus;

/// Immutable host-owned `plugin.messages` service table.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnPluginMessagesV1 {
  pub header: AnHeader,
  pub send: Option<AnPluginMessagesSendFn>,
  pub pull: Option<AnPluginMessagesPullFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn plugin_messages_layout_is_windows_x64_c_layout() {
    assert_eq!(size_of::<AnPluginMessageV1>(), 80);
    assert_eq!(align_of::<AnPluginMessageV1>(), 8);
    assert_eq!(offset_of!(AnPluginMessageV1, publisher_id), 16);
    assert_eq!(offset_of!(AnPluginMessageV1, mailbox_generation), 32);
    assert_eq!(offset_of!(AnPluginMessageV1, skipped), 48);
    assert_eq!(offset_of!(AnPluginMessageV1, avatar_offset), 56);
    assert_eq!(offset_of!(AnPluginMessageV1, message_len), 68);
    assert_eq!(offset_of!(AnPluginMessageV1, buffer_len), 72);
    assert_eq!(size_of::<AnPluginMessagesV1>(), 32);
    assert_eq!(offset_of!(AnPluginMessagesV1, send), 16);
    assert_eq!(offset_of!(AnPluginMessagesV1, pull), 24);
  }
}
