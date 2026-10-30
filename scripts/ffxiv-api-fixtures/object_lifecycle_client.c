/* Independent table consumer reads/writes actual native objects in scope. */
#include "andromeda_ffxiv_object_lifecycle.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>
_Static_assert(sizeof(AnObjectLifecycleSubscription)==32,"handle");
_Static_assert(sizeof(AnObjectLifecycleOperationV1)==32,"operation");
_Static_assert(sizeof(AnObjectLifecycleFilterV1)==40,"filter");
_Static_assert(sizeof(AnObjectLifecycleEventV1)==80,"event");
_Static_assert(sizeof(AnObjectLifecycleV1)==56,"table");
_Static_assert(offsetof(AnObjectLifecycleEventV1,payload)==64,"payload");
_Static_assert(sizeof(AnFfxivAddonRefreshV1)==16,"refresh schema");
extern uint32_t producer_counter(uint32_t);
extern void *producer_lifecycle_object(uint32_t);
extern void *producer_agent(uint32_t);
static const AnObjectLifecycleV1 *API;
static void *CONTEXTS[2];
static AnObjectLifecycleSubscription HANDLES[8];
static _Atomic uint64_t COUNTS[8];
static _Atomic uint32_t FAIL;
static DWORD BIND_THREAD;
static uint32_t BEFORE_REFRESH, BEFORE_SHOW;
static uint64_t REFRESH_INVOCATION, SHOW_INVOCATION;
static void error_if(int error) {if(error) atomic_fetch_add(&COUNTS[7],1);}
static AnStatus AN_CALL callback(void *user,const AnObjectLifecycleEventV1 *event) {
  unsigned kind=(unsigned)(uintptr_t)user;atomic_fetch_add(&COUNTS[kind],1);
  error_if(event->header.struct_size!=80 || event->header.major!=1 || event->reserved ||
           GetCurrentThreadId()==BIND_THREAD || !event->invocation || !(event->flags & AN_OBJECT_LIFECYCLE_RECEIVER_VALID));
  /* Reenter describe to expose any lock incorrectly held across plugin code. */
  AnObjectLifecycleOperationV1 op;
  error_if(API->describe(CONTEXTS[kind==4 || kind==5 ? 1:0],event->operation,&op,sizeof(op))!=AN_OK);
  if (kind==0 || kind==1) {
    error_if(event->operation!=AN_FFXIV_ADDON_REFRESH || event->receiver!=producer_lifecycle_object(0) ||
             event->object_id!=7 || event->name_len!=6 || memcmp(event->name,"Window",6) || event->payload_size!=16);
    AnFfxivAddonRefreshV1 args;memcpy(&args,event->payload,sizeof(args));
    error_if(args.value_count!=1 || !args.values);
    if (kind==0) {
      BEFORE_REFRESH=producer_counter(7);REFRESH_INVOCATION=event->invocation;
      uint16_t x=123;memcpy((uint8_t *)event->receiver+468,&x,2);
      uint32_t value=77;memcpy((uint8_t *)args.values+8,&value,4);
      error_if(event->phase!=AN_OBJECT_LIFECYCLE_PRE || event->flags!=AN_OBJECT_LIFECYCLE_RECEIVER_VALID);
    } else {
      uint32_t value;memcpy(&value,(uint8_t *)args.values+8,4);
      error_if(event->phase!=AN_OBJECT_LIFECYCLE_POST || event->flags!=(AN_OBJECT_LIFECYCLE_RECEIVER_VALID|AN_OBJECT_LIFECYCLE_ORIGINAL_RETURNED) ||
               args.result!=1 || value!=88 || REFRESH_INVOCATION!=event->invocation || producer_counter(7)!=BEFORE_REFRESH+1);
    }
  } else if (kind==2 || kind==3) {
    error_if(event->operation!=AN_FFXIV_AGENT_SHOW || event->receiver!=producer_lifecycle_object(1) || event->object_id!=0 || event->name_len || event->payload_size || event->payload);
    if (kind==2) {
      BEFORE_SHOW=producer_counter(8);SHOW_INVOCATION=event->invocation;
      uint32_t id=41;memcpy((uint8_t *)event->receiver+32,&id,4);
    } else {
      uint32_t id;memcpy(&id,(uint8_t *)event->receiver+32,4);
      error_if(id!=42 || SHOW_INVOCATION!=event->invocation || producer_counter(8)!=BEFORE_SHOW+1 || !(event->flags&AN_OBJECT_LIFECYCLE_ORIGINAL_RETURNED));
    }
  } else if (kind==5) {
    /* A shared Show implementation must report the actual current receiver ID. */
    error_if(event->object_id>=3 || event->receiver!=producer_agent((uint32_t)event->object_id));
  }
  return kind==0 && atomic_load(&FAIL) ? AN_STATUS_FAULT : AN_OK;
}
static AnStatus sub(unsigned slot,uint64_t operation,uint32_t phase,uint32_t kind,uint64_t id,const char *name,unsigned counter,unsigned session) {
  AnObjectLifecycleFilterV1 filter={{sizeof(filter),1,0},kind,id,(const uint8_t *)name,name?(uint32_t)strlen(name):0,0};
  return API->subscribe(CONTEXTS[session],operation,phase,&filter,callback,(void *)(uintptr_t)counter,&HANDLES[slot],sizeof(HANDLES[slot]));
}
__declspec(dllexport) AnStatus object_lifecycle_client_begin(const AnObjectLifecycleV1 *api,void *first,void *second) {
  API=api;CONTEXTS[0]=first;CONTEXTS[1]=second;BIND_THREAD=GetCurrentThreadId();atomic_store(&FAIL,0);
  for(unsigned i=0;i<8;i++) atomic_store(&COUNTS[i],0);
  AnStatus s;
  /* Healthy all filters are registered first, before any faulty specific one. */
  if((s=sub(0,AN_FFXIV_ADDON_REFRESH,1,0,0,NULL,4,1))!=AN_OK) return s;
  if((s=sub(1,AN_FFXIV_AGENT_SHOW,1,0,0,NULL,5,1))!=AN_OK) return s;
  char copied_name[]="Window";
  if((s=sub(2,AN_FFXIV_ADDON_REFRESH,1,2,0,copied_name,0,0))!=AN_OK) return s;
  memset(copied_name,'x',6); /* No borrowed filter buffer may survive subscribe. */
  if((s=sub(3,AN_FFXIV_ADDON_REFRESH,2,1,7,NULL,1,0))!=AN_OK) return s;
  if((s=sub(4,AN_FFXIV_AGENT_SHOW,1,1,0,NULL,2,0))!=AN_OK) return s;
  if((s=sub(5,AN_FFXIV_AGENT_SHOW,2,1,0,NULL,3,0))!=AN_OK) return s;
  if((s=sub(6,AN_FFXIV_ADDON_REFRESH,1,2,0,"window",6,0))!=AN_OK) return s;
  return sub(7,AN_FFXIV_AGENT_SHOW,1,1,99,NULL,6,0);
}
__declspec(dllexport) void object_lifecycle_client_probe(uint64_t *out) {for(unsigned i=0;i<8;i++) out[i]=atomic_load(&COUNTS[i]);}
__declspec(dllexport) void object_lifecycle_client_fail(void) {atomic_store(&FAIL,1);}
__declspec(dllexport) AnStatus object_lifecycle_client_end(uint32_t session) {
  for(unsigned i=session?0:2;i<(session?2:8);i++) {
    AnSubscriptionStateV1 state;AnStatus s=API->unsubscribe(CONTEXTS[session],HANDLES[i],&state,sizeof(state));
    if(s!=AN_OK || state.flags!=(AN_SUBSCRIPTION_CLOSED|AN_SUBSCRIPTION_QUIESCENT)) return AN_STATUS_FAULT;
    if((s=API->release(CONTEXTS[session],HANDLES[i]))!=AN_OK) return s;
  }
  return AN_OK;
}
