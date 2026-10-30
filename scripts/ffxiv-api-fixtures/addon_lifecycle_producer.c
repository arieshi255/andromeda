/* Independent native addon objects/callees, including a truly invalidating finalizer. */
#include <windows.h>
#include <stdint.h>
#include <string.h>
static uint8_t *OBJECTS[3];
static uintptr_t TABLES[2][200];
static uint8_t *MANAGER;
static uint32_t TOTAL[3],BAD,ORIGINAL_VARIANT[3],LAST_VALUE[3],LAST_EVENT[3];
static uint16_t PUBLISHED_COUNT;
static uint32_t MOUSE_DOWN,MOUSE_UP,MOUSE_CLICK;
extern int addon_initialization_reset(void);
extern uintptr_t addon_initialization_target(void);
extern void addon_initialization_run(void *);
static unsigned index_of(void *self) {for(unsigned i=0;i<3;i++) if(self==OBJECTS[i]) return i;BAD++;return 0;}
static unsigned record(void *self,unsigned variant) {unsigned id=index_of(self);TOTAL[id]++;ORIGINAL_VARIANT[id]=variant;return id;}
static __attribute__((noinline)) void no_op(void *self) {record(self,0);}
static __attribute__((noinline)) void no_op_override(void *self) {record(self,1);}
static __attribute__((noinline)) void setup(void *self,uint32_t count,void *values) {unsigned id=record(self,0);if(count!=2 || !values) {BAD++;return;}memcpy(&LAST_VALUE[id],(uint8_t *)values+8,4);uint32_t updated=888;memcpy((uint8_t *)values+8,&updated,4);}
static __attribute__((noinline)) uint8_t refresh(void *self,uint32_t count,void *values) {setup(self,count,values);return 1;}
static __attribute__((noinline)) void update(void *self,float delta) {record(self,0);if(delta!=1.25f) BAD++;}
static __attribute__((noinline)) void requested(void *self,void **numbers,void **strings) {record(self,0);if(!numbers || !strings || !*numbers || !*strings) BAD++;}
static __attribute__((noinline)) void receive(void *self,uint8_t type,int32_t param,void *event,void *data) {
  unsigned id=record(self,0);
  if(param==42 && event && data && (type==3 || type==4 || type==9)) {
    if(type==3) MOUSE_DOWN++;else if(type==4) MOUSE_UP++;else MOUSE_CLICK++;
    *(uint8_t *)data=type;return;
  }
  if(type!=0x81 || param!=-123 || !event || !data) {BAD++;return;}LAST_EVENT[id]=*(uint8_t *)event;*(uint8_t *)data=0x33;
}
static __attribute__((noinline)) uint8_t open_addon(void *self,uint32_t depth) {record(self,0);if(depth!=0xaabbccddu) BAD++;return 1;}
static __attribute__((noinline)) uint8_t close_addon(void *self,uint8_t fire) {record(self,0);if(fire!=1) BAD++;return 1;}
static __attribute__((noinline)) void show(void *self,uint8_t silence,uint32_t flags) {record(self,0);if(silence!=1 || flags!=0xaabbccddu) BAD++;}
static __attribute__((noinline)) void hide(void *self,uint8_t unknown,uint8_t callback,uint32_t flags) {record(self,0);if(unknown!=0 || callback!=1 || flags!=0xaabbccddu) BAD++;}
static __attribute__((noinline)) void focus_change(void *self,uint8_t focused) {record(self,0);if(focused!=1) BAD++;}
static __attribute__((noinline)) uint32_t derived(void *self) {(void)self;return 150150;}
static __attribute__((noinline)) void finalize(void *self) {
  unsigned id=record(self,0);uintptr_t zero=0;memcpy(MANAGER+26880+8+id*8,&zero,8);
  DWORD old;if(!VirtualProtect(self,4096,PAGE_NOACCESS,&old)) BAD++;
}
static void initialize(unsigned id) {
  DWORD old;if(!VirtualProtect(OBJECTS[id],4096,PAGE_READWRITE,&old)) {BAD++;return;}
  memset(OBJECTS[id],0,4096);uintptr_t table=(uintptr_t)TABLES[id?1:0];memcpy(OBJECTS[id],&table,8);
  const char *name=id==0?"AddonA":id==1?"AddonB":"AddonC";memcpy(OBJECTS[id]+8,name,7);uint16_t native_id=(uint16_t)(100+id);memcpy(OBJECTS[id]+484,&native_id,2);
}
__declspec(dllexport) int addon_fixture_reset(void *manager,void *legacy_addons) {
  MANAGER=manager;BAD=0;memset(TOTAL,0,sizeof(TOTAL));
  MOUSE_DOWN=MOUSE_UP=MOUSE_CLICK=0;
  if(!addon_initialization_reset()) return 0;
  for(unsigned v=0;v<2;v++) {
    for(unsigned slot=0;slot<200;slot++) TABLES[v][slot]=(uintptr_t)(v?&no_op_override:&no_op);
    TABLES[v][2]=(uintptr_t)&receive;TABLES[v][3]=(uintptr_t)&open_addon;TABLES[v][4]=(uintptr_t)&close_addon;TABLES[v][5]=(uintptr_t)&show;TABLES[v][6]=(uintptr_t)&hide;
    TABLES[v][42]=(uintptr_t)&finalize;TABLES[v][43]=(uintptr_t)&update;TABLES[v][49]=(uintptr_t)&setup;TABLES[v][51]=(uintptr_t)&refresh;TABLES[v][52]=(uintptr_t)&requested;TABLES[v][59]=(uintptr_t)&focus_change;TABLES[v][150]=(uintptr_t)&derived;
    TABLES[v][41]=addon_initialization_target();
  }
  for(unsigned i=0;i<3;i++) {OBJECTS[i]=VirtualAlloc(NULL,4096,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE);if(!OBJECTS[i]) return 0;initialize(i);}
  for(unsigned i=0;i<2;i++) {uintptr_t object=(uintptr_t)OBJECTS[i];memcpy(MANAGER+26880+8+i*8,&object,8);}
  PUBLISHED_COUNT=2;memcpy(MANAGER+26880+2056,&PUBLISHED_COUNT,2);
  /* Existing manager-route fixture objects need a genuine vtable too. They
   * remain outside this list and are enrolled by the real refresh entry. */
  uintptr_t legacy=(uintptr_t)TABLES[0];memcpy(legacy_addons,&legacy,8);memcpy((uint8_t *)legacy_addons+568,&legacy,8);return 1;
}
__declspec(dllexport) void *addon_fixture_object(uint32_t id) {return id<3?OBJECTS[id]:NULL;}
__declspec(dllexport) uint32_t addon_fixture_counter(uint32_t id,uint32_t kind) {return kind==0?TOTAL[id]:kind==1?ORIGINAL_VARIANT[id]:kind==2?LAST_VALUE[id]:LAST_EVENT[id];}
__declspec(dllexport) uint32_t addon_fixture_errors(void) {return BAD;}
__declspec(dllexport) uint32_t addon_fixture_mouse(uint32_t id) {
  void *self=OBJECTS[id];uint8_t event[64]={0},data[64]={0};const uint8_t types[3]={3,4,9};
  uint32_t before[3]={MOUSE_DOWN,MOUSE_UP,MOUSE_CLICK};
  for(unsigned i=0;i<3;i++) {uintptr_t table;memcpy(&table,self,8);((void (*)(void *,uint8_t,int32_t,void *,void *))((uintptr_t *)table)[2])(self,types[i],42,event,data);if(data[0]!=types[i]) return 0;}
  return MOUSE_DOWN==before[0]+1 && MOUSE_UP==before[1]+1 && MOUSE_CLICK==before[2]+1;
}
__declspec(dllexport) void *addon_fixture_split_receiver(uint32_t id) {
  uint8_t *pages=VirtualAlloc(NULL,8192,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE);if(!pages) return NULL;
  uint8_t *object=pages+4096-8;memcpy(object,OBJECTS[id],568);OBJECTS[id]=object;uintptr_t pointer=(uintptr_t)object;memcpy(MANAGER+26880+8+id*8,&pointer,8);return object;
}
__declspec(dllexport) int addon_fixture_guard_metadata(uint32_t id,uint32_t guard) {
  DWORD old;return VirtualProtect(OBJECTS[id]+8,4096,guard?PAGE_NOACCESS:PAGE_READWRITE,&old)!=0;
}
__declspec(dllexport) void addon_fixture_initialize(uint32_t id) {
  uint8_t *object=VirtualAlloc(NULL,4096,MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE);if(!object) {BAD++;return;}
  OBJECTS[id]=object;initialize(id);addon_initialization_run(object);
  uintptr_t address=(uintptr_t)object;memcpy(MANAGER+26880+8+id*8,&address,8);if(id==2) PUBLISHED_COUNT=3;memcpy(MANAGER+26880+2056,&PUBLISHED_COUNT,2);
}
__declspec(dllexport) void addon_fixture_invalid_initialization(uint32_t id) {
  initialize(id);uintptr_t invalid[200];memcpy(invalid,TABLES[id?1:0],sizeof(invalid));invalid[43]=0;uintptr_t pointer=(uintptr_t)invalid;memcpy(OBJECTS[id],&pointer,8);
  addon_initialization_run(OBJECTS[id]);pointer=(uintptr_t)TABLES[id?1:0];memcpy(OBJECTS[id],&pointer,8);
}
__declspec(dllexport) int addon_fixture_is_object(void *object) {for(unsigned i=0;i<3;i++) if(object==OBJECTS[i]) return 1;return 0;}
__declspec(dllexport) uint8_t addon_fixture_manager_refresh(void *object,uint32_t count,void *values) {uintptr_t table;memcpy(&table,object,8);return ((uint8_t (*)(void *,uint32_t,void *))((uintptr_t *)table)[51])(object,count,values);}
__declspec(dllexport) void addon_fixture_restore(uint32_t id) {initialize(id);uintptr_t object=(uintptr_t)OBJECTS[id];memcpy(MANAGER+26880+8+id*8,&object,8);if(id==2) PUBLISHED_COUNT=3;memcpy(MANAGER+26880+2056,&PUBLISHED_COUNT,2);}
__declspec(dllexport) uint32_t addon_fixture_run(uint32_t id,uint32_t op) {
  void *object=OBJECTS[id];uintptr_t table;memcpy(&table,object,8);uintptr_t *v=(uintptr_t *)table;
  _Alignas(8) uint64_t values[4]={0,5,0,6},number=7,string=8;void *numbers[1]={&number},*strings[1]={&string};uint8_t event[64]={0x11},data[64]={0x11};
  switch(op) {
    case 0:((void (*)(void *,uint32_t,void *))v[49])(object,2,values);break;
    case 1:((void (*)(void *,float))v[43])(object,1.25f);break;
    case 2:((void (*)(void *))v[44])(object);break;
    case 3:((void (*)(void *))v[42])(object);break;
    case 4:((void (*)(void *,void **,void **))v[52])(object,numbers,strings);break;
    case 5:return ((uint8_t (*)(void *,uint32_t,void *))v[51])(object,2,values);
    case 6:((void (*)(void *,uint8_t,int32_t,void *,void *))v[2])(object,0x81,-123,event,data);break;
    case 7:return ((uint8_t (*)(void *,uint32_t))v[3])(object,0xaabbccddu);
    case 8:return ((uint8_t (*)(void *,uint8_t))v[4])(object,1);
    case 9:((void (*)(void *,uint8_t,uint32_t))v[5])(object,1,0xaabbccddu);break;
    case 10:((void (*)(void *,uint8_t,uint8_t,uint32_t))v[6])(object,0,1,0xaabbccddu);break;
    case 11:((void (*)(void *))v[20])(object);break;
    case 12:((void (*)(void *))v[62])(object);break;
    case 13:((void (*)(void *))v[63])(object);break;
    case 14:((void (*)(void *))v[37])(object);break;
    case 15:((void (*)(void *,uint8_t))v[59])(object,1);break;
    case 16:{uintptr_t manager_vt;memcpy(&manager_vt,MANAGER,8);return ((uint8_t (*)(void *,void *,uint32_t,void *))((uintptr_t *)manager_vt)[10])(MANAGER,object,2,values);}
    default:return ((uint32_t (*)(void *))v[150])(object);
  }
  return 1;
}
