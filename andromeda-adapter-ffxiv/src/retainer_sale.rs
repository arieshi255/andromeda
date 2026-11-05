//! Render-thread derivation of retainer-sale notifications from enriched chat.
//!
//! The incoming hook only copies opaque chat bytes.  This module is deliberately
//! downstream of that hook: decoding happens from an owned snapshot on the
//! render thread, and a notification is emitted only for the first supported
//! item in a retainer-sale message.  No plugin call, sheet lookup, world lookup,
//! quantity, or HQ projection belongs here.

use std::sync::Arc;

use andromeda_abi::{
  chat::{AN_CHAT_ENCODING_OPAQUE_SESTRING, AN_CHAT_KIND_PRESENCE_VALUE, AN_ENRICHED_CHAT_PRESENCE_MESSAGE},
  notifications::{AN_NOTIFICATION_KIND_PRESENCE_VALUE, AnNotificationKindV1}
};
use andromeda_common::{
  chat::enriched::{EnrichedChatReader, EnrichedChatSnapshot},
  notifications::NotificationService
};

use crate::{incoming_chat::FFXIV_CHAT_KIND_NAMESPACE, structured_chat::decode_structured_chat};

/// Dalamud's retainer-sale `LogKind` value.
pub(crate) const RETAINER_SALE_CHAT_KIND: u32 = 71;

/// Stable FFXIV notification value for a retainer sale.
///
/// Integration owner: keep this value distinct from the duty-ready value
/// (currently coordinated as `2`) when the notification producers are wired.
pub(crate) const RETAINER_SALE_NOTIFICATION_KIND: u32 = 1;

/// A bounded render-thread pass over the independent enriched-chat reader.
///
/// `notification_busy` and `notification_failures` count records which were
/// consumed from the chat reader but not published.  They are observations,
/// not retry queues: retrying would risk duplicate sale notifications.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RetainerSalePass {
  pub(crate) drained: usize,
  pub(crate) published: usize,
  pub(crate) skipped: u64,
  pub(crate) notification_busy: u64,
  pub(crate) notification_failures: u64
}

/// Adapter-owned retainer-sale derivation state.
pub(crate) struct RetainerSale {
  reader: EnrichedChatReader,
  notifications: Arc<NotificationService>
}

impl RetainerSale {
  pub(crate) fn new(reader: EnrichedChatReader, notifications: Arc<NotificationService>) -> Self {
    Self { reader, notifications }
  }

  /// Starts the reader at the current tail on the render thread.
  pub(crate) fn activate_on_render(&self) -> andromeda_abi::AnStatus {
    self.reader.activate_on_render()
  }

  /// Deactivates the reader.  A later activation is permitted only by the
  /// reader's owner thread, as enforced by `EnrichedChatReader`.
  pub(crate) fn deactivate(&self) {
    self.reader.deactivate();
  }

  /// Moves the serialized reader to the replacement render owner without
  /// changing its cursor or active state.
  pub(crate) fn rebind_session(
    &self,
    previous: std::thread::ThreadId,
    replacement: std::thread::ThreadId
  ) -> andromeda_abi::AnStatus {
    self.reader.rebind_session(previous, replacement)
  }

  /// Drains at most four records and 64 KiB, decoding only on this caller
  /// thread.  The returned pass contains local observations only; it is not a
  /// fabricated plugin delivery result.
  pub(crate) fn process_on_render(&self) -> Result<RetainerSalePass, andromeda_abi::AnStatus> {
    let records = self.reader.drain(4, 64 * 1024)?;
    let mut pass = RetainerSalePass {
      drained: records.len(),
      ..RetainerSalePass::default()
    };
    for record in records {
      pass.skipped = pass.skipped.saturating_add(record.skipped);
      if record.skipped != 0 {
        log::warn!(
          "FFXIV enriched chat records were skipped before retainer-sale derivation: {}",
          record.skipped
        );
      }
      let Some(subject_id) = derive_subject_id(&record) else {
        continue;
      };
      let kind = AnNotificationKindV1 {
        namespace: FFXIV_CHAT_KIND_NAMESPACE,
        value: RETAINER_SALE_NOTIFICATION_KIND,
        presence: AN_NOTIFICATION_KIND_PRESENCE_VALUE,
        reserved: 0
      };
      match self
        .notifications
        .publish(kind, subject_id, Some((record.service_generation, record.sequence)))
      {
        Ok(_) => pass.published = pass.published.saturating_add(1),
        Err(status) if status == andromeda_abi::AN_STATUS_NOT_READY => {
          pass.notification_busy = pass.notification_busy.saturating_add(1);
          log::warn!("FFXIV retainer-sale notification service was busy; consumed sale was not retried");
        }
        Err(status) => {
          pass.notification_failures = pass.notification_failures.saturating_add(1);
          log::warn!("FFXIV retainer-sale notification publication failed after chat consumption: {status}");
        }
      }
    }
    Ok(pass)
  }
}

fn derive_subject_id(record: &EnrichedChatSnapshot) -> Option<u32> {
  if record.kind.namespace != FFXIV_CHAT_KIND_NAMESPACE ||
    record.kind.value != RETAINER_SALE_CHAT_KIND ||
    record.kind.presence != AN_CHAT_KIND_PRESENCE_VALUE ||
    record.presence & AN_ENRICHED_CHAT_PRESENCE_MESSAGE == 0 ||
    record.message_encoding != AN_CHAT_ENCODING_OPAQUE_SESTRING
  {
    return None;
  }
  let decoded = decode_structured_chat(&[], &record.message).ok()?;
  let base_id = decoded.message.first_item_base_id()?;
  (base_id != 0).then_some(base_id)
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::{
    chat::{AN_CHAT_KIND_PRESENCE_VALUE, AN_CHAT_KIND_PROVENANCE_ADAPTER, AnEnrichedChatKindV1},
    notifications::AnNotificationV1
  };
  use andromeda_common::{
    adapters::SessionAccess, chat::enriched::EnrichedChatService, notifications::NotificationService
  };
  use andromeda_native::support::Admission;
  use std::{
    collections::HashMap,
    ffi::c_void,
    sync::{
      Mutex,
      atomic::{AtomicUsize, Ordering}
    },
    thread
  };

  const NORMAL_ITEM_12537: &[u8] = &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
  const HQ_ITEM_12537: &[u8] = &[0x02, 0x27, 0x08, 0x03, 0xf6, 0x0f, 0x73, 0x39, 0x02, 0x01, 0x03];
  static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0x9000);

  struct Access(Mutex<HashMap<usize, u64>>);

  impl SessionAccess for Access {
    fn validate(&self, context: *mut c_void) -> Result<u64, andromeda_abi::AnStatus> {
      self
        .0
        .lock()
        .map_err(|_| andromeda_abi::AN_STATUS_FAULT)?
        .get(&(context as usize))
        .copied()
        .ok_or(andromeda_abi::AN_STATUS_REVOKED)
    }
  }

  struct Fixture {
    chat: Arc<EnrichedChatService>,
    notifications: Arc<NotificationService>,
    context: usize
  }

  fn fixture() -> Fixture {
    let access = Arc::new(Access(Mutex::new(HashMap::new())));
    let chat = EnrichedChatService::new(Admission::new(), access.clone()).unwrap();
    let notifications = NotificationService::new(Admission::new(), access.clone()).unwrap();
    let context = NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed);
    access.0.lock().unwrap().insert(context, 7);
    notifications.bind_session(7, context).unwrap();
    assert_eq!(notifications.activate_session(7), andromeda_abi::AN_OK);
    Fixture {
      chat,
      notifications,
      context
    }
  }

  fn kind(value: u32) -> AnEnrichedChatKindV1 {
    AnEnrichedChatKindV1 {
      namespace: FFXIV_CHAT_KIND_NAMESPACE,
      value,
      provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
      presence: AN_CHAT_KIND_PRESENCE_VALUE
    }
  }

  fn publish(fixture: &Fixture, message: &[u8]) {
    fixture
      .chat
      .publish(
        kind(RETAINER_SALE_CHAT_KIND),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        message
      )
      .unwrap();
  }

  fn sale(fixture: &Fixture) -> RetainerSale {
    RetainerSale::new(
      EnrichedChatReader::new(fixture.chat.clone()),
      fixture.notifications.clone()
    )
  }

  #[test]
  fn pass_before_activation_is_not_fabricated() {
    let fixture = fixture();
    let retainer_sale = sale(&fixture);
    assert_eq!(
      retainer_sale.process_on_render(),
      Err(andromeda_abi::AN_STATUS_NOT_READY)
    );
  }

  #[test]
  fn activation_and_repeated_pass_do_not_duplicate() {
    let fixture = fixture();
    let retainer_sale = sale(&fixture);
    assert_eq!(retainer_sale.activate_on_render(), andromeda_abi::AN_OK);
    publish(&fixture, NORMAL_ITEM_12537);
    assert_eq!(retainer_sale.process_on_render().unwrap().published, 1);
    assert_eq!(retainer_sale.process_on_render().unwrap().published, 0);
  }

  #[test]
  fn wrong_thread_is_rejected_after_render_activation() {
    let fixture = fixture();
    let retainer_sale = Arc::new(sale(&fixture));
    assert_eq!(retainer_sale.activate_on_render(), andromeda_abi::AN_OK);
    let other = Arc::clone(&retainer_sale);
    let status = thread::spawn(move || other.process_on_render()).join().unwrap();
    assert_eq!(status, Err(andromeda_abi::AN_STATUS_REVOKED));
  }

  #[test]
  fn first_unsupported_item_does_not_switch_to_later_valid_item() {
    let fixture = fixture();
    let unsupported = [0x02, 0x27, 0x08, 0x03, 0xf6, 0x07, 0xd2, 0x19, 0x02, 0x01, 0x03];
    let mut message = unsupported.to_vec();
    message.extend_from_slice(NORMAL_ITEM_12537);
    let retainer_sale = sale(&fixture);
    assert_eq!(retainer_sale.activate_on_render(), andromeda_abi::AN_OK);
    publish(&fixture, &message);
    assert_eq!(retainer_sale.process_on_render().unwrap().published, 0);
    let mut notification = AnNotificationV1::default();
    assert_eq!(
      retainer_sale
        .notifications
        .pull(fixture.context as *mut c_void, &mut notification),
      andromeda_abi::AN_STATUS_NOT_FOUND
    );
  }

  #[test]
  fn non_item_then_valid_item_selects_later_valid_item() {
    let fixture = fixture();
    let non_item = [0x02, 0x27, 0x03, 0x01, 0xaa, 0x03];
    let mut message = non_item.to_vec();
    message.extend_from_slice(NORMAL_ITEM_12537);
    let retainer_sale = sale(&fixture);
    assert_eq!(retainer_sale.activate_on_render(), andromeda_abi::AN_OK);
    publish(&fixture, &message);
    assert_eq!(retainer_sale.process_on_render().unwrap().published, 1);
    let mut notification = AnNotificationV1::default();
    assert_eq!(
      retainer_sale
        .notifications
        .pull(fixture.context as *mut c_void, &mut notification),
      andromeda_abi::AN_OK
    );
    assert_eq!(notification.subject_id, 12_537);
    assert_ne!(notification.source_chat_generation, 0);
    assert_eq!(notification.source_chat_sequence, 1);
  }

  #[test]
  fn hq_item_publishes_base_id_only_with_exact_source_pair() {
    let fixture = fixture();
    let retainer_sale = sale(&fixture);
    assert_eq!(retainer_sale.activate_on_render(), andromeda_abi::AN_OK);
    publish(&fixture, HQ_ITEM_12537);
    assert_eq!(retainer_sale.process_on_render().unwrap().published, 1);

    let mut notification = AnNotificationV1::default();
    let context = fixture.context as *mut c_void;
    assert_eq!(
      retainer_sale.notifications.pull(context, &mut notification),
      andromeda_abi::AN_OK
    );
    assert_eq!(notification.subject_id, 12_537);
    assert_ne!(notification.source_chat_generation, 0);
    assert_eq!(notification.source_chat_sequence, 1);
    assert_eq!(notification.kind.value, RETAINER_SALE_NOTIFICATION_KIND);
    assert_eq!(retainer_sale.process_on_render().unwrap().published, 0);
  }
}
