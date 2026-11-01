/* Independent native consumer of the canonical FFXIV condition ABI.  The
 * callback records the selected delivery owner and the producer's original
 * Tick counter; it never observes the stream through Rust helpers. */
#include "andromeda_ffxiv_condition.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>

_Static_assert(sizeof(AnFfxivConditionSubscription) == 32, "condition handle ABI");
_Static_assert(sizeof(AnFfxivConditionSnapshotV1) == 168, "condition snapshot ABI");
_Static_assert(sizeof(AnFfxivConditionEventV1) == 184, "condition event ABI");
_Static_assert(sizeof(AnFfxivConditionV1) == 56, "condition table ABI");
_Static_assert(offsetof(AnFfxivConditionEventV1, condition_flags) == 72, "condition event flags offset");

extern uint32_t producer_counter(uint32_t kind);

static const AnFfxivConditionV1 *API;
static void *CLIENT_CONTEXT;
static AnFfxivConditionSubscription SUBSCRIPTION;
static DWORD OWNER_THREAD;
#define CONDITION_PACKET_LIMIT 8u
typedef struct {
  uint64_t sequence, continuity_epoch, lost_count, lost_total, tick;
  uint32_t kind, flags, reason, changed_index;
  uint8_t changed_value;
  uint8_t condition_flags[AN_FFXIV_CONDITION_FLAG_COUNT];
} ConditionPacket;
static ConditionPacket PACKETS[CONDITION_PACKET_LIMIT];
static _Atomic uint64_t CALLBACKS, ERRORS, LAST_CALLBACK_THREAD, CALLBACK_TICK, LAST_SEQ;
static _Atomic uint32_t LAST_KIND, LAST_INDEX, LAST_VALUE;

static int zero_flags(const uint8_t *flags) {
  for (unsigned i = 0; i < AN_FFXIV_CONDITION_FLAG_COUNT; ++i) if (flags[i]) return 0;
  return 1;
}
static int only_flag(const uint8_t *flags, unsigned index) {
  for (unsigned i = 0; i < AN_FFXIV_CONDITION_FLAG_COUNT; ++i)
    if (flags[i] != (uint8_t)(i == index)) return 0;
  return 1;
}

static AnStatus AN_CALL observed(void *userdata, const AnFfxivConditionEventV1 *event) {
  uint64_t number = atomic_fetch_add_explicit(&CALLBACKS, 1, memory_order_relaxed);
  if (userdata != CLIENT_CONTEXT || event == NULL || GetCurrentThreadId() != OWNER_THREAD) {
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
    return AN_OK;
  }
  if (number >= CONDITION_PACKET_LIMIT) {
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
    return AN_OK;
  }
  ConditionPacket *packet = &PACKETS[number];
  packet->sequence = event->sequence;
  packet->continuity_epoch = event->continuity_epoch;
  packet->lost_count = event->lost_count;
  packet->lost_total = event->lost_total;
  packet->kind = event->kind;
  packet->flags = event->flags;
  packet->reason = event->reason;
  packet->changed_index = event->changed_index;
  packet->changed_value = event->changed_value;
  memcpy(packet->condition_flags, event->condition_flags, sizeof(packet->condition_flags));
  packet->tick = producer_counter(0);
  if (event->header.struct_size != sizeof(*event) || event->header.major != AN_FFXIV_CONDITION_MAJOR ||
      event->header.minor != AN_FFXIV_CONDITION_MINOR || event->lost_count || event->lost_total)
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
  if (number == 0 &&
      (event->kind != AN_FFXIV_CONDITION_KIND_CHANGED || event->sequence != 1 || event->continuity_epoch != 0 ||
       event->flags != (AN_FFXIV_CONDITION_EVENT_PRODUCER_READY | AN_FFXIV_CONDITION_EVENT_STATE_KNOWN) ||
       event->reason != AN_FFXIV_CONDITION_RESYNC_REASON_NONE || event->changed_index != 111 ||
       event->changed_value != 0 || !zero_flags(event->condition_flags)))
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
  if (number == 1 &&
      (event->kind != AN_FFXIV_CONDITION_KIND_RESYNC || event->sequence != 2 || event->continuity_epoch != 1 ||
       event->flags != (AN_FFXIV_CONDITION_EVENT_PRODUCER_READY | AN_FFXIV_CONDITION_EVENT_RESYNC_REPLACEMENT) ||
       event->reason != AN_FFXIV_CONDITION_RESYNC_REASON_MISSING_SAMPLE || event->changed_index != 0 ||
       event->changed_value != 0 || !zero_flags(event->condition_flags)))
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
  if (number == 2 &&
      (event->kind != AN_FFXIV_CONDITION_KIND_RESYNC || event->sequence != 3 || event->continuity_epoch != 1 ||
       event->flags != (AN_FFXIV_CONDITION_EVENT_PRODUCER_READY | AN_FFXIV_CONDITION_EVENT_STATE_KNOWN |
                        AN_FFXIV_CONDITION_EVENT_RESYNC_REPLACEMENT) ||
       event->reason != AN_FFXIV_CONDITION_RESYNC_REASON_MISSING_SAMPLE || event->changed_index != 0 ||
       event->changed_value != 0 || !zero_flags(event->condition_flags)))
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
  if (number == 3 &&
      (event->kind != AN_FFXIV_CONDITION_KIND_CHANGED || event->sequence != 4 || event->continuity_epoch != 1 ||
       event->flags != (AN_FFXIV_CONDITION_EVENT_PRODUCER_READY | AN_FFXIV_CONDITION_EVENT_STATE_KNOWN) ||
       event->reason != AN_FFXIV_CONDITION_RESYNC_REASON_NONE || event->changed_index != 111 ||
       event->changed_value != 1 || !only_flag(event->condition_flags, 111)))
    atomic_fetch_add_explicit(&ERRORS, 1, memory_order_relaxed);
  atomic_store_explicit(&LAST_CALLBACK_THREAD, GetCurrentThreadId(), memory_order_relaxed);
  atomic_store_explicit(&CALLBACK_TICK, packet->tick, memory_order_relaxed);
  atomic_store_explicit(&LAST_SEQ, packet->sequence, memory_order_relaxed);
  atomic_store_explicit(&LAST_KIND, packet->kind, memory_order_relaxed);
  atomic_store_explicit(&LAST_INDEX, packet->changed_index, memory_order_relaxed);
  atomic_store_explicit(&LAST_VALUE, packet->changed_value, memory_order_relaxed);
  return AN_OK;
}

__declspec(dllexport) AnStatus condition_client_begin(const AnFfxivConditionV1 *api, void *context) {
  if (api == NULL || context == NULL || api->header.struct_size != sizeof(*api) ||
      api->header.major != AN_FFXIV_CONDITION_MAJOR || api->header.minor != AN_FFXIV_CONDITION_MINOR ||
      api->snapshot == NULL || api->subscribe == NULL || api->unsubscribe == NULL || api->quiescence == NULL ||
      api->release == NULL)
    return AN_STATUS_VERSION;
  API = api;
  CLIENT_CONTEXT = context;
  OWNER_THREAD = GetCurrentThreadId();
  atomic_store_explicit(&CALLBACKS, 0, memory_order_relaxed);
  atomic_store_explicit(&ERRORS, 0, memory_order_relaxed);
  atomic_store_explicit(&LAST_CALLBACK_THREAD, 0, memory_order_relaxed);
  atomic_store_explicit(&CALLBACK_TICK, 0, memory_order_relaxed);
  atomic_store_explicit(&LAST_SEQ, 0, memory_order_relaxed);
  atomic_store_explicit(&LAST_KIND, UINT32_MAX, memory_order_relaxed);
  atomic_store_explicit(&LAST_INDEX, UINT32_MAX, memory_order_relaxed);
  atomic_store_explicit(&LAST_VALUE, UINT32_MAX, memory_order_relaxed);
  memset(PACKETS, 0, sizeof(PACKETS));
  AnFfxivConditionSnapshotV1 initial;
  AnStatus status = API->snapshot(CLIENT_CONTEXT, &initial, sizeof(initial));
  if (status != AN_OK || initial.header.struct_size != sizeof(initial) ||
      initial.flags != AN_FFXIV_CONDITION_SNAPSHOT_PRODUCER_READY || initial.sequence != 0)
    return status == AN_OK ? AN_STATUS_FAULT : status;
  return API->subscribe(CLIENT_CONTEXT, observed, CLIENT_CONTEXT, &SUBSCRIPTION, sizeof(SUBSCRIPTION), &initial, sizeof(initial));
}

__declspec(dllexport) AnStatus condition_client_snapshot(uint64_t *metadata, uint8_t *flags) {
  if (metadata == NULL || flags == NULL) return AN_STATUS_INVALID_ARGUMENT;
  AnFfxivConditionSnapshotV1 snapshot;
  AnStatus status = API->snapshot(CLIENT_CONTEXT, &snapshot, sizeof(snapshot));
  if (status != AN_OK) return status;
  metadata[0] = snapshot.flags;
  metadata[1] = snapshot.sequence;
  metadata[2] = snapshot.continuity_epoch;
  metadata[3] = snapshot.retention_overwrites;
  metadata[4] = snapshot.owner_generation;
  memcpy(flags, snapshot.condition_flags, sizeof(snapshot.condition_flags));
  return AN_OK;
}

__declspec(dllexport) AnStatus condition_client_probe_packet(uint32_t index, uint64_t *metadata, uint8_t *flags) {
  if (metadata == NULL || flags == NULL) return AN_STATUS_INVALID_ARGUMENT;
  if (index >= CONDITION_PACKET_LIMIT || index >= atomic_load_explicit(&CALLBACKS, memory_order_acquire))
    return AN_STATUS_NOT_FOUND;
  ConditionPacket packet = PACKETS[index];
  metadata[0] = packet.sequence;
  metadata[1] = packet.continuity_epoch;
  metadata[2] = packet.lost_count;
  metadata[3] = packet.lost_total;
  metadata[4] = packet.kind;
  metadata[5] = packet.flags;
  metadata[6] = packet.reason;
  metadata[7] = packet.changed_index;
  metadata[8] = packet.changed_value;
  metadata[9] = packet.tick;
  memcpy(flags, packet.condition_flags, sizeof(packet.condition_flags));
  return AN_OK;
}

__declspec(dllexport) void condition_client_probe(uint64_t *out) {
  out[0] = atomic_load_explicit(&CALLBACKS, memory_order_relaxed);
  out[1] = atomic_load_explicit(&ERRORS, memory_order_relaxed);
  out[2] = atomic_load_explicit(&LAST_CALLBACK_THREAD, memory_order_relaxed);
  out[3] = OWNER_THREAD;
  out[4] = atomic_load_explicit(&CALLBACK_TICK, memory_order_relaxed);
  out[5] = atomic_load_explicit(&LAST_SEQ, memory_order_relaxed);
  out[6] = atomic_load_explicit(&LAST_KIND, memory_order_relaxed);
  out[7] = atomic_load_explicit(&LAST_INDEX, memory_order_relaxed);
  out[8] = atomic_load_explicit(&LAST_VALUE, memory_order_relaxed);
}

__declspec(dllexport) AnStatus condition_client_end(void) {
  AnSubscriptionStateV1 state;
  AnStatus status = API->unsubscribe(CLIENT_CONTEXT, SUBSCRIPTION, &state, sizeof(state));
  if (status != AN_OK || (state.flags & (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT)) !=
      (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT))
    return status == AN_OK ? AN_STATUS_NOT_READY : status;
  return API->release(CLIENT_CONTEXT, SUBSCRIPTION);
}
