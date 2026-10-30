/* Public-ABI observer of all31 addon phases and invalidating finalization. */
#include "andromeda_ffxiv_object_lifecycle.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>
_Static_assert(sizeof(AnFfxivAddonReceiveV1)==24,"receive payload");
_Static_assert(sizeof(AnFfxivAddonOpenV1)==8,"open payload");
_Static_assert(sizeof(AnFfxivAddonRequestedUpdateV1)==16,"array payload");
extern void *addon_fixture_object(uint32_t);
extern uint32_t addon_fixture_counter(uint32_t,uint32_t);
static const uint64_t OPS[16]={AN_FFXIV_ADDON_SETUP,AN_FFXIV_ADDON_UPDATE,AN_FFXIV_ADDON_DRAW,AN_FFXIV_ADDON_FINALIZE,AN_FFXIV_ADDON_REQUESTED_UPDATE,AN_FFXIV_ADDON_REFRESH,AN_FFXIV_ADDON_RECEIVE_EVENT,AN_FFXIV_ADDON_OPEN,AN_FFXIV_ADDON_CLOSE,AN_FFXIV_ADDON_SHOW,AN_FFXIV_ADDON_HIDE,AN_FFXIV_ADDON_MOVE,AN_FFXIV_ADDON_MOUSE_OVER,AN_FFXIV_ADDON_MOUSE_OUT,AN_FFXIV_ADDON_FOCUS,AN_FFXIV_ADDON_FOCUS_CHANGED};
static const uint32_t SIZES[16]={16,4,0,0,16,16,24,8,4,8,8,0,0,0,0,1};
static const AnObjectLifecycleV1 *API;
static void *CLIENT_CTX;
static AnObjectLifecycleSubscription MAIN[32],CONTROL[32],FILTERS[5];
static _Atomic uint64_t COUNTS[68];
static DWORD SUBSCRIBE_THREAD;
static uint32_t BEFORE[3][16];
static uint64_t INVOCATION[3][16];
static void error_if(int e) {if(e) atomic_fetch_add(&COUNTS[32],1);}
static AnStatus AN_CALL callback(void *user,const AnObjectLifecycleEventV1 *e) {
  unsigned encoded=(unsigned)(uintptr_t)user,op=encoded&255,control=encoded>>8,phase=e->phase==AN_OBJECT_LIFECYCLE_POST;
  if(op>=16) {error_if(1);return AN_STATUS_FAULT;}
  /* ALL also sees the separate, already-verified legacy manager fixture.
   * This consumer owns only its three addon buffers/argument expectations. */
  if(e->object_id<100 || e->object_id>102) return AN_OK;
  unsigned id=(unsigned)e->object_id-100;
  atomic_fetch_add(&COUNTS[(control?34:0)+op*2+phase],1);
  const char *name=id==0?"AddonA":id==1?"AddonB":"AddonC";
  error_if(e->operation!=OPS[op] || e->receiver!=addon_fixture_object(id) || GetCurrentThreadId()==SUBSCRIBE_THREAD || e->name_len!=6 || memcmp(e->name,name,6) || e->payload_size!=SIZES[op] || e->flags!=(AN_OBJECT_LIFECYCLE_RECEIVER_VALID|(phase?AN_OBJECT_LIFECYCLE_ORIGINAL_RETURNED:0)));
  if(!phase) {BEFORE[id][op]=addon_fixture_counter(id,0);INVOCATION[id][op]=e->invocation;}
  else error_if(addon_fixture_counter(id,0)!=BEFORE[id][op]+1 || INVOCATION[id][op]!=e->invocation || op==3);
  if(op==0 || op==5) {
    AnFfxivAddonRefreshV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.value_count!=2 || !p.values || (uintptr_t)e->payload%8);
    uint32_t value=777;if(!phase) memcpy((uint8_t *)p.values+8,&value,4);
    else {memcpy(&value,(uint8_t *)p.values+8,4);error_if(value!=888 || addon_fixture_counter(id,2)!=777 || p.result!=(op==5?1:0));}
  } else if(op==1) {AnFfxivAddonUpdateV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.delta!=1.25f || (uintptr_t)e->payload%4);}
  else if(op==4) {AnFfxivAddonRequestedUpdateV1 p;memcpy(&p,e->payload,sizeof(p));error_if(!p.number_arrays || !p.string_arrays || (uintptr_t)e->payload%8);}
  else if(op==6) {
    AnFfxivAddonReceiveV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.event_type!=0x81 || p.event_param!=-123 || !p.event || !p.event_data || (uintptr_t)e->payload%8);
    if(!phase) *(uint8_t *)p.event=0x22;else error_if(*(uint8_t *)p.event_data!=0x33 || addon_fixture_counter(id,3)!=0x22);
  } else if(op==7) {AnFfxivAddonOpenV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.depth_layer!=0xaabbccddu || p.result!=(phase?1:0));}
  else if(op==8) {AnFfxivAddonCloseV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.fire_callback!=1 || p.result!=(phase?1:0));}
  else if(op==9) {AnFfxivAddonShowV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.silence!=1 || p.unset_flags!=0xaabbccddu);}
  else if(op==10) {AnFfxivAddonHideV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.unknown || p.call_hide_callback!=1 || p.set_flags!=0xaabbccddu);}
  else if(op==15) {AnFfxivAddonFocusChangedV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.is_focused!=1);}
  return AN_OK;
}
static AnStatus AN_CALL filtered(void *user,const AnObjectLifecycleEventV1 *e) {
  unsigned kind=(unsigned)(uintptr_t)user;
  if(kind==0) {error_if(e->object_id!=100);atomic_fetch_add(&COUNTS[33],1);}
  else if(kind==1) {error_if(e->object_id!=101);atomic_fetch_add(&COUNTS[66],1);}
  else atomic_fetch_add(&COUNTS[67],1);
  return AN_OK;
}
static AnStatus set(AnObjectLifecycleSubscription *handles,unsigned control) {
  AnObjectLifecycleFilterV1 filter={{sizeof(filter),1,0},AN_OBJECT_LIFECYCLE_FILTER_ALL,0,NULL,0,0};
  for(unsigned op=0;op<16;op++) {
    AnObjectLifecycleOperationV1 description;AnStatus s=API->describe(CLIENT_CTX,OPS[op],&description,sizeof(description));
    if(s!=AN_OK || description.payload_size!=SIZES[op] || description.capabilities!=(op==3?5u:3u)) return AN_STATUS_FAULT;
    for(unsigned phase=0;phase<2;phase++) {
      if(op==3 && phase) continue;
      s=API->subscribe(CLIENT_CTX,OPS[op],phase+1,&filter,callback,(void *)(uintptr_t)(op|(control<<8)),&handles[op*2+phase],sizeof(handles[0]));if(s!=AN_OK) return s;
    }
  }
  AnObjectLifecycleSubscription unsupported;
  if(API->subscribe(CLIENT_CTX,AN_FFXIV_ADDON_FINALIZE,2,&filter,callback,NULL,&unsupported,sizeof(unsupported))!=AN_STATUS_UNSUPPORTED) return AN_STATUS_FAULT;
  return AN_OK;
}
__declspec(dllexport) AnStatus addon_lifecycle_begin(const AnObjectLifecycleV1 *api,void *context) {
  API=api;CLIENT_CTX=context;SUBSCRIBE_THREAD=GetCurrentThreadId();for(unsigned i=0;i<68;i++) atomic_store(&COUNTS[i],0);
  AnStatus s=set(MAIN,0);if(s!=AN_OK) return s;
  for(unsigned i=0;i<5;i++) {
    unsigned kind=i<2?0:i<4?1:2;
    AnObjectLifecycleFilterV1 filter={{sizeof(filter),1,0},kind==1?AN_OBJECT_LIFECYCLE_FILTER_ID:AN_OBJECT_LIFECYCLE_FILTER_NAME,kind==1?101:0,(const uint8_t *)(kind==1?NULL:kind==0?"AddonA":"addona"),kind==1?0:6,0};
    s=API->subscribe(CLIENT_CTX,AN_FFXIV_ADDON_DRAW,(i&1)+1,&filter,filtered,(void *)(uintptr_t)kind,&FILTERS[i],sizeof(FILTERS[i]));if(s!=AN_OK) return s;
  }
  return AN_OK;
}
__declspec(dllexport) AnStatus addon_lifecycle_control_begin(void) {return set(CONTROL,1);}
__declspec(dllexport) void addon_lifecycle_probe(uint64_t *out) {for(unsigned i=0;i<68;i++) out[i]=atomic_load(&COUNTS[i]);}
__declspec(dllexport) AnStatus addon_lifecycle_end(uint32_t control) {
  AnObjectLifecycleSubscription *handles=control?CONTROL:MAIN;
  for(unsigned i=0;i<(control?32u:37u);i++) {
    if(i==7) continue;
    AnObjectLifecycleSubscription h=i<32?handles[i]:FILTERS[i-32];
    AnSubscriptionStateV1 state;AnStatus s=API->unsubscribe(CLIENT_CTX,h,&state,sizeof(state));if(s!=AN_OK || state.flags!=3) return AN_STATUS_FAULT;if((s=API->release(CLIENT_CTX,h))!=AN_OK) return s;
  }
  return AN_OK;
}
