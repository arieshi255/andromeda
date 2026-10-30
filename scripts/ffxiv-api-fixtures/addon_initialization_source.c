/* Shared initialization entry and source-declaration signature, no Rust publisher. */
#include <stdint.h>
#include <string.h>
#include <limits.h>
static _Alignas(8) uintptr_t BASE_TABLE[200];
static uint8_t TABLE_SIGNATURE[24]={0x48,0x8d,0x05,0,0,0,0,0x48,0x8b,0xd9,0x48,0x89,0x01,0x33,0xed,0x48,0x8b,0x89,0,0,0,0,0x8b,0xf2};
static uint32_t INITIALIZATIONS;
static __attribute__((noinline)) void initialize(void *self) {
  INITIALIZATIONS++;
  uintptr_t table;memcpy(&table,self,8);
  _Alignas(8) uint64_t values[4]={0,5,0,6};
  ((void (*)(void *,uint32_t,void *))((uintptr_t *)table)[49])(self,2,values);
}
__declspec(dllexport) int addon_initialization_reset(void) {
  BASE_TABLE[41]=(uintptr_t)&initialize;INITIALIZATIONS=0;
  int64_t delta=(int64_t)(uintptr_t)BASE_TABLE-(int64_t)(uintptr_t)(TABLE_SIGNATURE+7);
  if(delta<INT32_MIN || delta>INT32_MAX) return 0;
  int32_t relative=(int32_t)delta;memcpy(TABLE_SIGNATURE+3,&relative,4);return 1;
}
__declspec(dllexport) uintptr_t addon_initialization_target(void) {return (uintptr_t)&initialize;}
__declspec(dllexport) uintptr_t addon_initialization_table(void) {return (uintptr_t)BASE_TABLE;}
__declspec(dllexport) const void *addon_initialization_signature(void) {return TABLE_SIGNATURE;}
__declspec(dllexport) uint32_t addon_initialization_count(void) {return INITIALIZATIONS;}
__declspec(dllexport) void addon_initialization_run(void *self) {uintptr_t table;memcpy(&table,self,8);((void (*)(void *))((uintptr_t *)table)[41])(self);}
