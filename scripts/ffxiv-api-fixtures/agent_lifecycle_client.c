/* Independent observer for every expanded agent phase and concrete override. */
#include "andromeda_ffxiv_object_lifecycle.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>
_Static_assert(sizeof(AnFfxivAgentReceiveV1)==40,"receive layout");
_Static_assert(offsetof(AnFfxivAgentReceiveV1,result)==32,"return pointer");
_Static_assert(sizeof(AnFfxivAgentLevelChangeV1)==4,"level layout");
extern void *producer_agent(uint32_t);
extern uint32_t producer_agent_counter(uint32_t,uint32_t);
static const uint64_t OPS[8]={AN_FFXIV_AGENT_RECEIVE_EVENT,AN_FFXIV_AGENT_RECEIVE_EVENT_WITH_RESULT,AN_FFXIV_AGENT_SHOW,AN_FFXIV_AGENT_HIDE,AN_FFXIV_AGENT_UPDATE,AN_FFXIV_AGENT_LEVEL_CHANGE,AN_FFXIV_AGENT_CLASS_JOB_CHANGE,AN_FFXIV_AGENT_GAME_EVENT};
static const uint32_t SIZES[8]={40,40,0,0,4,4,1,4};
static const AnObjectLifecycleV1 *API;
static void *CLIENT_CONTEXT;
static AnObjectLifecycleSubscription MAIN[16],CONTROL[16],IDS[2];
static _Atomic uint64_t COUNTS[34];
static uint32_t BEFORE[3][8];
static uint64_t INVOCATION[3][8];
static DWORD SUBSCRIBE_THREAD;
static void error_if(int e) {if(e) atomic_fetch_add(&COUNTS[16],1);}
static AnStatus AN_CALL callback(void *user,const AnObjectLifecycleEventV1 *e) {
  unsigned encoded=(unsigned)(uintptr_t)user,op=encoded&255,control=encoded>>8;
  unsigned phase=e->phase==AN_OBJECT_LIFECYCLE_POST;
  atomic_fetch_add(&COUNTS[(control?18:0)+op*2+phase],1);
  error_if(op>=8 || e->operation!=OPS[op] || e->object_id>=3 || e->receiver!=producer_agent((uint32_t)e->object_id) ||
           GetCurrentThreadId()==SUBSCRIBE_THREAD || e->payload_size!=SIZES[op] || e->flags!=(AN_OBJECT_LIFECYCLE_RECEIVER_VALID|(phase?AN_OBJECT_LIFECYCLE_ORIGINAL_RETURNED:0)));
  error_if((op<2 && (uintptr_t)e->payload%8) || ((op==4 || op==5 || op==7) && (uintptr_t)e->payload%4));
  unsigned id=(unsigned)e->object_id;
  if(id>=3 || op>=8) return AN_STATUS_FAULT;
  uint32_t count=producer_agent_counter(id,7);
  if(!phase) {BEFORE[id][op]=count;INVOCATION[id][op]=e->invocation;}
  else error_if(count!=BEFORE[id][op]+1 || e->invocation!=INVOCATION[id][op]);
  if(op<2) {
    AnFfxivAgentReceiveV1 p;memcpy(&p,e->payload,sizeof(p));
    error_if(p.value_count!=1 || p.event_kind!=UINT64_C(0x123456789abcdef0) || !p.return_value || !p.values || p.reserved);
    if(phase) {uint32_t result;memcpy(&result,(uint8_t *)p.return_value+8,4);error_if(p.result!=p.return_value || result!=123);}
    else error_if(p.result!=NULL);
  } else if(op==4) {AnFfxivAgentUpdateV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.frame_count!=77);}
  else if(op==5) {AnFfxivAgentLevelChangeV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.class_job_id!=9 || p.level!=99 || p.reserved);}
  else if(op==6) {AnFfxivAgentClassJobChangeV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.class_job_id!=23);}
  else if(op==7) {AnFfxivAgentGameEventV1 p;memcpy(&p,e->payload,sizeof(p));error_if(p.game_event!=-77);}
  return AN_OK;
}
static AnStatus AN_CALL id_callback(void *user,const AnObjectLifecycleEventV1 *e) {
  (void)user;error_if(e->object_id!=1 || e->operation!=AN_FFXIV_AGENT_SHOW);atomic_fetch_add(&COUNTS[17],1);return AN_OK;
}
static AnStatus subscribe_set(AnObjectLifecycleSubscription *handles,unsigned control) {
  AnObjectLifecycleFilterV1 filter={{sizeof(filter),1,0},AN_OBJECT_LIFECYCLE_FILTER_ALL,0,NULL,0,0};
  for(unsigned op=0;op<8;op++) {
    AnObjectLifecycleOperationV1 description;
    AnStatus s=API->describe(CLIENT_CONTEXT,OPS[op],&description,sizeof(description));
    if(s!=AN_OK || description.payload_size!=SIZES[op] || description.capabilities!=3) return AN_STATUS_FAULT;
    for(unsigned phase=0;phase<2;phase++) {
      s=API->subscribe(CLIENT_CONTEXT,OPS[op],phase+1,&filter,callback,(void *)(uintptr_t)(op|(control<<8)),&handles[op*2+phase],sizeof(handles[0]));if(s!=AN_OK) return s;
    }
  }
  return AN_OK;
}
__declspec(dllexport) AnStatus agent_lifecycle_begin(const AnObjectLifecycleV1 *api,void *context) {
  API=api;CLIENT_CONTEXT=context;SUBSCRIBE_THREAD=GetCurrentThreadId();for(unsigned i=0;i<34;i++) atomic_store(&COUNTS[i],0);
  AnStatus s=subscribe_set(MAIN,0);if(s!=AN_OK) return s;
  AnObjectLifecycleFilterV1 filter={{sizeof(filter),1,0},AN_OBJECT_LIFECYCLE_FILTER_ID,1,NULL,0,0};
  for(unsigned i=0;i<2;i++) {s=API->subscribe(CLIENT_CONTEXT,AN_FFXIV_AGENT_SHOW,i+1,&filter,id_callback,NULL,&IDS[i],sizeof(IDS[i]));if(s!=AN_OK) return s;}
  return AN_OK;
}
__declspec(dllexport) AnStatus agent_lifecycle_control_begin(void) {return subscribe_set(CONTROL,1);}
__declspec(dllexport) void agent_lifecycle_probe(uint64_t *out) {for(unsigned i=0;i<34;i++) out[i]=atomic_load(&COUNTS[i]);}
static AnStatus end_set(AnObjectLifecycleSubscription *handles,unsigned count) {
  for(unsigned i=0;i<count;i++) {AnSubscriptionStateV1 state;AnStatus s=API->unsubscribe(CLIENT_CONTEXT,handles[i],&state,sizeof(state));if(s!=AN_OK || state.flags!=3) return AN_STATUS_FAULT;if((s=API->release(CLIENT_CONTEXT,handles[i]))!=AN_OK) return s;}return AN_OK;
}
__declspec(dllexport) AnStatus agent_lifecycle_end(uint32_t control) {
  if(control) return end_set(CONTROL,16);
  AnStatus s=end_set(MAIN,16);return s==AN_OK?end_set(IDS,2):s;
}
