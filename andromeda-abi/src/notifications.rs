//! Versioned, pull-based `game.notifications` declarations.
//!
//! Notifications deliberately carry only game-neutral numeric identifiers. A
//! producer may relate a notification to an immutable chat record by filling
//! the source-chat fields; absence is explicit and is never represented by a
//! sentinel sequence number.

use crate::{AnHeader, AnStatus};
use core::ffi::c_void;

pub const NOTIFICATIONS_NAMESPACE: &str = "game.notifications";
pub const NOTIFICATIONS_ABI_MAJOR: u32 = 1;
pub const NOTIFICATIONS_ABI_MINOR: u32 = 0;
pub const NOTIFICATIONS_TAG: u64 = 0x414e_4e4f_5449_4631;
pub const NOTIFICATIONS_MAX_RECORDS: usize = 128;
pub const NOTIFICATIONS_MAX_SESSIONS: usize = 128;

pub const AN_NOTIFICATION_KIND_NAMESPACE_RESERVED: u32 = 0;
pub const AN_NOTIFICATION_KIND_NAMESPACE_GENERIC: u32 = 1;
pub const AN_NOTIFICATION_KIND_PRESENCE_NONE: u32 = 0;
pub const AN_NOTIFICATION_KIND_PRESENCE_VALUE: u32 = 1;
pub const AN_NOTIFICATION_PRESENCE_SOURCE_CHAT: u32 = 1 << 0;

/// A numeric, namespaced notification kind.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnNotificationKindV1 {
  pub namespace: u32,
  pub value: u32,
  pub presence: u32,
  pub reserved: u32
}

/// One fixed-size notification record.
///
/// `service_generation`, `sequence`, and `skipped` describe this notification
/// stream. The source-chat pair is valid only when
/// `AN_NOTIFICATION_PRESENCE_SOURCE_CHAT` is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnNotificationV1 {
  pub header: AnHeader,
  pub kind: AnNotificationKindV1,
  pub subject_id: u32,
  pub presence: u32,
  pub source_chat_generation: u64,
  pub source_chat_sequence: u64,
  pub service_generation: u64,
  pub sequence: u64,
  pub skipped: u64
}

pub type AnNotificationPullFn =
  unsafe extern "C" fn(session: *mut c_void, out_record: *mut AnNotificationV1, out_capacity: u32) -> AnStatus;

/// Host-owned pull table for `game.notifications`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnNotificationsV1 {
  pub header: AnHeader,
  pub pull: Option<AnNotificationPullFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn notification_layout_is_fixed_windows_x64_c_layout() {
    assert_eq!(size_of::<AnNotificationKindV1>(), 16);
    assert_eq!(size_of::<AnNotificationV1>(), 80);
    assert_eq!(align_of::<AnNotificationV1>(), 8);
    assert_eq!(offset_of!(AnNotificationV1, kind), 12);
    assert_eq!(offset_of!(AnNotificationV1, source_chat_generation), 40);
    assert_eq!(offset_of!(AnNotificationV1, service_generation), 56);
    assert_eq!(offset_of!(AnNotificationV1, skipped), 72);
    assert_eq!(size_of::<AnNotificationsV1>(), 24);
    assert_eq!(offset_of!(AnNotificationsV1, pull), 16);
  }

  #[test]
  fn notification_namespace_and_versions_are_stable() {
    assert_eq!(NOTIFICATIONS_NAMESPACE, "game.notifications");
    assert_eq!(NOTIFICATIONS_ABI_MAJOR, 1);
    assert_eq!(NOTIFICATIONS_ABI_MINOR, 0);
    assert_ne!(NOTIFICATIONS_TAG, 0);
    assert_eq!(AN_NOTIFICATION_PRESENCE_SOURCE_CHAT, 1);
  }
}
