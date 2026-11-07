#include <stddef.h>
#include <stdio.h>

/* This same probe is compiled as C11 and C++17. */
#ifdef __cplusplus
#define _Static_assert static_assert
#define _Alignof alignof
#endif

#ifndef AN_PROBE_EXPECT_UI_SIZE
#define AN_PROBE_EXPECT_UI_SIZE 72
#endif
#ifndef AN_PROBE_EXPECT_INPUT_OFFSET
#define AN_PROBE_EXPECT_INPUT_OFFSET 64
#endif

#include "andromeda.h"
#include "andromeda_lifecycle.h"

_Static_assert(sizeof(AnHeader) == 12, "AnHeader size");
_Static_assert(_Alignof(AnHeader) == 4, "AnHeader alignment");
_Static_assert(sizeof(AnStr) == 16, "AnStr size");
_Static_assert(sizeof(AnHostV1) == 40, "AnHostV1 size");
_Static_assert(offsetof(AnHostV1, session_context) == 16, "AnHostV1 context offset");
_Static_assert(sizeof(AnPluginV1) == 48, "AnPluginV1 size");
_Static_assert(offsetof(AnPluginV1, plugin_context) == 16, "AnPluginV1 context offset");
_Static_assert(sizeof(AnRuntimeV1) == 64, "AnRuntimeV1 size");
_Static_assert(sizeof(AnUiV1) == AN_PROBE_EXPECT_UI_SIZE, "AnUiV1 size");
_Static_assert(offsetof(AnUiV1, panel) == 16, "AnUiV1 panel offset");
_Static_assert(offsetof(AnUiV1, slider_f32) == 48, "AnUiV1 slider offset");
_Static_assert(offsetof(AnUiV1, panel_ex) == 56, "AnUiV1 panel_ex offset");
_Static_assert(offsetof(AnUiV1, input_text) == AN_PROBE_EXPECT_INPUT_OFFSET, "AnUiV1 input_text offset");
_Static_assert(sizeof(AnMemoryRegionV1) == 48, "AnMemoryRegionV1 size");
_Static_assert(offsetof(AnMemoryRegionV1, base) == 16, "AnMemoryRegionV1 base offset");
_Static_assert(sizeof(AnModuleV1) == 88, "AnModuleV1 size");
_Static_assert(offsetof(AnModuleV1, sha256) == 56, "AnModuleV1 sha256 offset");
_Static_assert(sizeof(AnMemoryV1) == 40, "AnMemoryV1 size");
_Static_assert(offsetof(AnMemoryV1, query) == 16, "AnMemoryV1 query offset");
_Static_assert(sizeof(AnScanV1) == 40, "AnScanV1 size");
_Static_assert(offsetof(AnScanV1, scan) == 32, "AnScanV1 scan offset");

_Static_assert(sizeof(AnSubscription) == 16, "AnSubscription size");
_Static_assert(_Alignof(AnSubscription) == 8, "AnSubscription alignment");
_Static_assert(offsetof(AnSubscription, session_generation) == 0, "AnSubscription session offset");
_Static_assert(offsetof(AnSubscription, slot) == 8, "AnSubscription slot offset");
_Static_assert(offsetof(AnSubscription, generation) == 12, "AnSubscription generation offset");
_Static_assert(sizeof(AnLifecycleStateV1) == 56, "AnLifecycleStateV1 size");
_Static_assert(_Alignof(AnLifecycleStateV1) == 8, "AnLifecycleStateV1 alignment");
_Static_assert(offsetof(AnLifecycleStateV1, header) == 0, "AnLifecycleStateV1 header offset");
_Static_assert(offsetof(AnLifecycleStateV1, reserved) == 12, "AnLifecycleStateV1 reserved offset");
_Static_assert(offsetof(AnLifecycleStateV1, runtime_generation) == 16, "AnLifecycleStateV1 runtime offset");
_Static_assert(offsetof(AnLifecycleStateV1, session_generation) == 24, "AnLifecycleStateV1 session offset");
_Static_assert(offsetof(AnLifecycleStateV1, sequence) == 32, "AnLifecycleStateV1 sequence offset");
_Static_assert(offsetof(AnLifecycleStateV1, readiness_bits) == 40, "AnLifecycleStateV1 readiness offset");
_Static_assert(offsetof(AnLifecycleStateV1, capability_revision) == 48, "AnLifecycleStateV1 capability offset");
_Static_assert(sizeof(AnSubscriptionStateV1) == 16, "AnSubscriptionStateV1 size");
_Static_assert(_Alignof(AnSubscriptionStateV1) == 4, "AnSubscriptionStateV1 alignment");
_Static_assert(offsetof(AnSubscriptionStateV1, header) == 0, "AnSubscriptionStateV1 header offset");
_Static_assert(offsetof(AnSubscriptionStateV1, flags) == 12, "AnSubscriptionStateV1 flags offset");
_Static_assert(sizeof(AnLifecycleV1) == 56, "AnLifecycleV1 size");
_Static_assert(_Alignof(AnLifecycleV1) == 8, "AnLifecycleV1 alignment");
_Static_assert(offsetof(AnLifecycleV1, header) == 0, "AnLifecycleV1 header offset");
_Static_assert(offsetof(AnLifecycleV1, snapshot) == 16, "AnLifecycleV1 snapshot offset");
_Static_assert(offsetof(AnLifecycleV1, subscribe) == 24, "AnLifecycleV1 subscribe offset");
_Static_assert(offsetof(AnLifecycleV1, unsubscribe) == 32, "AnLifecycleV1 unsubscribe offset");
_Static_assert(offsetof(AnLifecycleV1, quiescence) == 40, "AnLifecycleV1 quiescence offset");
_Static_assert(offsetof(AnLifecycleV1, release) == 48, "AnLifecycleV1 release offset");

int main(void)
{
    printf("ABI_LAYOUT_BODY_DONE pointer=%zu AnUiV1.size=%zu AnUiV1.align=%zu input_text.offset=%zu\n",
           sizeof(void *), sizeof(AnUiV1), _Alignof(AnUiV1), offsetof(AnUiV1, input_text));
    return an_field_present(sizeof(AnHeader), 0, sizeof(AnHeader)) ? 0 : 1;
}
