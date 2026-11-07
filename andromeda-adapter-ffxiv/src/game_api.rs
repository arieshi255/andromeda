//! FFXIV adapter composition.
//!
//! The adapter owns the exact-build native runtime. Generated FFXIV API types
//! remain the native surface; this module only composes identity and the
//! selective chat hook.

use andromeda_abi::AN_STATUS_NOT_READY;
use andromeda_abi::chat::{ENRICHED_CHAT_ABI_MAJOR, ENRICHED_CHAT_NAMESPACE};
use andromeda_common::adapters::{
  ActiveAdapter, AdapterEventDrain, AdapterEventOutcome, AdapterEventPass, AdapterFactory, AdapterServices,
  BuildIdentity, GameId, GameRequirement, InterfacePublication, ProbeResult, ProcessObservation,
  SharedOptionalSessionAttachment, UiRequestSink
};
use andromeda_common::chat::{EnrichedChatService, enriched::EnrichedChatReader};
use andromeda_common::commands::CommandService;
use andromeda_common::notifications::NotificationService;
use andromeda_common::services::HookGroup;
#[cfg(test)]
use andromeda_common::services::{CommonServices, RetainedModuleHandle};
use andromeda_native::support::Admission;
use std::collections::HashSet;
use std::sync::{
  Arc, Mutex,
  atomic::{AtomicBool, Ordering}
};
#[cfg(test)]
use std::sync::{OnceLock, Weak};

#[cfg(windows)]
use crate::sheet_data_provider::SheetDataProvider;
use crate::{
  chat, native_interface_owner,
  native_runtime::FfxivNativeRuntime,
  registry::{
    FFXIV_EXE, GameRegistry, HookDiagnosticReason, hook_diagnostic_context, read_game_version, report_hook_failure
  }
};
use andromeda_common::native_api::NativeInterfaceOwner;

pub(crate) const GAME_API_SESSION_ID: u64 = u64::MAX;

struct FfxivAdapter {
  identity: BuildIdentity,
  registry: Mutex<GameRegistry>,
  runtime: Arc<FfxivNativeRuntime<'static>>,
  native_owner: Option<Arc<NativeInterfaceOwner>>,
  events: Arc<crate::events::Producer>,
  client_state: Arc<crate::events::delivery::Service>,
  condition: Arc<crate::events::condition_delivery::Service>,
  presence_state: Arc<crate::presence_state::Service>,
  framework: Arc<andromeda_common::framework::FrameworkService>,
  interception: Arc<andromeda_common::interception::InterceptionService>,
  lifecycle: Arc<andromeda_common::object_lifecycle::ObjectLifecycleService>,
  commands: Arc<CommandService>,
  event_services: Arc<andromeda_common::adapters::EventDrainGroup>,
  chat_group: HookGroup,
  incoming_chat_group: HookGroup,
  notification_group: HookGroup,
  enriched_chat: Arc<EnrichedChatService>,
  enriched_gate: Admission,
  enriched_interface: Arc<crate::incoming_chat::EnrichedChatInterface>,
  notifications: Arc<NotificationService>,
  retainer_sale: Arc<crate::retainer_sale::RetainerSale>,
  #[cfg(windows)]
  data_provider: Option<Arc<SheetDataProvider>>,
  active: Arc<AtomicBool>,
  ui: Arc<dyn UiRequestSink>
}

/// Adapter glue for the render-owned retainer-sale reader.  The producer
/// remains independent of host session cursors; this wrapper only schedules
/// its bounded derivation in the real event pass.
struct RetainerSaleDrain {
  sale: Arc<crate::retainer_sale::RetainerSale>,
  lifecycle: Mutex<RetainerSaleLifecycle>,
  failed: AtomicBool
}

#[derive(Default)]
struct RetainerSaleLifecycle {
  active_sessions: HashSet<u64>
}

impl RetainerSaleLifecycle {
  fn activate(&mut self, id: u64) {
    self.active_sessions.insert(id);
  }

  fn close(&mut self, id: u64) -> bool {
    self.active_sessions.remove(&id) && self.active_sessions.is_empty()
  }

  fn has_active(&self) -> bool {
    !self.active_sessions.is_empty()
  }
}

impl AdapterEventDrain for RetainerSaleDrain {
  fn bind_session(&self, _id: u64, _context: usize) -> Result<(), andromeda_abi::AnStatus> {
    Ok(())
  }

  fn activate_session(&self, id: u64) -> andromeda_abi::AnStatus {
    let Ok(mut lifecycle) = self.lifecycle.lock() else {
      self.failed.store(true, Ordering::Release);
      return andromeda_abi::AN_STATUS_FAULT;
    };
    if self.failed.load(Ordering::Acquire) {
      return andromeda_abi::AN_STATUS_FAULT;
    }
    let status = self.sale.activate_on_render();
    if status == andromeda_abi::AN_OK {
      lifecycle.activate(id);
    }
    status
  }

  fn close_session(&self, id: u64) {
    let Ok(mut lifecycle) = self.lifecycle.lock() else {
      self.failed.store(true, Ordering::Release);
      return;
    };
    if self.failed.load(Ordering::Acquire) {
      return;
    }
    if lifecycle.close(id) {
      self.sale.deactivate();
    }
  }

  fn rebind_session(
    &self,
    id: u64,
    previous: std::thread::ThreadId,
    replacement: std::thread::ThreadId
  ) -> andromeda_abi::AnStatus {
    let Ok(lifecycle) = self.lifecycle.lock() else {
      self.failed.store(true, Ordering::Release);
      return andromeda_abi::AN_STATUS_FAULT;
    };
    if self.failed.load(Ordering::Acquire) {
      return andromeda_abi::AN_STATUS_FAULT;
    }
    // Pending sessions do not own the shared reader. Leaving it untouched
    // avoids changing the active route before an actual session handoff.
    if !lifecycle.active_sessions.contains(&id) {
      return andromeda_abi::AN_OK;
    }
    self.sale.rebind_session(previous, replacement)
  }

  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, andromeda_abi::AnStatus> {
    let lifecycle = self.lifecycle.lock().map_err(|_| {
      self.failed.store(true, Ordering::Release);
      andromeda_abi::AN_STATUS_FAULT
    })?;
    if self.failed.load(Ordering::Acquire) {
      return Err(andromeda_abi::AN_STATUS_FAULT);
    }
    if !lifecycle.has_active() {
      return Err(andromeda_abi::AN_STATUS_NOT_READY);
    }
    let _ = self.sale.process_on_render()?;
    Ok(Box::new(RetainerSaleEventPass))
  }
}

struct RetainerSaleEventPass;

impl AdapterEventPass for RetainerSaleEventPass {
  fn step(&mut self) -> Result<Option<AdapterEventOutcome>, andromeda_abi::AnStatus> {
    Ok(None)
  }
}

#[cfg(test)]
mod retainer_sale_lifecycle_tests {
  use super::*;
  use andromeda_abi::{
    AN_OK,
    chat::{
      AN_CHAT_ENCODING_OPAQUE_SESTRING, AN_CHAT_KIND_PRESENCE_VALUE, AN_CHAT_KIND_PROVENANCE_ADAPTER,
      AN_ENRICHED_CHAT_PRESENCE_MESSAGE, AnEnrichedChatKindV1
    },
    notifications::AnNotificationV1
  };
  use andromeda_common::{
    adapters::SessionAccess, chat::enriched::EnrichedChatService, notifications::NotificationService
  };
  use std::{
    collections::HashMap,
    ffi::c_void,
    sync::{
      Arc, Barrier,
      atomic::{AtomicUsize, Ordering}
    }
  };

  const SALE_MESSAGE: &[u8] = &[0x02, 0x27, 0x07, 0x03, 0xf2, 0x30, 0xf9, 0x02, 0x01, 0x03];
  static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0xB000);

  struct DrainSessions(Mutex<HashMap<usize, u64>>);

  impl DrainSessions {
    fn register(&self, context: usize, id: u64) {
      self.0.lock().unwrap().insert(context, id);
    }
  }

  impl SessionAccess for DrainSessions {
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

  struct ActualDrainFixture {
    drain: Arc<RetainerSaleDrain>,
    chat: Arc<EnrichedChatService>,
    notifications: Arc<NotificationService>,
    context_one: usize,
    context_two: usize
  }

  fn actual_fixture() -> ActualDrainFixture {
    let sessions = Arc::new(DrainSessions(Mutex::new(HashMap::new())));
    let chat = EnrichedChatService::new(Admission::new(), sessions.clone()).unwrap();
    let notifications = NotificationService::new(Admission::new(), sessions.clone()).unwrap();
    let context_one = NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed);
    let context_two = NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed);
    sessions.register(context_one, 1);
    sessions.register(context_two, 2);
    notifications.bind_session(1, context_one).unwrap();
    notifications.bind_session(2, context_two).unwrap();
    assert_eq!(notifications.activate_session(1), AN_OK);
    assert_eq!(notifications.activate_session(2), AN_OK);
    let sale = Arc::new(crate::retainer_sale::RetainerSale::new(
      EnrichedChatReader::new(chat.clone()),
      notifications.clone()
    ));
    ActualDrainFixture {
      drain: Arc::new(RetainerSaleDrain {
        sale,
        lifecycle: Mutex::new(RetainerSaleLifecycle::default()),
        failed: AtomicBool::new(false)
      }),
      chat,
      notifications,
      context_one,
      context_two
    }
  }

  fn bind_and_activate_first(fixture: &ActualDrainFixture) {
    fixture.drain.bind_session(1, fixture.context_one).unwrap();
    fixture.drain.bind_session(2, fixture.context_two).unwrap();
    assert_eq!(fixture.drain.activate_session(1), AN_OK);
  }

  fn publish_sale(fixture: &ActualDrainFixture) {
    fixture
      .chat
      .publish(
        AnEnrichedChatKindV1 {
          namespace: crate::incoming_chat::FFXIV_CHAT_KIND_NAMESPACE,
          value: crate::retainer_sale::RETAINER_SALE_CHAT_KIND,
          provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
          presence: AN_CHAT_KIND_PRESENCE_VALUE
        },
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        SALE_MESSAGE
      )
      .unwrap();
  }

  fn process_sale(fixture: &ActualDrainFixture) {
    let mut pass = fixture.drain.begin_pass().unwrap();
    assert!(pass.step().unwrap().is_none());
  }

  fn pull_sale_notification(fixture: &ActualDrainFixture) -> AnNotificationV1 {
    let mut notification = AnNotificationV1::default();
    assert_eq!(
      fixture
        .notifications
        .pull(fixture.context_two as *mut c_void, &mut notification),
      AN_OK
    );
    assert_eq!(
      notification.kind.value,
      crate::retainer_sale::RETAINER_SALE_NOTIFICATION_KIND
    );
    assert_eq!(notification.subject_id, 12_537);
    notification
  }

  fn publish_sale_and_pull(fixture: &ActualDrainFixture) {
    publish_sale(fixture);
    process_sale(fixture);
    let _ = pull_sale_notification(fixture);
  }

  #[test]
  fn actual_drain_overlapping_last_close_and_new_activation_delivers_sale() {
    let fixture = actual_fixture();
    bind_and_activate_first(&fixture);
    let barrier = Arc::new(Barrier::new(2));
    let close_drain = Arc::clone(&fixture.drain);
    let close_barrier = Arc::clone(&barrier);
    let close = std::thread::spawn(move || {
      close_barrier.wait();
      close_drain.close_session(1);
    });
    barrier.wait();
    assert_eq!(fixture.drain.activate_session(2), AN_OK);
    close.join().unwrap();
    publish_sale_and_pull(&fixture);
  }

  #[test]
  fn actual_drain_close_first_then_owner_activation_delivers_sale() {
    let fixture = actual_fixture();
    bind_and_activate_first(&fixture);
    let start = Arc::new(Barrier::new(2));
    let finished = Arc::new(Barrier::new(2));
    let close_drain = Arc::clone(&fixture.drain);
    let close_start = Arc::clone(&start);
    let close_finished = Arc::clone(&finished);
    let close = std::thread::spawn(move || {
      close_start.wait();
      close_drain.close_session(1);
      close_finished.wait();
    });
    start.wait();
    finished.wait();
    assert_eq!(fixture.drain.activate_session(2), AN_OK);
    close.join().unwrap();
    publish_sale_and_pull(&fixture);
  }

  #[test]
  fn actual_drain_owner_activation_first_then_close_delivers_sale() {
    let fixture = actual_fixture();
    bind_and_activate_first(&fixture);
    let start = Arc::new(Barrier::new(2));
    let close_drain = Arc::clone(&fixture.drain);
    let close_start = Arc::clone(&start);
    let close = std::thread::spawn(move || {
      close_start.wait();
      close_drain.close_session(1);
    });
    assert_eq!(fixture.drain.activate_session(2), AN_OK);
    start.wait();
    close.join().unwrap();
    publish_sale_and_pull(&fixture);
  }

  #[test]
  fn actual_drain_closing_unbound_session_preserves_active_reader() {
    let fixture = actual_fixture();
    bind_and_activate_first(&fixture);
    assert_eq!(fixture.drain.activate_session(2), AN_OK);
    fixture.drain.close_session(3);
    publish_sale_and_pull(&fixture);
  }

  #[test]
  fn actual_drain_rebinds_notification_and_reader_across_b_and_c_with_cursor_continuity() {
    let fixture = actual_fixture();
    bind_and_activate_first(&fixture);
    let owner_a = std::thread::current().id();
    publish_sale_and_pull(&fixture);

    let drain_b = fixture.drain.clone();
    let chat_b = fixture.chat.clone();
    let notifications_b = fixture.notifications.clone();
    let context_two = fixture.context_two;
    let b = std::thread::spawn(move || {
      let owner_b = std::thread::current().id();
      assert_eq!(drain_b.rebind_session(1, owner_a, owner_b), AN_OK);
      assert_eq!(notifications_b.rebind_session(2, owner_a, owner_b), AN_OK);
      chat_b
        .publish(
          AnEnrichedChatKindV1 {
            namespace: crate::incoming_chat::FFXIV_CHAT_KIND_NAMESPACE,
            value: crate::retainer_sale::RETAINER_SALE_CHAT_KIND,
            provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
            presence: AN_CHAT_KIND_PRESENCE_VALUE
          },
          AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
          0,
          &[],
          AN_CHAT_ENCODING_OPAQUE_SESTRING,
          SALE_MESSAGE
        )
        .unwrap();
      let mut pass = drain_b.begin_pass().unwrap();
      assert!(pass.step().unwrap().is_none());
      let mut notification = AnNotificationV1::default();
      assert_eq!(
        notifications_b.pull(context_two as *mut c_void, &mut notification),
        AN_OK
      );
      assert_eq!(notification.sequence, 2);

      let drain_c = drain_b.clone();
      let chat_c = chat_b.clone();
      let notifications_c = notifications_b.clone();
      let c = std::thread::spawn(move || {
        let owner_c = std::thread::current().id();
        assert_eq!(drain_c.rebind_session(1, owner_b, owner_c), AN_OK);
        assert_eq!(notifications_c.rebind_session(2, owner_b, owner_c), AN_OK);
        chat_c
          .publish(
            AnEnrichedChatKindV1 {
              namespace: crate::incoming_chat::FFXIV_CHAT_KIND_NAMESPACE,
              value: crate::retainer_sale::RETAINER_SALE_CHAT_KIND,
              provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
              presence: AN_CHAT_KIND_PRESENCE_VALUE
            },
            AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
            0,
            &[],
            AN_CHAT_ENCODING_OPAQUE_SESTRING,
            SALE_MESSAGE
          )
          .unwrap();
        let mut pass = drain_c.begin_pass().unwrap();
        assert!(pass.step().unwrap().is_none());
        let mut notification = AnNotificationV1::default();
        assert_eq!(
          notifications_c.pull(context_two as *mut c_void, &mut notification),
          AN_OK
        );
        assert_eq!(notification.sequence, 3);
        assert_eq!(drain_c.rebind_session(1, owner_c, owner_a), AN_OK);
        assert_eq!(notifications_c.rebind_session(2, owner_c, owner_a), AN_OK);
      });
      c.join().unwrap();
    });
    b.join().unwrap();

    publish_sale(&fixture);
    process_sale(&fixture);
    assert_eq!(pull_sale_notification(&fixture).sequence, 4);

    fixture.drain.close_session(1);
    fixture.drain.close_session(2);
    assert_eq!(fixture.drain.rebind_session(1, owner_a, owner_a), AN_OK);
    assert!(matches!(fixture.drain.begin_pass(), Err(AN_STATUS_NOT_READY)));
  }

  #[test]
  fn actual_drain_rebind_does_not_resurrect_unactivated_reader() {
    let fixture = actual_fixture();
    let owner_a = std::thread::current().id();
    let owner_b = std::thread::spawn(|| std::thread::current().id()).join().unwrap();
    assert_eq!(fixture.drain.rebind_session(1, owner_a, owner_b), AN_OK);
    assert!(matches!(fixture.drain.begin_pass(), Err(AN_STATUS_NOT_READY)));
  }
}

impl FfxivAdapter {
  fn new(
    registry: GameRegistry,
    runtime: Arc<FfxivNativeRuntime<'static>>,
    services: &AdapterServices
  ) -> Result<Arc<Self>, andromeda_abi::AnStatus> {
    let observed = registry.observed_identity().cloned().ok_or(AN_STATUS_NOT_READY)?;
    #[cfg(windows)]
    let data_local = crate::sheet_admission::admit(&registry, &runtime).map(Arc::new);
    #[cfg(windows)]
    let data_provider = data_local
      .as_ref()
      .map(|data| SheetDataProvider::new(data.clone(), services.sessions.clone()));
    let identity = BuildIdentity {
      game_id: GameId::new("game.ffxiv").map_err(|_| andromeda_abi::AN_STATUS_FAULT)?,
      version: observed.version,
      fingerprint: observed.sha256.iter().map(|byte| format!("{byte:02x}")).collect()
    };
    let chat_group = HookGroup::new().map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    let incoming_chat_group = HookGroup::new().map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    let notification_group = HookGroup::new().map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    let enriched_gate = Admission::new();
    let enriched_chat = EnrichedChatService::new(enriched_gate.clone(), services.sessions.clone())?;
    let enriched_interface = crate::incoming_chat::EnrichedChatInterface::new(enriched_chat.clone());
    let notifications = NotificationService::new(Admission::new(), services.sessions.clone())?;
    let retainer_sale = Arc::new(crate::retainer_sale::RetainerSale::new(
      EnrichedChatReader::new(enriched_chat.clone()),
      notifications.clone()
    ));
    let native_owner = native_interface_owner(Arc::clone(&runtime), services.memory.clone(), services.sessions.clone())
      .map_err(|_| andromeda_abi::AN_STATUS_FAULT)?;
    let events = crate::events::Producer::new(Arc::clone(&runtime))?;
    let client_state = crate::events::delivery::Service::new(
      Arc::clone(&events.stream),
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    let condition = crate::events::condition_delivery::Service::new(
      Arc::clone(&events.condition_stream),
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    let presence_state = crate::presence_state::Service::new(services.sessions.clone())?;
    let framework =
      andromeda_common::framework::FrameworkService::new(events.callbacks.clone(), services.sessions.clone())?;
    events.attach_framework(framework.clone())?;
    events.attach_presence_state(presence_state.clone())?;
    let interception = andromeda_common::interception::InterceptionService::new(
      &[andromeda_common::interception::InterceptionOperation {
        id: andromeda_ffxiv_api::interception::CLASS_CHANGE_PRESENTATION,
        payload_size: 4,
        capabilities: andromeda_abi::interception::MUTATE_PRE | andromeda_abi::interception::CAN_SUPPRESS
      }],
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    events.attach_interception(interception.clone())?;
    let lifecycle = andromeda_common::object_lifecycle::ObjectLifecycleService::new(
      &crate::events::lifecycle::OPERATIONS,
      events.callbacks.clone(),
      services.sessions.clone()
    )?;
    events.attach_lifecycle(lifecycle.clone())?;
    let commands = CommandService::new(Admission::new(), services.sessions.clone())?;
    let drains: Vec<andromeda_common::adapters::SharedEventDrain> = vec![
      commands.clone(),
      client_state.clone(),
      condition.clone(),
      presence_state.clone(),
      framework.clone(),
      interception.clone(),
      lifecycle.clone(),
      enriched_chat.clone(),
      Arc::new(RetainerSaleDrain {
        sale: retainer_sale.clone(),
        lifecycle: Mutex::new(RetainerSaleLifecycle::default()),
        failed: AtomicBool::new(false)
      }),
      notifications.clone(),
    ];
    let event_services = Arc::new(andromeda_common::adapters::EventDrainGroup::new(drains));
    let adapter = Arc::new(Self {
      identity,
      registry: Mutex::new(registry),
      runtime,
      native_owner,
      events,
      client_state,
      condition,
      presence_state,
      framework,
      interception,
      lifecycle,
      commands: commands.clone(),
      event_services,
      chat_group,
      incoming_chat_group,
      notification_group,
      enriched_chat,
      enriched_gate,
      enriched_interface,
      notifications,
      retainer_sale,
      #[cfg(windows)]
      data_provider,
      active: Arc::new(AtomicBool::new(true)),
      ui: services.ui.clone()
    });
    #[cfg(test)]
    record_test_runtime(&adapter.runtime);
    #[cfg(test)]
    record_test_chat_group(&adapter.chat_group);
    Ok(adapter)
  }
}

impl ActiveAdapter for FfxivAdapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, requirement: &GameRequirement) -> bool {
    requirement
      .game_id
      .as_ref()
      .is_none_or(|id| id == &self.identity.game_id) &&
      requirement
        .version
        .as_ref()
        .is_none_or(|version| version == &self.identity.version) &&
      requirement
        .fingerprint
        .as_ref()
        .is_none_or(|fingerprint| fingerprint == &self.identity.fingerprint)
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    // The host snapshots providers before install_hooks().  The stable gate
    // is published now, but resolve returns NOT_READY until the candidate
    // hook has completed installation; no table is exposed before then.
    let mut interfaces = vec![
      InterfacePublication {
        namespace: andromeda_ffxiv_api::client_state::CLIENT_STATE_NAMESPACE.to_owned(),
        major: 1,
        provider: self.client_state.clone()
      },
      InterfacePublication {
        namespace: andromeda_abi::framework::FRAMEWORK_NAMESPACE.to_owned(),
        major: 1,
        provider: self.framework.clone()
      },
      InterfacePublication {
        namespace: andromeda_abi::interception::INTERCEPTION_NAMESPACE.to_owned(),
        major: 1,
        provider: self.interception.clone()
      },
      InterfacePublication {
        namespace: andromeda_abi::object_lifecycle::OBJECT_LIFECYCLE_NAMESPACE.into(),
        major: 1,
        provider: self.lifecycle.clone()
      },
      self.commands.interface_publication(),
      InterfacePublication {
        namespace: andromeda_ffxiv_api::condition::CONDITION_NAMESPACE.to_owned(),
        major: 1,
        provider: self.condition.clone()
      },
      InterfacePublication {
        namespace: andromeda_ffxiv_api::presence_state::PRESENCE_STATE_NAMESPACE.to_owned(),
        major: andromeda_ffxiv_api::presence_state::PRESENCE_STATE_ABI_MAJOR,
        provider: self.presence_state.clone()
      },
      InterfacePublication {
        namespace: ENRICHED_CHAT_NAMESPACE.to_owned(),
        major: ENRICHED_CHAT_ABI_MAJOR,
        provider: self.enriched_interface.clone()
      },
      self.notifications.interface_publication(),
    ];
    if let Some(owner) = &self.native_owner {
      interfaces.insert(0, owner.publication("game.ffxiv.native", 1));
    }
    if matches!(
      self.runtime.selected_families().implementation(),
      crate::profiles::NativeImplementation::Recovered33 { .. }
    ) {
      // These independent producers have no recovered 3.3 implementation yet.
      interfaces.retain(|interface| {
        ![
          andromeda_abi::interception::INTERCEPTION_NAMESPACE,
          andromeda_abi::object_lifecycle::OBJECT_LIFECYCLE_NAMESPACE,
          andromeda_ffxiv_api::condition::CONDITION_NAMESPACE,
          ENRICHED_CHAT_NAMESPACE,
          andromeda_abi::notifications::NOTIFICATIONS_NAMESPACE
        ]
        .contains(&interface.namespace.as_str())
      });
    }
    #[cfg(windows)]
    if let Some(provider) = &self.data_provider {
      interfaces.push(provider.interface_publication());
    }
    interfaces
  }

  fn optional_attachment(&self) -> Option<SharedOptionalSessionAttachment> {
    #[cfg(windows)]
    {
      self
        .data_provider
        .as_ref()
        .map(|provider| provider.clone() as SharedOptionalSessionAttachment)
    }
    #[cfg(not(windows))]
    {
      None
    }
  }

  fn event_drain(&self) -> Option<andromeda_common::adapters::SharedEventDrain> {
    Some(self.event_services.clone())
  }

  fn deactivate(&self) {
    self.events.deactivate();
    self.chat_group.cancel();
    self.incoming_chat_group.cancel();
    self.notification_group.cancel();
    self.active.store(false, Ordering::Release);
    self.retainer_sale.deactivate();
    self.notifications.close();
    self.presence_state.deactivate();
    self.enriched_interface.deactivate();
    self.enriched_gate.close();
    self.commands.close_owner();
    #[cfg(windows)]
    if let Some(data_provider) = &self.data_provider {
      data_provider.deactivate();
    }
    // Retire the published C owner before closing the factory runtime. Both
    // gates are non-blocking; admitted calls retain their endpoint/runtime
    // arcs until they return.
    if let Some(owner) = &self.native_owner {
      owner.deactivate();
    }
    let _ = self.runtime.deactivate();
    chat::deactivate_chat_hooks();
    crate::incoming_chat::deactivate();
    crate::duty_ready::deactivate();
  }

  fn install_hooks(&self) -> Result<(), andromeda_abi::AnStatus> {
    if !self.active.load(Ordering::Acquire) || !self.runtime.is_active() {
      return Err(AN_STATUS_NOT_READY);
    }
    // Snapshot the target while holding the registry mutex, then perform all
    // native work after the guard is dropped. The runtime owns the same
    // retained generation and is checked again at this hook boundary.
    let target = self
      .registry
      .lock()
      .map_err(|_| {
        report_hook_failure(
          "registry_lock_or_target",
          hook_diagnostic_context(&self.runtime, None),
          HookDiagnosticReason::Status(andromeda_abi::AN_STATUS_FAULT)
        );
        andromeda_abi::AN_STATUS_FAULT
      })?
      .verified_chat_target(Arc::clone(&self.runtime))
      .map_err(|status| {
        report_hook_failure(
          "registry_verified_target",
          hook_diagnostic_context(&self.runtime, None),
          HookDiagnosticReason::Status(status)
        )
      })?;
    if target.generation() != self.runtime.module().generation() ||
      target.base() != self.runtime.module().metadata().base
    {
      report_hook_failure(
        "target_generation_or_base",
        hook_diagnostic_context(&self.runtime, Some(target.address())),
        HookDiagnosticReason::TargetMetadataMismatch
      );
      return Err(AN_STATUS_NOT_READY);
    }
    target.revalidate()?;
    match chat::try_install_verified_chat_hook(
      Ok(target),
      self.ui.clone(),
      self.commands.clone(),
      self.chat_group.clone()
    ) {
      Ok(_) => {}
      Err(error) if error.is_local() => {
        self.chat_group.cancel();
        self.commands.close_owner();
        log::error!("FFXIV chat hook route unavailable; selected adapter remains active: {error:?}");
      }
      Err(error) => {
        log::error!("FFXIV chat hook installation invalidated shared native authority: {error:?}");
        return Err(andromeda_abi::AN_STATUS_FAULT);
      }
    }
    if matches!(
      self.runtime.selected_families().implementation(),
      crate::profiles::NativeImplementation::Recovered33 { .. }
    ) {
      return self.events.start();
    }
    let incoming_target = self
      .registry
      .lock()
      .map_err(|_| andromeda_abi::AN_STATUS_FAULT)
      .map(|registry| registry.incoming_chat_target(Arc::clone(&self.runtime)))?;
    finish_optional_incoming_hook(
      crate::incoming_chat::try_install(
        incoming_target,
        self.enriched_chat.clone(),
        self.incoming_chat_group.clone()
      ),
      &self.incoming_chat_group,
      &self.enriched_interface
    )?;
    match crate::duty_ready::try_install(
      Arc::clone(&self.runtime),
      Arc::clone(&self.notifications),
      self.notification_group.clone()
    ) {
      crate::duty_ready::InstallOutcome::Installed => log::debug!("FFXIV duty-ready hook installed"),
      crate::duty_ready::InstallOutcome::Absent => {
        log::debug!("FFXIV duty-ready binding is absent; optional route unavailable")
      }
      crate::duty_ready::InstallOutcome::Local(error) => {
        // A reviewed duty binding was present but could not be installed.
        // Close only that optional route and leave the independent chat route
        // resident; the explicit error is the observable failed-duty gate.
        self.notification_group.cancel();
        log::error!("FFXIV duty-ready binding was present but installation failed; duty route disabled: {error}");
      }
      crate::duty_ready::InstallOutcome::Global(error) => {
        log::error!("FFXIV duty-ready installation invalidated shared native authority: {error}");
        return Err(andromeda_abi::AN_STATUS_FAULT);
      }
    }
    self.events.start()
  }
}

fn finish_optional_incoming_hook(
  result: crate::incoming_chat::InstallOutcome,
  group: &HookGroup,
  interface: &crate::incoming_chat::EnrichedChatInterface
) -> Result<(), andromeda_abi::AnStatus> {
  match result {
    crate::incoming_chat::InstallOutcome::Installed => interface.mark_installed(),
    crate::incoming_chat::InstallOutcome::Absent => {}
    crate::incoming_chat::InstallOutcome::Local(error) => {
      // A partial native install may have retained a trampoline. Cancel only
      // this producer's admission; its hook group retains any installed owner.
      group.cancel();
      interface.deactivate();
      log::error!("FFXIV incoming chat hook installation failed; enriched chat unavailable: {error}");
    }
    crate::incoming_chat::InstallOutcome::Global(error) => {
      group.cancel();
      interface.deactivate();
      log::error!("FFXIV incoming chat installation invalidated shared native authority: {error}");
      return Err(andromeda_abi::AN_STATUS_FAULT);
    }
  }
  Ok(())
}

pub(crate) struct FfxivFactory {
  id: GameId,
  catalog: &'static [crate::profiles::BuildProfile],
  #[cfg(test)]
  module_locator: Option<
    Arc<
      dyn Fn(&CommonServices, u64) -> Result<(andromeda_abi::AnModuleV1, RetainedModuleHandle), andromeda_abi::AnStatus>
        + Send
        + Sync
    >
  >
}

impl AdapterFactory for FfxivFactory {
  fn id(&self) -> &GameId {
    &self.id
  }

  fn prepare(&self, observation: &ProcessObservation, services: &AdapterServices) -> ProbeResult {
    self.prepare_with_version_reader(observation, services, read_game_version)
  }
}

impl FfxivFactory {
  pub(crate) fn prepare_with_version_reader<F>(
    &self,
    observation: &ProcessObservation,
    services: &AdapterServices,
    version_reader: F
  ) -> ProbeResult
  where
    F: FnOnce() -> Option<String>
  {
    if !observation.executable_name.eq_ignore_ascii_case(FFXIV_EXE) {
      return ProbeResult::Unsupported;
    }
    if observation.architecture != "amd64" {
      return ProbeResult::Failed {
        diagnostic: format!("FFXIV adapter rejected architecture {}", observation.architecture)
      };
    }
    let Some(version) = version_reader() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter version file was unavailable")
      };
    };
    let registry = match self.prepare_registry(services, &version) {
      Ok(registry) => registry,
      Err(status) => {
        return ProbeResult::Candidate {
          diagnostic: format!("FFXIV adapter unavailable during reviewed catalog selection: status {status}")
        };
      }
    };
    let Some(families) = registry.selected_families() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter selected no reviewed profile")
      };
    };
    let profile = families.profile();
    let Some(module) = registry.module().cloned() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter selected no retained module lease")
      };
    };
    let Some(fingerprint) = registry.fingerprint() else {
      return ProbeResult::Candidate {
        diagnostic: String::from("FFXIV adapter selected no module fingerprint")
      };
    };
    let authorization = match FfxivNativeRuntime::authorize_selected(families) {
      Ok(capability) => capability,
      Err(error) => {
        return ProbeResult::Candidate {
          diagnostic: format!("FFXIV adapter rejected reviewed profile: {error:?}")
        };
      }
    };
    let runtime = match FfxivNativeRuntime::new(
      services.memory.clone(),
      GAME_API_SESSION_ID,
      module,
      &fingerprint,
      authorization
    ) {
      Ok(runtime) => Arc::new(runtime),
      Err(error) => {
        return ProbeResult::Candidate {
          diagnostic: format!(
            "FFXIV native runtime construction failed for {}: {error:?}",
            profile.fingerprint.target.module
          )
        };
      }
    };
    match FfxivAdapter::new(registry, runtime, services) {
      Ok(adapter) => ProbeResult::Verified(adapter),
      Err(status) => ProbeResult::Failed {
        diagnostic: format!("FFXIV adapter identity construction failed with status {status}")
      }
    }
  }

  fn prepare_registry(
    &self,
    services: &AdapterServices,
    version: &str
  ) -> Result<GameRegistry, andromeda_abi::AnStatus> {
    #[cfg(test)]
    {
      return GameRegistry::from_services_with_locator(
        services.memory.clone(),
        GAME_API_SESSION_ID,
        version,
        self.catalog,
        self.module_locator.as_deref()
      );
    }
    #[cfg(not(test))]
    {
      GameRegistry::from_services_with_catalog(services.memory.clone(), GAME_API_SESSION_ID, version, self.catalog)
    }
  }
}

pub fn factory() -> Arc<dyn AdapterFactory> {
  Arc::new(FfxivFactory {
    id: GameId::new("game.ffxiv").expect("static FFXIV adapter ID"),
    catalog: crate::profiles::reviewed_production_profiles(),
    #[cfg(test)]
    module_locator: None
  })
}

#[cfg(test)]
pub(crate) fn factory_with_test_catalog(
  catalog: &'static [crate::profiles::BuildProfile],
  module_locator: Option<
    Arc<
      dyn Fn(&CommonServices, u64) -> Result<(andromeda_abi::AnModuleV1, RetainedModuleHandle), andromeda_abi::AnStatus>
        + Send
        + Sync
    >
  >
) -> Arc<FfxivFactory> {
  Arc::new(FfxivFactory {
    id: GameId::new("game.ffxiv").expect("static FFXIV adapter ID"),
    catalog,
    module_locator
  })
}

#[cfg(test)]
static TEST_RUNTIME: OnceLock<Mutex<Weak<FfxivNativeRuntime<'static>>>> = OnceLock::new();
#[cfg(test)]
static TEST_CHAT_GROUP: OnceLock<Mutex<Option<HookGroup>>> = OnceLock::new();

#[cfg(test)]
fn record_test_runtime(runtime: &Arc<FfxivNativeRuntime<'static>>) {
  let slot = TEST_RUNTIME.get_or_init(|| Mutex::new(Weak::new()));
  *slot.lock().expect("test runtime slot") = Arc::downgrade(runtime);
}

#[cfg(test)]
fn record_test_chat_group(group: &HookGroup) {
  let slot = TEST_CHAT_GROUP.get_or_init(|| Mutex::new(None));
  *slot.lock().expect("test chat group slot") = Some(group.clone());
}

/// Return the runtime owned by the adapter most recently constructed by the
/// real factory. This test-only witness deliberately upgrades the weak link;
/// it never constructs or downcasts a replacement runtime.
#[cfg(test)]
pub(crate) fn test_runtime() -> Option<Arc<FfxivNativeRuntime<'static>>> {
  TEST_RUNTIME
    .get()
    .and_then(|slot| slot.lock().ok().and_then(|runtime| runtime.upgrade()))
}

#[cfg(test)]
pub(crate) fn test_chat_group() -> Option<HookGroup> {
  TEST_CHAT_GROUP
    .get()
    .and_then(|slot| slot.lock().ok().and_then(|group| group.clone()))
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_common::adapters::InterfaceProvider;
  use std::ffi::c_void;

  struct NoopSession;
  impl andromeda_common::adapters::SessionAccess for NoopSession {
    fn validate(&self, _: *mut c_void) -> Result<u64, andromeda_abi::AnStatus> {
      Ok(1)
    }
  }
  struct NoopUi;
  impl UiRequestSink for NoopUi {
    fn request(&self, _: andromeda_common::adapters::UiRequest) {}
  }

  #[test]
  fn failed_optional_incoming_hook_closes_only_its_producer_and_table() {
    let service = EnrichedChatService::new(Admission::new(), Arc::new(NoopSession)).unwrap();
    let interface = crate::incoming_chat::EnrichedChatInterface::new(service.clone());
    let group = HookGroup::new().unwrap();
    let mut context_byte = 0u8;
    let context = (&mut context_byte as *mut u8).cast::<c_void>();
    service.bind_session(1, context as usize).unwrap();

    finish_optional_incoming_hook(crate::incoming_chat::InstallOutcome::Installed, &group, &interface).unwrap();
    assert!(interface.resolve(context).is_ok());
    assert!(!group.is_cancelled());

    finish_optional_incoming_hook(
      crate::incoming_chat::InstallOutcome::Local(String::from("fixture install failure")),
      &group,
      &interface
    )
    .unwrap();
    assert!(group.is_cancelled());
    assert!(matches!(
      interface.resolve(context),
      Err(andromeda_abi::AN_STATUS_NOT_FOUND)
    ));
    assert!(service.resolve(context).is_ok(), "independent service remains admitted");
    service.close_session(1);
  }

  #[test]
  fn unknown_executable_is_rejected_before_version_access() {
    let services = AdapterServices::new(CommonServices::new(), Arc::new(NoopSession), Arc::new(NoopUi));
    let factory = FfxivFactory {
      id: GameId::new("game.ffxiv").unwrap(),
      catalog: crate::profiles::reviewed_production_profiles(),
      module_locator: None
    };
    let reads = std::sync::atomic::AtomicUsize::new(0);
    let observation = ProcessObservation {
      executable_name: String::from("unknown.exe"),
      architecture: String::from("amd64"),
      fingerprint: None,
      version_hint: None
    };
    assert!(matches!(
      factory.prepare_with_version_reader(&observation, &services, || {
        reads.fetch_add(1, Ordering::AcqRel);
        Some(String::from("unused"))
      }),
      ProbeResult::Unsupported
    ));
    assert_eq!(reads.load(Ordering::Acquire), 0);
  }
}
