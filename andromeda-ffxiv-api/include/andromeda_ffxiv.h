#ifndef ANDROMEDA_FFXIV_H
#define ANDROMEDA_FFXIV_H

#include <andromeda.h>

#ifdef __cplusplus
extern "C" {
#endif

#define AN_GAME_FFXIV_PLAYER "game.ffxiv.player"
#define AN_GAME_FFXIV_PLAYER_MAJOR UINT32_C(1)

enum {
    AN_FFXIV_PLAYER_FLAG_BEST_EFFORT = UINT32_C(1)
};

typedef struct AnFfxivPlayerSnapshotV1 {
    AnHeader header;
    uint64_t sampled_at_ns;
    uint64_t sequence;
    uint64_t module_generation;
    uint32_t entity_id;
    uint32_t health;
    uint32_t max_health;
    uint32_t mana;
    uint32_t max_mana;
    uint16_t current_world;
    uint16_t home_world;
    uint8_t class_job;
    uint8_t level;
    uint8_t reserved[2];
    uint32_t flags;
    uint32_t name_len;
    uint8_t name_utf8[64];
} AnFfxivPlayerSnapshotV1;

typedef AnStatus (AN_CALL *AnFfxivPlayerSnapshotFn)(
    void *session_context,
    AnFfxivPlayerSnapshotV1 *output,
    uint32_t out_capacity);

typedef struct AnFfxivPlayerV1 {
    AnHeader header;
    AnFfxivPlayerSnapshotFn snapshot;
} AnFfxivPlayerV1;

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* ANDROMEDA_FFXIV_H */
