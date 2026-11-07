#include <stddef.h>
#include <stdio.h>
#include "andromeda_ffxiv_readable.h"

#ifdef __cplusplus
#define AN_ASSERT static_assert
#define AN_ALIGNOF alignof
#else
#define AN_ASSERT _Static_assert
#define AN_ALIGNOF _Alignof
#endif

AN_ASSERT(sizeof(AnNativeBindingId) == 16, "binding ID size");
AN_ASSERT(sizeof(AnNativeHash) == 32, "schema size");
AN_ASSERT(sizeof(AnNativeValueV1) == 16, "value size");
AN_ASSERT(AN_ALIGNOF(AnNativeValueV1) == 8, "value alignment");
AN_ASSERT(sizeof(AnNativeBindingInfoV1) == 84, "descriptor size");
AN_ASSERT(offsetof(AnNativeBindingInfoV1, binding) == 12, "binding offset");
AN_ASSERT(offsetof(AnNativeBindingInfoV1, wire_contract) == 28, "contract offset");
AN_ASSERT(offsetof(AnNativeBindingInfoV1, marshal_status) == 76, "status offset");
AN_ASSERT(sizeof(AnNativeApiV1) == 136, "table size");
AN_ASSERT(offsetof(AnNativeApiV1, interface_token) == 24, "token offset");
AN_ASSERT(offsetof(AnNativeApiV1, open) == 96, "open offset");
AN_ASSERT(offsetof(AnNativeApiV1, copy_from_native) == 128, "copy offset");

int main(void)
{
    unsigned int i;
    printf("NATIVE_ABI_LAYOUT_BODY_DONE value=%zu descriptor=%zu table=%zu open=%zu copy=%zu count=%u schema=",
           sizeof(AnNativeValueV1), sizeof(AnNativeBindingInfoV1), sizeof(AnNativeApiV1),
           offsetof(AnNativeApiV1, open), offsetof(AnNativeApiV1, copy_from_native),
           ANDROMEDA_FFXIV_BINDING_COUNT);
    for (i = 0; i < sizeof(ANDROMEDA_FFXIV_SCHEMA.bytes); ++i)
        printf("%02x", (unsigned int)ANDROMEDA_FFXIV_SCHEMA.bytes[i]);
    puts("");
    return 0;
}
