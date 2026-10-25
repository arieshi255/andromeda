#include <cstddef>

#include "andromeda.h"

static_assert(sizeof(AnHeader) == 12, "AnHeader size");
static_assert(sizeof(AnHostV1) == 40, "AnHostV1 size");
static_assert(sizeof(AnPluginV1) == 48, "AnPluginV1 size");
static_assert(offsetof(AnUiV1, panel) == 16, "AnUiV1 panel offset");

int main()
{
    return an_field_present(sizeof(AnHeader), 0, sizeof(AnHeader)) ? 0 : 1;
}
