#ifndef ANDROMEDA_FFXIV_PRESENCE_STATE_H
#define ANDROMEDA_FFXIV_PRESENCE_STATE_H
#include "andromeda.h"
#ifdef __cplusplus
extern "C" {
#endif
#define AN_FFXIV_PRESENCE_STATE_NAMESPACE "ffxiv.presence_state"
#define AN_FFXIV_PRESENCE_STATE_MAJOR 1u
#define AN_FFXIV_PRESENCE_STATE_MINOR 4u
#define AN_FFXIV_PRESENCE_STATE_TAG UINT64_C(0x4646585053545331)
#define AN_FFXIV_PRESENCE_FLAG_PRODUCER_READY UINT64_C(1)
#define AN_FFXIV_PRESENCE_FLAG_STATE_KNOWN UINT64_C(2)
#define AN_FFXIV_PRESENCE_FLAG_CHARACTER_CONTINUITY UINT64_C(4)
#define AN_FFXIV_PRESENCE_FLAG_LOCAL_CHARACTER_ABSENT UINT64_C(8)
#define AN_FFXIV_PRESENCE_OBSERVATION_KIND_UNKNOWN 0u
#define AN_FFXIV_PRESENCE_OBSERVATION_KIND_READY 1u
#define AN_FFXIV_PRESENCE_OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT 2u
#define AN_FFXIV_PRESENCE_OBSERVATION_KIND_LOGGED_OUT 3u
#define AN_FFXIV_PRESENCE_OBSERVATION_PROVENANCE_NONE 0u
#define AN_FFXIV_PRESENCE_OBSERVATION_PROVENANCE_NATIVE_READY 1u
#define AN_FFXIV_PRESENCE_OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING 2u
#define AN_FFXIV_PRESENCE_OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT 3u
#define AN_FFXIV_PRESENCE_KNOWN_CHARACTER_NAME UINT64_C(1)
#define AN_FFXIV_PRESENCE_KNOWN_FREE_COMPANY_TAG UINT64_C(2)
#define AN_FFXIV_PRESENCE_KNOWN_CURRENT_WORLD UINT64_C(4)
#define AN_FFXIV_PRESENCE_KNOWN_HOME_WORLD UINT64_C(8)
#define AN_FFXIV_PRESENCE_KNOWN_JOB UINT64_C(16)
#define AN_FFXIV_PRESENCE_KNOWN_LEVEL UINT64_C(32)
#define AN_FFXIV_PRESENCE_KNOWN_ONLINE UINT64_C(64)
#define AN_FFXIV_PRESENCE_KNOWN_CONDITIONS UINT64_C(128)
#define AN_FFXIV_PRESENCE_KNOWN_TERRITORY UINT64_C(256)
#define AN_FFXIV_PRESENCE_KNOWN_LOADING UINT64_C(512)
#define AN_FFXIV_PRESENCE_KNOWN_PARTY_COUNT UINT64_C(1024)
#define AN_FFXIV_PRESENCE_KNOWN_CONTENT_ID UINT64_C(2048)
#define AN_FFXIV_PRESENCE_KNOWN_HOUSING_WARD UINT64_C(4096)
#define AN_FFXIV_PRESENCE_KNOWN_PUBLIC_INSTANCE UINT64_C(8192)
#define AN_FFXIV_PRESENCE_KNOWN_ONLINE_STATUS_ID UINT64_C(16384)
/* v1.4 subsets, independent of complete KNOWN_CONDITIONS: only these canonical
 * ordinals are known. Other zero bytes remain unknown. */
#define AN_FFXIV_PRESENCE_KNOWN_DUTY_CONDITION UINT64_C(32768) /* ordinal 34 */
#define AN_FFXIV_PRESENCE_KNOWN_CUTSCENE_CONDITIONS UINT64_C(65536) /* 35, 58, 78 */
/* Legacy source alias only; this unpublished service makes no v1.0
 * consumer-compatibility promise. The v1.4 body remains 336 bytes. */
#define AN_FFXIV_PRESENCE_KNOWN_FREE_COMPANY_NAME AN_FFXIV_PRESENCE_KNOWN_FREE_COMPANY_TAG
#define AN_FFXIV_PRESENCE_ONLINE_UNKNOWN 0u
#define AN_FFXIV_PRESENCE_ONLINE_OFFLINE 1u
#define AN_FFXIV_PRESENCE_ONLINE_ONLINE 2u
/* Raw GameMain::TerritoryLoadState values; this is not a boolean flag. */
#define AN_FFXIV_PRESENCE_LOADING_UNKNOWN 0u
#define AN_FFXIV_PRESENCE_LOADING_LOADING 1u
#define AN_FFXIV_PRESENCE_LOADING_LOADED 2u
#define AN_FFXIV_PRESENCE_LOADING_UNLOADING 3u
typedef struct AnFfxivPresenceStateV1 {
  AnHeader header;
  uint8_t online_status_id;
  uint8_t observation_kind, observation_provenance, _reserved;
  uint64_t flags, owner_generation, sample_sequence, continuity_epoch, sample_age_millis, known, content_id;
  uint8_t character_name[64], free_company_tag[64];
  uint16_t current_world_id, home_world_id;
  uint8_t job_id, level, online_state, loading_state;
  uint32_t territory_id, map_id;
  uint8_t party_count, party_known;
  uint16_t housing_ward;
  uint32_t public_instance_id;
  uint8_t condition_flags[112];
} AnFfxivPresenceStateV1;
typedef AnStatus (AN_CALL *AnFfxivPresenceStateSnapshotFn)(void *, AnFfxivPresenceStateV1 *, uint32_t);
typedef struct AnFfxivPresenceStateV1Table {
  AnHeader header;
  AnFfxivPresenceStateSnapshotFn snapshot;
} AnFfxivPresenceStateV1Table;
#ifdef __cplusplus
}
#endif
#endif
