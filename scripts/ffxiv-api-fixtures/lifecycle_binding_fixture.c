/* Independent native ABI preflight for the actual selected emitted methods. */
#include <stdint.h>
#include <string.h>
static _Alignas(8) uint8_t AGENT[40], LISTENER[8];
static uintptr_t AGENT_VT[11], LISTENER_VT[3];
static uint64_t OBSERVED[8];
extern int addon_initialization_reset(void);
extern uintptr_t addon_initialization_target(void);
static _Alignas(8) uint8_t ADDON[568];
static uintptr_t ADDON_VT[200];
static uint32_t SETUPS;
static __attribute__((noinline)) void setup(void *self,uint32_t count,void *values) {if(self==ADDON && count==2 && values) SETUPS++;}
__declspec(dllexport) void *initialization_binding_object(void) {if(!addon_initialization_reset()) return 0;ADDON_VT[41]=addon_initialization_target();ADDON_VT[49]=(uintptr_t)&setup;uintptr_t table=(uintptr_t)ADDON_VT;memcpy(ADDON,&table,8);return ADDON;}
__declspec(dllexport) uint32_t initialization_binding_setups(void) {return SETUPS;}
static __attribute__((noinline)) void game_event(void *self,int32_t event) {OBSERVED[0]++;OBSERVED[1]=(uint32_t)event;OBSERVED[2]=(uintptr_t)self;}
static __attribute__((noinline)) void receive(void *self,uint8_t type,int32_t param,void *event,void *data) {OBSERVED[3]++;OBSERVED[4]=type;OBSERVED[5]=(uint32_t)param;OBSERVED[6]=(uintptr_t)event;OBSERVED[7]=(uintptr_t)data;if(self!=LISTENER) OBSERVED[3]+=100;}
__declspec(dllexport) void *lifecycle_binding_object(uint32_t which) {AGENT_VT[10]=(uintptr_t)&game_event;LISTENER_VT[2]=(uintptr_t)&receive;uintptr_t a=(uintptr_t)AGENT_VT,b=(uintptr_t)LISTENER_VT;memcpy(AGENT,&a,8);memcpy(LISTENER,&b,8);return which?LISTENER:AGENT;}
__declspec(dllexport) void lifecycle_binding_probe(uint64_t *out) {memcpy(out,OBSERVED,sizeof(OBSERVED));}
