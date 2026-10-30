#ifndef ANDROMEDA_FFXIV_OBJECT_LIFECYCLE_H
#define ANDROMEDA_FFXIV_OBJECT_LIFECYCLE_H
#include "andromeda_object_lifecycle.h"
#define AN_FFXIV_ADDON_REFRESH UINT64_C(0x4646584152454631)
#define AN_FFXIV_AGENT_SHOW UINT64_C(0x4646584153485731)
#define AN_FFXIV_AGENT_HIDE UINT64_C(0x4646584148494431)
#define AN_FFXIV_AGENT_UPDATE UINT64_C(0x4646584155504431)
#define AN_FFXIV_AGENT_RECEIVE_EVENT UINT64_C(0x4646584152435631)
#define AN_FFXIV_AGENT_RECEIVE_EVENT_WITH_RESULT UINT64_C(0x4646584152534c31)
#define AN_FFXIV_AGENT_LEVEL_CHANGE UINT64_C(0x464658414c564c31)
#define AN_FFXIV_AGENT_CLASS_JOB_CHANGE UINT64_C(0x46465841434c5331)
#define AN_FFXIV_AGENT_GAME_EVENT UINT64_C(0x46465841474d4531)
#define AN_FFXIV_ADDON_SETUP UINT64_C(0x4646584453455431)
#define AN_FFXIV_ADDON_UPDATE UINT64_C(0x4646584455504431)
#define AN_FFXIV_ADDON_DRAW UINT64_C(0x4646584444525731)
#define AN_FFXIV_ADDON_FINALIZE UINT64_C(0x4646584446494e31)
#define AN_FFXIV_ADDON_REQUESTED_UPDATE UINT64_C(0x4646584452515531)
#define AN_FFXIV_ADDON_RECEIVE_EVENT UINT64_C(0x4646584452435631)
#define AN_FFXIV_ADDON_OPEN UINT64_C(0x464658444f504e31)
#define AN_FFXIV_ADDON_CLOSE UINT64_C(0x46465844434c5331)
#define AN_FFXIV_ADDON_SHOW UINT64_C(0x4646584453485731)
#define AN_FFXIV_ADDON_HIDE UINT64_C(0x4646584448494431)
#define AN_FFXIV_ADDON_MOVE UINT64_C(0x464658444d4f5631)
#define AN_FFXIV_ADDON_MOUSE_OVER UINT64_C(0x464658444f565231)
#define AN_FFXIV_ADDON_MOUSE_OUT UINT64_C(0x464658444f555431)
#define AN_FFXIV_ADDON_FOCUS UINT64_C(0x46465844464f4331)
#define AN_FFXIV_ADDON_FOCUS_CHANGED UINT64_C(0x4646584446434831)
typedef struct AnFfxivAgentGameEventV1 {int32_t game_event;} AnFfxivAgentGameEventV1;
typedef struct AnFfxivAddonUpdateV1 {float delta;} AnFfxivAddonUpdateV1;
typedef struct AnFfxivAddonRequestedUpdateV1 {void *number_arrays,*string_arrays;} AnFfxivAddonRequestedUpdateV1;
typedef struct AnFfxivAddonReceiveV1 {void *event,*event_data;int32_t event_param;uint8_t event_type,reserved[3];} AnFfxivAddonReceiveV1;
typedef struct AnFfxivAddonOpenV1 {uint32_t depth_layer;uint8_t result,reserved[3];} AnFfxivAddonOpenV1;
typedef struct AnFfxivAddonCloseV1 {uint8_t fire_callback,result,reserved[2];} AnFfxivAddonCloseV1;
typedef struct AnFfxivAddonShowV1 {uint32_t unset_flags;uint8_t silence,reserved[3];} AnFfxivAddonShowV1;
typedef struct AnFfxivAddonHideV1 {uint32_t set_flags;uint8_t unknown,call_hide_callback,reserved[2];} AnFfxivAddonHideV1;
typedef struct AnFfxivAddonFocusChangedV1 {uint8_t is_focused;} AnFfxivAddonFocusChangedV1;
typedef struct AnFfxivAgentReceiveV1 {
  void *return_value, *values;
  uint64_t event_kind;
  uint32_t value_count, reserved;
  void *result; /* actual original return pointer, POST only */
} AnFfxivAgentReceiveV1;
typedef struct AnFfxivAgentUpdateV1 {uint32_t frame_count;} AnFfxivAgentUpdateV1;
typedef struct AnFfxivAgentLevelChangeV1 {uint8_t class_job_id, reserved; uint16_t level;} AnFfxivAgentLevelChangeV1;
typedef struct AnFfxivAgentClassJobChangeV1 {uint8_t class_job_id;} AnFfxivAgentClassJobChangeV1;
typedef struct AnFfxivAddonRefreshV1 {
  void *values; /* AtkValue*, normal native count/type/lifetime rules. */
  uint32_t value_count;
  uint8_t result; /* native bool return, POST only */
  uint8_t reserved[3];
} AnFfxivAddonRefreshV1;
/* Refresh: receiver is the original AtkUnitBase*, name/ID snapshot at PRE,
 * values remain borrowed and can be used with ordinary native API rules.
 * Show: receiver is original AgentInterface*, ID from current AgentModule,
 * no name/payload. Current AgentModule entries are routed through resident
 * per-vtable copies on actual framework ticks, preserving concrete overrides
 * and per-slot identity even when Show and Hide alias the same original code.
 * Late/recreated entries are admitted on the next tick, not before discovery.
 * ReceiveEvent(s), Show, Hide, Update, LevelChange and ClassJobChange expose
 * PRE/POST views. GameEvent uses the selected generated lifecycle supplement.
 * Addons expose31 phases; FINALIZE is PRE_ONLY and cannot register POST.
 * ADDON_REFRESH is shared by manager and direct OnRefresh paths; nested calls
 * produce one pair, not duplicate delivery. Setup uses the existing16-byte
 * AnFfxivAddonRefreshV1 values/count schema, with result remaining zero.
 * Generated native wrappers resolve retained original entries and intentionally
 * bypass these vtable events; native calls through routed vptrs deliver them. */
#endif
