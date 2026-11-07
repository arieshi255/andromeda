/* Independent Win64 fixture for generated party views and lookup wrappers.
 * Native evidence: 0x1409DB050/A0/150/190, 0x140CC57F0, 0x1409DB770.
 * This describes recovered storage, not a complete native class definition. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>

typedef struct {
  uint8_t flags;
  uint8_t unknown01[15];
  float x, y, z;
  uint8_t unknown1c[4];
  uint32_t entity, parent;
  uint64_t content;
  uint8_t name[64];
  uint8_t sex, job, role, level;
  uint32_t hp, max_hp;
  uint16_t mp, max_mp, tp, territory;
  uint8_t kind, buddy;
  uint8_t unknown86[0x182];
  uint32_t character_index, pet;
  uint8_t unknown210[16];
} Member;

typedef struct {
  Member members[8];
  Member alliance[16];
  uint8_t unknown3300[8];
  uint64_t party_id, channel;
  int32_t leader;
  uint8_t count, unknown331d, is_alliance, unknown331f;
} Party;

#define OFFSET(type, field, offset) _Static_assert(offsetof(type, field) == offset, #field)
_Static_assert(sizeof(Member) == 0x220, "member stride");
_Static_assert(sizeof(Party) == 0x3320, "party prefix");
OFFSET(Member, flags, 0);
OFFSET(Member, x, 0x10);
OFFSET(Member, y, 0x14);
OFFSET(Member, z, 0x18);
OFFSET(Member, entity, 0x20);
OFFSET(Member, parent, 0x24);
OFFSET(Member, content, 0x28);
OFFSET(Member, name, 0x30);
OFFSET(Member, sex, 0x70);
OFFSET(Member, job, 0x71);
OFFSET(Member, role, 0x72);
OFFSET(Member, level, 0x73);
OFFSET(Member, hp, 0x74);
OFFSET(Member, max_hp, 0x78);
OFFSET(Member, mp, 0x7c);
OFFSET(Member, max_mp, 0x7e);
OFFSET(Member, tp, 0x80);
OFFSET(Member, territory, 0x82);
OFFSET(Member, kind, 0x84);
OFFSET(Member, buddy, 0x85);
OFFSET(Member, character_index, 0x208);
OFFSET(Member, pet, 0x20c);
OFFSET(Party, alliance, 0x1100);
OFFSET(Party, party_id, 0x3308);
OFFSET(Party, channel, 0x3310);
OFFSET(Party, leader, 0x3318);
OFFSET(Party, count, 0x331c);
OFFSET(Party, is_alliance, 0x331e);

static _Alignas(16) Party party;
static uint64_t calls[4], last_argument;
static uintptr_t last_receiver;

void party_fixture_reset(void) {
  memset(&party, 0xa5, sizeof(party));
  memset(calls, 0, sizeof(calls));
  last_receiver = 0;
  last_argument = 0;
  for (unsigned i = 0; i < 24; ++i) {
    Member *m = i < 8 ? &party.members[i] : &party.alliance[i - 8];
    m->flags = i == 7 ? 0 : 0xad;
    m->x = (float)i + 0.25f;
    m->y = -(float)i - 0.5f;
    m->z = (float)i + 0.75f;
    m->entity = i == 3 ? UINT32_C(0xe0000000) : UINT32_C(0x80000000) + i;
    m->parent = UINT32_C(0x91000000) + i;
    m->content = i == 2 ? 0 : ((uint64_t)(i + 1) << 32) | UINT64_C(0x89abcdef);
    memset(m->name, 'A' + i, 63);
    m->name[63] = 0;
    m->sex = 1;
    m->job = (uint8_t)(19 + i);
    m->role = (uint8_t)(i % 3);
    m->level = (uint8_t)(60 - i);
    m->hp = UINT32_C(0x12345678) + i;
    m->max_hp = UINT32_C(0x87654321) + i;
    m->mp = (uint16_t)(0x8123 + i);
    m->max_mp = (uint16_t)(0xfedc - i);
    m->tp = (uint16_t)(1000 - i);
    m->territory = (uint16_t)(418 + i);
    m->kind = 1;
    m->buddy = (uint8_t)i;
    m->character_index = 99 - i;
    m->pet = UINT32_C(0x92000000) + i;
  }
  party.party_id = UINT64_C(0xfedcba9876543210);
  party.channel = UINT64_C(0x123456789abcdef0);
  party.leader = 7;
  party.count = 8;
  party.is_alliance = 0;
}

void *party_fixture_object(void) { return &party; }
uint64_t party_fixture_calls(unsigned which) { return calls[which]; }
uintptr_t party_fixture_receiver(void) { return last_receiver; }
uint64_t party_fixture_argument(void) { return last_argument; }

/* Model the count-shrink path: inactive identity/name storage is retained. */
void party_fixture_shrink(void) {
  for (unsigned i = 4; i < party.count; ++i) party.members[i].flags &= (uint8_t)~1u;
  party.count = 4;
}

void party_fixture_empty(void) { party.count = 0; }

static void record(unsigned which, Party *receiver, uint64_t argument) {
  ++calls[which];
  last_receiver = (uintptr_t)receiver;
  last_argument = argument;
}

Member *party_fixture_index(Party *receiver, int32_t index) {
  record(0, receiver, (uint32_t)index);
  if (index < 0 || index >= receiver->count) return NULL;
  return &receiver->members[index];
}

Member *party_fixture_entity(Party *receiver, uint32_t entity) {
  record(1, receiver, entity);
  if (entity == UINT32_C(0xe0000000)) return NULL;
  for (unsigned i = 0; i < receiver->count; ++i)
    if (receiver->members[i].entity == entity) return &receiver->members[i];
  return NULL;
}

Member *party_fixture_content(Party *receiver, uint64_t content) {
  record(2, receiver, content);
  for (unsigned i = 0; i < receiver->count; ++i)
    if (receiver->members[i].content == content) return &receiver->members[i];
  return NULL;
}

Member *party_fixture_alliance(Party *receiver, int32_t index) {
  record(3, receiver, (uint32_t)index);
  if ((uint32_t)index >= 16) return NULL;
  return &receiver->alliance[index];
}
