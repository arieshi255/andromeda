/* Real independently compiled native callees/objects for the producer hooks.
 * No game process or plugin is loaded. Sizes/offsets follow the pinned FCS API. */
#include <stdint.h>
#include <string.h>
#include <limits.h>
extern int addon_fixture_reset(void *,void *);
extern int addon_fixture_is_object(void *);
extern uint8_t addon_fixture_manager_refresh(void *,uint32_t,void *);
extern void *addon_fixture_object(uint32_t);
extern uint32_t addon_fixture_run(uint32_t,uint32_t);

static _Alignas(8) uint8_t FRAMEWORK[13784];
static _Alignas(8) uint8_t UI[2][16];
static _Alignas(8) uint8_t AGENTS[4120];
static _Alignas(8) uint8_t LOBBY[9176];
static _Alignas(8) uint8_t OTHER_AGENT[40], UNKNOWN_AGENT[40], LATE_AGENT[40], REPLACED_AGENT[40], ATK[712], MANAGER[40096], ADDONS[2][568];
static uintptr_t MANAGER_VTABLE[11], AGENT_VTABLE[60], OTHER_AGENT_VTABLE[60];
static uint32_t REFRESHES, SHOWS, LAST_X, LAST_VALUE, LAST_AGENT;
static uint32_t AGENT_TOTAL[4], AGENT_OPS[4][8], ACTIVE_AGENT_OP, VARIANT[4];
static unsigned agent_index(void *self) {return self==LOBBY?0:self==OTHER_AGENT||self==REPLACED_AGENT?1:self==LATE_AGENT?2:3;}
static void record_agent(void *self, uint32_t variant) {
  unsigned id=agent_index(self); AGENT_TOTAL[id]++;VARIANT[id]=variant;
  if(ACTIVE_AGENT_OP<8) AGENT_OPS[id][ACTIVE_AGENT_OP]++;
}
static _Alignas(8) uint8_t CONDITIONS[116];
static _Alignas(8) uint8_t LOCAL_PLAYER[30448];
static uintptr_t FRAMEWORK_SLOT, CONDITIONS_SLOT, LOCAL_PLAYER_SLOT;
static uintptr_t FRAMEWORK_VTABLE[5], UI_VTABLE[187], LOGOUT_VTABLE[2];
static uint32_t TICKS, LOGOUTS, UI_CALLS, AGENT_CALLS, BAD_RECEIVERS, CURRENT_UI;
static uint32_t CLASS_CHANGES, LAST_CLASS_JOB;
static uint8_t FRAMEWORK_MARKER[12] = {0xd1, 0x71, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x91};
static uint8_t CONDITIONS_MARKER[12] = {0xd2, 0x72, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x92};
static uint8_t LOCAL_PLAYER_MARKER[12] = {0xd3, 0x73, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x93};
static uint8_t AGENT_MARKER[9] = {0xe8, 0, 0, 0, 0, 0x83, 0x7b, 0x48, 0};
/* No receiver/code lives here. The Rust test makes this entire owned page
 * unreadable after bootstrap: cold full-image scans must then fail, while
 * cached anchors and live object/relative-pointer validation remain usable. */
static _Alignas(4096) uint8_t SCAN_ONLY_PAGE[4096];
__declspec(dllexport) void *producer_scan_only_page(void) { return SCAN_ONLY_PAGE; }

typedef struct { int32_t type; int32_t code; } Params;
static __attribute__((noinline)) uint8_t tick(void *self) {
  TICKS++;
  if (self != FRAMEWORK) BAD_RECEIVERS++;
  return 1;
}
static __attribute__((noinline)) void *get_agent_module(void *self) {
  UI_CALLS++;
  if (self != UI[CURRENT_UI]) BAD_RECEIVERS++;
  return AGENTS;
}
static __attribute__((noinline)) void *get_agent(void *self, uint32_t id) {
  AGENT_CALLS++;
  if (self != AGENTS || id != 0) BAD_RECEIVERS++;
  return id == 0 ? LOBBY : 0;
}
static __attribute__((noinline)) void on_logout(void *self, Params *params) {
  LOGOUTS++;
  if (self != LOBBY + 48) BAD_RECEIVERS++;
  LOBBY[4824] = 0;
  /* Parameter observations must already have been copied by the detour. */
  if (params) { params->type = -123; params->code = -456; }
}
static __attribute__((noinline)) void show_class_change(void *self, uint32_t class_job_id) {
  CLASS_CHANGES++;
  if (self != UI[CURRENT_UI]) BAD_RECEIVERS++;
  LAST_CLASS_JOB = class_job_id;
}
static __attribute__((noinline)) void *get_atk_module(void *self) {
  if (self != UI[CURRENT_UI]) BAD_RECEIVERS++;
  return ATK;
}
static __attribute__((noinline)) uint8_t refresh_addon(void *self, void *addon, uint32_t count, void *values) {
  REFRESHES++;
  if(addon_fixture_is_object(addon)) {if(self!=MANAGER) BAD_RECEIVERS++;return addon_fixture_manager_refresh(addon,count,values);}
  if (self != MANAGER || (addon != ADDONS[0] && addon != ADDONS[1]) || count != 1 || !values) BAD_RECEIVERS++;
  uint16_t x; memcpy(&x, (uint8_t *)addon+468, 2); LAST_X=x;
  memcpy(&LAST_VALUE, (uint8_t *)values+8, 4);
  uint32_t updated=88; memcpy((uint8_t *)values+8,&updated,4);
  return 1;
}
static __attribute__((noinline)) void agent_show(void *self) {
  record_agent(self,0);
  SHOWS++;
  if (self != LOBBY && self != OTHER_AGENT && self != UNKNOWN_AGENT && self != LATE_AGENT && self != REPLACED_AGENT) BAD_RECEIVERS++;
  memcpy(&LAST_AGENT,(uint8_t *)self+32,4);
  uint32_t updated=LAST_AGENT+1; memcpy((uint8_t *)self+32,&updated,4);
}
static __attribute__((noinline)) void agent_show_override(void *self) {agent_show(self);VARIANT[agent_index(self)]=1;}
static __attribute__((noinline)) void agent_update(void *self,uint32_t frame) {record_agent(self,0);if(frame!=77) BAD_RECEIVERS++;}
static __attribute__((noinline)) void agent_level(void *self,uint8_t job,uint16_t level) {record_agent(self,0);if(job!=9 || level!=99) BAD_RECEIVERS++;}
static __attribute__((noinline)) void agent_class(void *self,uint8_t job) {record_agent(self,0);if(job!=23) BAD_RECEIVERS++;}
static __attribute__((noinline)) void agent_game_event(void *self,int32_t event) {record_agent(self,0);if(event!=-77) BAD_RECEIVERS++;}
static __attribute__((noinline)) void *agent_receive(void *self,void *ret,void *values,uint32_t count,uint64_t kind) {
  record_agent(self,0);if(count!=1 || kind!=UINT64_C(0x123456789abcdef0) || !values || !ret) BAD_RECEIVERS++;
  uint32_t result=123;memcpy((uint8_t *)ret+8,&result,4);return ret;
}
static __attribute__((noinline)) uint32_t agent_untouched(void *self) {(void)self;return 4040;}
static void store_pointer(void *address, uintptr_t value) { memcpy(address, &value, 8); }
static int relative(uint8_t *marker, uint32_t offset, uintptr_t target) {
  int64_t value = (int64_t)target - (int64_t)(uintptr_t)(marker + offset + 4);
  if (value < INT32_MIN || value > INT32_MAX) return 0;
  int32_t displacement = (int32_t)value;
  memcpy(marker + offset, &displacement, 4);
  return 1;
}
__declspec(dllexport) int producer_reset(void) {
  TICKS = LOGOUTS = UI_CALLS = AGENT_CALLS = BAD_RECEIVERS = CURRENT_UI = 0;
  CLASS_CHANGES = LAST_CLASS_JOB = 0;
  REFRESHES=SHOWS=LAST_X=LAST_VALUE=LAST_AGENT=0;
  memset(AGENT_TOTAL,0,sizeof(AGENT_TOTAL));memset(AGENT_OPS,0,sizeof(AGENT_OPS));ACTIVE_AGENT_OP=2;
  FRAMEWORK_VTABLE[4] = (uintptr_t)&tick;
  UI_VTABLE[37] = (uintptr_t)&get_agent_module;
  UI_VTABLE[7] = (uintptr_t)&get_atk_module;
  UI_VTABLE[186] = (uintptr_t)&show_class_change;
  LOGOUT_VTABLE[1] = (uintptr_t)&on_logout;
  store_pointer(FRAMEWORK, (uintptr_t)FRAMEWORK_VTABLE);
  store_pointer(FRAMEWORK + 11112, (uintptr_t)UI[0]);
  store_pointer(UI[0], (uintptr_t)UI_VTABLE);
  store_pointer(UI[1], (uintptr_t)UI_VTABLE);
  store_pointer(LOBBY + 48, (uintptr_t)LOGOUT_VTABLE);
  MANAGER_VTABLE[10]=(uintptr_t)&refresh_addon;
  AGENT_VTABLE[3]=(uintptr_t)&agent_show;
  AGENT_VTABLE[0]=AGENT_VTABLE[1]=(uintptr_t)&agent_receive;
  AGENT_VTABLE[5]=(uintptr_t)&agent_show; /* Deliberate Show/Hide alias. */
  AGENT_VTABLE[7]=(uintptr_t)&agent_update;AGENT_VTABLE[11]=(uintptr_t)&agent_level;AGENT_VTABLE[12]=(uintptr_t)&agent_class;
  AGENT_VTABLE[10]=(uintptr_t)&agent_game_event;
  AGENT_VTABLE[40]=(uintptr_t)&agent_untouched;
  memcpy(OTHER_AGENT_VTABLE,AGENT_VTABLE,sizeof(AGENT_VTABLE));
  OTHER_AGENT_VTABLE[3]=OTHER_AGENT_VTABLE[5]=(uintptr_t)&agent_show_override;
  store_pointer(MANAGER,(uintptr_t)MANAGER_VTABLE);
  store_pointer(ATK+704,(uintptr_t)MANAGER);
  store_pointer(LOBBY,(uintptr_t)AGENT_VTABLE);
  store_pointer(OTHER_AGENT,(uintptr_t)OTHER_AGENT_VTABLE);
  store_pointer(UNKNOWN_AGENT,(uintptr_t)AGENT_VTABLE);
  store_pointer(LOBBY+16,(uintptr_t)UI[0]);
  store_pointer(OTHER_AGENT+16,(uintptr_t)UI[0]);
  store_pointer(UNKNOWN_AGENT+16,(uintptr_t)UI[0]);
  store_pointer(AGENTS+32,(uintptr_t)LOBBY);
  store_pointer(AGENTS+40,(uintptr_t)OTHER_AGENT);
  memcpy(ADDONS[0]+8,"Window",7);memcpy(ADDONS[1]+8,"Other",6);
  uint16_t id=7;memcpy(ADDONS[0]+484,&id,2);id=8;memcpy(ADDONS[1]+484,&id,2);
  FRAMEWORK_SLOT = 0; /* Exercise data-only bootstrap while singleton is absent. */
  CONDITIONS_SLOT = (uintptr_t)CONDITIONS;
  LOCAL_PLAYER_SLOT = 0;
  LOBBY[4824] = 1; /* Late-loaded producer must establish a baseline, not Login. */
  return relative(FRAMEWORK_MARKER, 8, (uintptr_t)&FRAMEWORK_SLOT)
      && relative(CONDITIONS_MARKER, 8, (uintptr_t)&CONDITIONS_SLOT)
      && relative(LOCAL_PLAYER_MARKER, 8, (uintptr_t)&LOCAL_PLAYER_SLOT)
      && relative(AGENT_MARKER, 1, (uintptr_t)&get_agent)
      && addon_fixture_reset(MANAGER,ADDONS);
}
__declspec(dllexport) void producer_publish_framework(void) { FRAMEWORK_SLOT = (uintptr_t)FRAMEWORK; }
__declspec(dllexport) uint8_t producer_run_tick(void) {
  return ((uint8_t (*)(void *))FRAMEWORK_VTABLE[4])(FRAMEWORK);
}
__declspec(dllexport) void producer_run_logout(int32_t type, int32_t code) {
  Params params = {type, code};
  ((void (*)(void *, Params *))LOGOUT_VTABLE[1])(LOBBY + 48, &params);
}
__declspec(dllexport) void producer_run_class_change(uint32_t class_job_id) {
  ((void (*)(void *, uint32_t))UI_VTABLE[186])(UI[CURRENT_UI], class_job_id);
}
__declspec(dllexport) uint8_t producer_run_refresh(uint32_t which) {
  uint8_t *addon=ADDONS[which ? 1 : 0];uint16_t x=0;memcpy(addon+468,&x,2);
  _Alignas(8) uint64_t values[2]={0,3};
  return ((uint8_t (*)(void *,void *,uint32_t,void *))MANAGER_VTABLE[10])(MANAGER,addon,1,values);
}
__declspec(dllexport) void producer_run_show(uint32_t which) {
  void *agent=which==0 ? LOBBY : which==1 ? OTHER_AGENT : UNKNOWN_AGENT;
  uint32_t id=5;memcpy((uint8_t *)agent+32,&id,4);
  ACTIVE_AGENT_OP=2;
  uintptr_t table;memcpy(&table,agent,8);
  ((void (*)(void *))((uintptr_t *)table)[3])(agent);
}
__declspec(dllexport) void *producer_lifecycle_object(uint32_t kind) {uintptr_t other;memcpy(&other,AGENTS+40,8);return kind==0 ? ADDONS[0] : kind==1 ? LOBBY : (void *)other;}
__declspec(dllexport) void *producer_agent(uint32_t id) {uintptr_t ptr=0;if(id<509) memcpy(&ptr,AGENTS+32+id*8,8);return (void *)ptr;}
__declspec(dllexport) uint32_t producer_agent_counter(uint32_t id,uint32_t op) {return op<7?AGENT_OPS[id][op]:op==7?AGENT_TOTAL[id]:VARIANT[id];}
__declspec(dllexport) uint32_t producer_agent_run(uint32_t id,uint32_t op) {
  void *agent=producer_agent(id);if(!agent) return 0;uintptr_t table;memcpy(&table,agent,8);uintptr_t *v=(uintptr_t *)table;ACTIVE_AGENT_OP=op;
  _Alignas(8) uint64_t ret[2]={0,0},values[2]={0,4};
  switch(op) {
    case 0:case 1: return ((void *(*)(void *,void *,void *,uint32_t,uint64_t))v[op])(agent,ret,values,1,UINT64_C(0x123456789abcdef0))==ret && ret[1]==123;
    case 2:case 3: ((void (*)(void *))v[op==2?3:5])(agent);break;
    case 4: ((void (*)(void *,uint32_t))v[7])(agent,77);break;
    case 5: ((void (*)(void *,uint8_t,uint16_t))v[11])(agent,9,99);break;
    case 6: ((void (*)(void *,uint8_t))v[12])(agent,23);break;
    case 7: ((void (*)(void *,int32_t))v[10])(agent,-77);break;
    default:return ((uint32_t (*)(void *))v[40])(agent);
  }
  return 1;
}
__declspec(dllexport) void producer_route_snapshot(uint64_t *out) {
  memcpy(out,LOBBY,8);memcpy(out+1,OTHER_AGENT,8);memcpy(out+2,addon_fixture_object(0),8);memcpy(out+3,addon_fixture_object(1),8);
}
__declspec(dllexport) uint32_t producer_idle_loop(uint32_t count) {
  for(uint32_t i=0;i<count;i++) if(!producer_agent_run(0,4) || !addon_fixture_run(0,2)) return 0;
  return 1;
}
__declspec(dllexport) void producer_agent_late(void) {store_pointer(LATE_AGENT,(uintptr_t)OTHER_AGENT_VTABLE);store_pointer(LATE_AGENT+16,(uintptr_t)UI[CURRENT_UI]);store_pointer(AGENTS+48,(uintptr_t)LATE_AGENT);}
__declspec(dllexport) void producer_agent_replace(void) {store_pointer(REPLACED_AGENT,(uintptr_t)OTHER_AGENT_VTABLE);store_pointer(REPLACED_AGENT+16,(uintptr_t)UI[CURRENT_UI]);store_pointer(AGENTS+40,(uintptr_t)REPLACED_AGENT);}
__declspec(dllexport) void producer_flags(int32_t flag, uint32_t player) {
  memset(CONDITIONS, 0, sizeof(CONDITIONS));
  if (flag >= 0 && flag < 112) CONDITIONS[flag] = 1;
  LOCAL_PLAYER_SLOT = player ? (uintptr_t)LOCAL_PLAYER : 0;
}
/* Fixture-only control for exercising the native singleton re-read. */
__declspec(dllexport) void producer_condition_singleton(uint32_t present) {
  CONDITIONS_SLOT = present ? (uintptr_t)CONDITIONS : 0;
}
__declspec(dllexport) void producer_switch_ui(void) {
  CURRENT_UI ^= 1;
  store_pointer(FRAMEWORK + 11112, (uintptr_t)UI[CURRENT_UI]);
  store_pointer(LOBBY+16,(uintptr_t)UI[CURRENT_UI]);
  store_pointer(OTHER_AGENT+16,(uintptr_t)UI[CURRENT_UI]);
  store_pointer(UNKNOWN_AGENT+16,(uintptr_t)UI[CURRENT_UI]);
  store_pointer(LATE_AGENT+16,(uintptr_t)UI[CURRENT_UI]);
  store_pointer(REPLACED_AGENT+16,(uintptr_t)UI[CURRENT_UI]);
}
__declspec(dllexport) uint32_t producer_counter(uint32_t kind) {
  switch (kind) {
    case 0: return TICKS;
    case 1: return LOGOUTS;
    case 2: return UI_CALLS;
    case 3: return AGENT_CALLS;
    case 5: return CLASS_CHANGES;
    case 6: return LAST_CLASS_JOB;
    case 7: return REFRESHES;
    case 8: return SHOWS;
    case 9: return LAST_X;
    case 10: return LAST_VALUE;
    case 11: return LAST_AGENT;
    default: return BAD_RECEIVERS;
  }
}
