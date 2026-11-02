//! Versioned, pull-based `game.chat` declarations.
//!
//! Chat records are copied into caller-owned storage by the host.  Offsets in
//! [`AnChatEventV1`] refer to the byte buffer supplied to `pull`; they are not
//! pointers and the buffer is never retained by the host.

use crate::{AnHeader, AnStatus};
use core::ffi::c_void;

pub const CHAT_NAMESPACE: &str = "game.chat";
pub const CHAT_ABI_MAJOR: u32 = 1;
pub const CHAT_ABI_MINOR: u32 = 0;
pub const CHAT_TAG: u64 = 0x414e_4348_4154_3131;
pub const CHAT_MAX_RECORDS: usize = 128;
pub const CHAT_MAX_SESSIONS: usize = 128;
pub const CHAT_MAX_STRING_BYTES: usize = 16 * 1024;

/// The opt-in enriched chat namespace.  It is deliberately separate from
/// `game.chat`: consumers must request this interface explicitly and must not
/// reinterpret the v1 four-string record as an enriched record.
pub const ENRICHED_CHAT_NAMESPACE: &str = "game.chat.enriched";
pub const ENRICHED_CHAT_ABI_MAJOR: u32 = 1;
pub const ENRICHED_CHAT_ABI_MINOR: u32 = 0;
pub const ENRICHED_CHAT_TAG: u64 = 0x414e_4348_4154_4531;
pub const ENRICHED_CHAT_MAX_RECORDS: usize = 128;
pub const ENRICHED_CHAT_MAX_SESSIONS: usize = 128;
pub const ENRICHED_CHAT_MAX_BINARY_BYTES: usize = 16 * 1024;

/// Encoding tags are part of the record, rather than an implicit UTF-8
/// convention.  The opaque tag is intentionally allowed to contain invalid
/// UTF-8; consumers must treat those bytes as a bounded binary payload.
pub const AN_CHAT_ENCODING_OPAQUE_SESTRING: u32 = 1;
pub const AN_CHAT_ENCODING_UTF8: u32 = 2;

/// Namespace and provenance values are numeric so a game adapter can extend
/// the kind space without changing this ABI.  The common crate does not
/// assign game-specific values.
pub const AN_CHAT_KIND_NAMESPACE_RESERVED: u32 = 0;
pub const AN_CHAT_KIND_NAMESPACE_GENERIC: u32 = 1;
pub const AN_CHAT_KIND_PROVENANCE_UNKNOWN: u32 = 0;
pub const AN_CHAT_KIND_PROVENANCE_HOST: u32 = 1;
pub const AN_CHAT_KIND_PROVENANCE_ADAPTER: u32 = 2;
pub const AN_CHAT_KIND_PROVENANCE_MAX: u32 = AN_CHAT_KIND_PROVENANCE_ADAPTER;
pub const AN_CHAT_KIND_PRESENCE_NONE: u32 = 0;
pub const AN_CHAT_KIND_PRESENCE_VALUE: u32 = 1;

pub const AN_ENRICHED_CHAT_PRESENCE_SENDER: u32 = 1 << 0;
pub const AN_ENRICHED_CHAT_PRESENCE_MESSAGE: u32 = 1 << 1;

/// One host-owned chat event copied to plugin storage.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnChatEventV1 {
  pub header: AnHeader,
  pub reserved: u32,
  pub service_generation: u64,
  pub sequence: u64,
  pub skipped: u64,
  pub source_offset: u32,
  pub source_len: u32,
  pub channel_offset: u32,
  pub channel_len: u32,
  pub sender_offset: u32,
  pub sender_len: u32,
  pub text_offset: u32,
  pub text_len: u32,
  pub buffer_len: u32,
  pub reserved2: u32
}

pub type AnChatPullFn = unsafe extern "C" fn(
  session: *mut c_void,
  out_event: *mut AnChatEventV1,
  out_capacity: u32,
  buffer: *mut u8,
  buffer_capacity: u32
) -> AnStatus;

/// Host-owned pull table for the `game.chat` namespace.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnChatV1 {
  pub header: AnHeader,
  pub pull: Option<AnChatPullFn>
}

/// A namespaced numeric kind.  `presence` distinguishes an unavailable kind
/// from a present zero-valued kind; `provenance` identifies the layer which
/// supplied the kind without prescribing a game-specific meaning.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnEnrichedChatKindV1 {
  pub namespace: u32,
  pub value: u32,
  pub provenance: u32,
  pub presence: u32
}

/// One opt-in enriched event.  Offsets refer to the caller-provided pull
/// buffer.  The service owns copies of both spans until a session consumes the
/// record; neither span is a pointer and neither is projected to UTF-8.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnEnrichedChatEventV1 {
  pub header: AnHeader,
  pub kind: AnEnrichedChatKindV1,
  pub service_generation: u64,
  pub sequence: u64,
  pub skipped: u64,
  pub presence: u32,
  pub sender_encoding: u32,
  pub sender_offset: u32,
  pub sender_len: u32,
  pub message_encoding: u32,
  pub message_offset: u32,
  pub message_len: u32,
  pub buffer_len: u32,
  pub reserved: u32
}

pub type AnEnrichedChatPullFn = unsafe extern "C" fn(
  session: *mut c_void,
  out_event: *mut AnEnrichedChatEventV1,
  out_capacity: u32,
  buffer: *mut u8,
  buffer_capacity: u32
) -> AnStatus;

/// Host-owned pull table for the opt-in `game.chat.enriched` namespace.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnEnrichedChatV1 {
  pub header: AnHeader,
  pub pull: Option<AnEnrichedChatPullFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn chat_layout_is_windows_x64_c_layout() {
    assert_eq!(size_of::<AnChatEventV1>(), 80);
    assert_eq!(align_of::<AnChatEventV1>(), 8);
    assert_eq!(offset_of!(AnChatEventV1, service_generation), 16);
    assert_eq!(offset_of!(AnChatEventV1, skipped), 32);
    assert_eq!(offset_of!(AnChatEventV1, source_offset), 40);
    assert_eq!(offset_of!(AnChatEventV1, text_len), 68);
    assert_eq!(size_of::<AnChatV1>(), 24);
    assert_eq!(offset_of!(AnChatV1, pull), 16);
  }

  #[test]
  fn chat_version_is_independent_and_fixed_for_v1() {
    assert_eq!(CHAT_NAMESPACE, "game.chat");
    assert_eq!(CHAT_ABI_MAJOR, 1);
    assert_eq!(CHAT_ABI_MINOR, 0);
    assert_ne!(CHAT_TAG, 0);
  }

  #[test]
  fn enriched_chat_is_additive_and_has_binary_spans() {
    assert_eq!(ENRICHED_CHAT_NAMESPACE, "game.chat.enriched");
    assert_eq!(ENRICHED_CHAT_ABI_MAJOR, 1);
    assert_ne!(ENRICHED_CHAT_TAG, CHAT_TAG);
    assert_eq!(offset_of!(AnEnrichedChatEventV1, sender_encoding), 60);
    assert_eq!(offset_of!(AnEnrichedChatEventV1, message_encoding), 72);
    assert_eq!(size_of::<AnEnrichedChatV1>(), 24);
    assert_eq!(offset_of!(AnEnrichedChatV1, pull), 16);
    assert_eq!(AN_CHAT_ENCODING_OPAQUE_SESTRING, 1);
  }
}
