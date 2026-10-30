/* An active public-ABI observer before first Tick and between discovery ticks. */
#include "andromeda_ffxiv_object_lifecycle.h"
#include <string.h>
extern void *addon_fixture_object(uint32_t);
extern uint32_t addon_fixture_counter(uint32_t,uint32_t);
static const AnObjectLifecycleV1 *API;
static void *CLIENT_CTX;
static AnObjectLifecycleSubscription HANDLES[2];
static uint64_t COUNTS[4],INVOCATION;
static uint32_t BEFORE;
static AnStatus AN_CALL setup(void *user,const AnObjectLifecycleEventV1 *e) {
  (void)user;
  if(e->object_id<100 || e->object_id>102) return AN_OK;
  unsigned id=(unsigned)e->object_id-100;unsigned post=e->phase==AN_OBJECT_LIFECYCLE_POST;COUNTS[post]++;
  const char *name=id==0?"AddonA":id==1?"AddonB":"AddonC";
  if(e->operation!=AN_FFXIV_ADDON_SETUP || e->receiver!=addon_fixture_object(id) || e->payload_size!=16 || e->name_len!=6 || memcmp(e->name,name,6) || e->flags!=(post?3u:1u)) COUNTS[2]++;
  AnFfxivAddonRefreshV1 p;memcpy(&p,e->payload,sizeof(p));uint32_t value=0;memcpy(&value,(uint8_t *)p.values+8,4);
  if(p.value_count!=2 || p.result) COUNTS[2]++;
  if(!post) {INVOCATION=e->invocation;BEFORE=addon_fixture_counter(id,0);if(value!=5) COUNTS[2]++;value=777;memcpy((uint8_t *)p.values+8,&value,4);}
  else if(INVOCATION!=e->invocation || addon_fixture_counter(id,0)!=BEFORE+1 || value!=888 || addon_fixture_counter(id,2)!=777) COUNTS[2]++;
  COUNTS[3]=id;return AN_OK;
}
__declspec(dllexport) AnStatus addon_initialization_client_begin(const AnObjectLifecycleV1 *api,void *context) {
  API=api;CLIENT_CTX=context;memset(COUNTS,0,sizeof(COUNTS));
  AnObjectLifecycleFilterV1 filter={{sizeof(filter),1,0},AN_OBJECT_LIFECYCLE_FILTER_ALL,0,0,0,0};
  for(unsigned p=0;p<2;p++) {AnStatus s=API->subscribe(CLIENT_CTX,AN_FFXIV_ADDON_SETUP,p+1,&filter,setup,0,&HANDLES[p],sizeof(HANDLES[p]));if(s!=AN_OK) return s;}return AN_OK;
}
__declspec(dllexport) void addon_initialization_client_probe(uint64_t *out) {memcpy(out,COUNTS,sizeof(COUNTS));}
__declspec(dllexport) AnStatus addon_initialization_client_end(void) {
  for(unsigned p=0;p<2;p++) {AnSubscriptionStateV1 state;AnStatus s=API->unsubscribe(CLIENT_CTX,HANDLES[p],&state,sizeof(state));if(s!=AN_OK || state.flags!=3) return AN_STATUS_FAULT;s=API->release(CLIENT_CTX,HANDLES[p]);if(s!=AN_OK) return s;}return AN_OK;
}
