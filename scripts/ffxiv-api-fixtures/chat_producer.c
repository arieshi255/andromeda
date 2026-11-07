/* Independently compiled native caller and original for the verified chat hook. */
#include <windows.h>
#include <stdint.h>

typedef struct FixtureUtf8String {
    const uint8_t *ptr;
    int64_t buffer_size;
    int64_t buffer_used;
    int64_t reserved;
} FixtureUtf8String;

static int32_t ORIGINAL_RESULT = -1;
static uint64_t ORIGINAL_CALLS;
static uintptr_t LAST_CALLER_THIS, LAST_ORIGINAL_THIS;
static uintptr_t LAST_CALLER_MESSAGE, LAST_ORIGINAL_MESSAGE;
static uintptr_t LAST_CALLER_UI, LAST_ORIGINAL_UI;
static DWORD ORIGINAL_THREAD;
static uint8_t NEST;
static int32_t NEST_RESULT;
static void (*ON_ORIGINAL)(void);
static int32_t fixture_chat_caller(void *self, void *message, void *ui);

static __attribute__((used, noinline)) int32_t fixture_chat_original(
    void *self, void *message, void *ui) {
    ORIGINAL_CALLS++;
    LAST_ORIGINAL_THIS = (uintptr_t)self;
    LAST_ORIGINAL_MESSAGE = (uintptr_t)message;
    LAST_ORIGINAL_UI = (uintptr_t)ui;
    ORIGINAL_THREAD = GetCurrentThreadId();
    if (NEST) { NEST = 0; NEST_RESULT = fixture_chat_caller(self, message, ui); }
    if (ON_ORIGINAL) { void (*callback)(void) = ON_ORIGINAL; ON_ORIGINAL = 0; callback(); }
    return ORIGINAL_RESULT;
}

/* The generated direct route follows the first relative call.  Keeping this
 * caller in executable storage makes the profile's canonical signature and
 * follow rule select fixture_chat_original without adding a binding. */
__attribute__((naked, noinline)) static int32_t fixture_chat_caller(
    void *self, void *message, void *ui) {
    (void)self;
    (void)message;
    (void)ui;
    __asm__ volatile(
        /* Entry has rsp%16 == 8.  Reserve Win64 shadow space plus the
         * alignment slot before making this nonleaf call. */
        "sub $40, %rsp\n\t"
        "call fixture_chat_original\n\t"
        /* Keep the canonical 22-byte call-site signature immediately after
         * the real call. Both branches jump over the masked unsafe tail mov
         * to cleanup, preserving eax while restoring rsp. */
        ".byte 0x83, 0xf8, 0x00, 0x74, 0x0c, 0x83, 0xf8, 0x00\n\t"
        ".byte 0x0f, 0x85, 0x03, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x06\n\t"
        "add $40, %rsp\n\t"
        "ret\n\t");
}

__declspec(dllexport) void producer_chat_reset(void) {
    ORIGINAL_RESULT = -1;
    ORIGINAL_CALLS = 0;
    LAST_CALLER_THIS = LAST_ORIGINAL_THIS = 0;
    LAST_CALLER_MESSAGE = LAST_ORIGINAL_MESSAGE = 0;
    LAST_CALLER_UI = LAST_ORIGINAL_UI = 0;
    ORIGINAL_THREAD = 0;
    NEST = 0; NEST_RESULT = 0; ON_ORIGINAL = 0;
}

__declspec(dllexport) void producer_chat_nest(void) { NEST = 1; }
__declspec(dllexport) int32_t producer_chat_nested_result(void) { return NEST_RESULT; }
__declspec(dllexport) void producer_chat_on_original(void (*callback)(void)) { ON_ORIGINAL = callback; }

__declspec(dllexport) void producer_chat_result(int32_t result) {
    ORIGINAL_RESULT = result;
}

__declspec(dllexport) int32_t producer_run_chat(
    const uint8_t *payload, uint64_t buffer_size, uint64_t buffer_used,
    uintptr_t self, uintptr_t ui) {
    FixtureUtf8String message = {
        payload, (int64_t)buffer_size, (int64_t)buffer_used, 1
    };
    LAST_CALLER_THIS = self;
    LAST_CALLER_MESSAGE = (uintptr_t)&message;
    LAST_CALLER_UI = ui;
    return fixture_chat_caller((void *)self, &message, (void *)ui);
}

__declspec(dllexport) void producer_chat_probe(uint64_t *out) {
    out[0] = ORIGINAL_CALLS;
    out[1] = LAST_CALLER_THIS;
    out[2] = LAST_ORIGINAL_THIS;
    out[3] = LAST_CALLER_MESSAGE;
    out[4] = LAST_ORIGINAL_MESSAGE;
    out[5] = LAST_CALLER_UI;
    out[6] = LAST_ORIGINAL_UI;
    out[7] = ORIGINAL_THREAD;
}
