#include <stddef.h>

#include "andromeda.h"

_Static_assert(sizeof(AnHeader) == 12, "AnHeader size");
_Static_assert(_Alignof(AnHeader) == 4, "AnHeader alignment");
_Static_assert(sizeof(AnStr) == 16, "AnStr size");
_Static_assert(sizeof(AnHostV1) == 40, "AnHostV1 size");
_Static_assert(offsetof(AnHostV1, session_context) == 16, "AnHostV1 context offset");
_Static_assert(sizeof(AnPluginV1) == 48, "AnPluginV1 size");
_Static_assert(offsetof(AnPluginV1, plugin_context) == 16, "AnPluginV1 context offset");
_Static_assert(sizeof(AnRuntimeV1) == 64, "AnRuntimeV1 size");
_Static_assert(sizeof(AnUiV1) == 56, "AnUiV1 size");
_Static_assert(offsetof(AnUiV1, panel) == 16, "AnUiV1 panel offset");
_Static_assert(offsetof(AnUiV1, slider_f32) == 48, "AnUiV1 slider offset");
_Static_assert(sizeof(AnMemoryRegionV1) == 48, "AnMemoryRegionV1 size");
_Static_assert(offsetof(AnMemoryRegionV1, base) == 16, "AnMemoryRegionV1 base offset");
_Static_assert(sizeof(AnModuleV1) == 88, "AnModuleV1 size");
_Static_assert(offsetof(AnModuleV1, sha256) == 56, "AnModuleV1 sha256 offset");
_Static_assert(sizeof(AnMemoryV1) == 40, "AnMemoryV1 size");
_Static_assert(offsetof(AnMemoryV1, query) == 16, "AnMemoryV1 query offset");
_Static_assert(sizeof(AnScanV1) == 40, "AnScanV1 size");
_Static_assert(offsetof(AnScanV1, scan) == 32, "AnScanV1 scan offset");

int main(void)
{
    return an_field_present(sizeof(AnHeader), 0, sizeof(AnHeader)) ? 0 : 1;
}
