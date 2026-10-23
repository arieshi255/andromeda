#include <cstddef>

#include "andromeda.h"
#include "andromeda_ffxiv.h"

static_assert(sizeof(AnHeader) == 12, "AnHeader size");
static_assert(sizeof(AnHostV1) == 40, "AnHostV1 size");
static_assert(sizeof(AnPluginV1) == 48, "AnPluginV1 size");
static_assert(offsetof(AnUiV1, panel) == 16, "AnUiV1 panel offset");
static_assert(sizeof(AnFfxivPlayerSnapshotV1) == 144, "AnFfxivPlayerSnapshotV1 size");
static_assert(sizeof(AnFfxivPlayerV1) == 24, "AnFfxivPlayerV1 size");
static_assert(AN_GAME_FFXIV_PLAYER_MAJOR == 1, "FFXIV interface major");

int main()
{
    return an_field_present(sizeof(AnHeader), 0, sizeof(AnHeader)) ? 0 : 1;
}
