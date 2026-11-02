/* Independent Win64 PrintMessage caller/original for the candidate-only lane. */
#include <windows.h>
#include <stdint.h>

static volatile uint64_t CHAT_CALLS;
static uintptr_t CHAT_RECEIVER;
static uintptr_t CHAT_SENDER;
static uintptr_t CHAT_MESSAGE;
static uint16_t CHAT_LOG_INFO;
static int32_t CHAT_TIMESTAMP;
static uint8_t CHAT_SILENT;
static uint64_t CHAT_FIRST_LOG_INFO;
static uintptr_t CHAT_FIRST_SENDER;
static uintptr_t CHAT_FIRST_MESSAGE;
static int32_t CHAT_FIRST_TIMESTAMP;
static uint8_t CHAT_FIRST_SILENT;
static uint32_t CHAT_LAST_RESULT;

static volatile uint64_t DUTY_CALLS;
static uintptr_t DUTY_PACKET;
static uint16_t DUTY_BEFORE_ID;
static uint16_t DUTY_AFTER_ID;

/* Keep this declaration independent from Rust's u16 carrier.  The native
 * source says LogInfo is a two-byte value aggregate; the assertions make the
 * C ABI experiment fail visibly if a toolchain changes that layout. */
typedef struct FixtureLogInfo {
    uint16_t value;
} FixtureLogInfo;
_Static_assert(sizeof(FixtureLogInfo) == 2, "FixtureLogInfo must be two bytes");
_Static_assert(_Alignof(FixtureLogInfo) == 2, "FixtureLogInfo must be two-byte aligned");

/* This is the exact raw Win64 carrier used by the generated hook: LogInfo is
 * one two-byte integer carrier, pointers remain pointers, Int32 is four bytes,
 * and bool is one byte. */
__attribute__((noinline, used)) static uint32_t fixture_print_message_original(
    void *self, FixtureLogInfo log_info, void *sender, void *message,
    int32_t timestamp, uint8_t silent) {
    CHAT_CALLS++;
    CHAT_RECEIVER = (uintptr_t)self;
    CHAT_SENDER = (uintptr_t)sender;
    CHAT_MESSAGE = (uintptr_t)message;
    CHAT_LOG_INFO = log_info.value;
    CHAT_TIMESTAMP = timestamp;
    CHAT_SILENT = silent;
    if (CHAT_CALLS == 1) {
        CHAT_FIRST_LOG_INFO = log_info.value;
        CHAT_FIRST_SENDER = (uintptr_t)sender;
        CHAT_FIRST_MESSAGE = (uintptr_t)message;
        CHAT_FIRST_TIMESTAMP = timestamp;
        CHAT_FIRST_SILENT = silent;
    }
    CHAT_LAST_RESULT = UINT32_C(0xc0de1234);
    return CHAT_LAST_RESULT;
}

/* The selected direct route starts at this genuine call-site and follows its
 * E8 rel32 to fixture_print_message_original.  The remaining bytes preserve
 * the reviewed signature shape; the route itself is never called directly. */
__attribute__((naked, noinline, used)) static uint32_t fixture_print_message_call_site(
    void *self, FixtureLogInfo log_info, void *sender, void *message,
    int32_t timestamp, uint8_t silent) {
    (void)self;
    (void)log_info;
    (void)sender;
    (void)message;
    (void)timestamp;
    (void)silent;
    __asm__ volatile(
        "call fixture_print_message_original\n\t"
        ".byte 0x44, 0x39, 0xae, 0x00, 0x00, 0x00, 0x00\n\t"
        ".byte 0x7e, 0x0c, 0xeb, 0x0a\n\t"
        ".byte 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90\n\t"
        "ret\n\t");
}

__declspec(dllexport) int32_t fixture_chat_reset(void) {
    CHAT_CALLS = 0;
    CHAT_RECEIVER = 0;
    CHAT_SENDER = 0;
    CHAT_MESSAGE = 0;
    CHAT_LOG_INFO = 0;
    CHAT_TIMESTAMP = 0;
    CHAT_SILENT = 0;
    CHAT_FIRST_LOG_INFO = 0;
    CHAT_FIRST_SENDER = 0;
    CHAT_FIRST_MESSAGE = 0;
    CHAT_FIRST_TIMESTAMP = 0;
    CHAT_FIRST_SILENT = 0;
    CHAT_LAST_RESULT = 0;
    return 1;
}

__declspec(dllexport) uintptr_t fixture_chat_signature_address(void) {
    return (uintptr_t)&fixture_print_message_call_site;
}

__declspec(dllexport) uintptr_t fixture_chat_original_address(void) {
    return (uintptr_t)&fixture_print_message_original;
}

__declspec(dllexport) void fixture_chat_probe(uint64_t *out) {
    out[0] = CHAT_CALLS;
    out[1] = CHAT_RECEIVER;
    out[2] = CHAT_SENDER;
    out[3] = CHAT_MESSAGE;
    out[4] = CHAT_LOG_INFO;
    out[5] = (uint64_t)(int64_t)CHAT_TIMESTAMP;
    out[6] = CHAT_SILENT;
    out[7] = CHAT_FIRST_LOG_INFO;
    out[8] = CHAT_FIRST_SENDER;
    out[9] = CHAT_FIRST_MESSAGE;
    out[10] = (uint64_t)(int64_t)CHAT_FIRST_TIMESTAMP;
    out[11] = CHAT_FIRST_SILENT;
    out[12] = CHAT_LAST_RESULT;
    out[13] = (CHAT_LOG_INFO & UINT16_C(0x8000)) != 0;
}

/* The fixture provider owns this explicit executable/readable allowlist. */
__declspec(dllexport) int32_t fixture_chat_readable(uintptr_t address, uintptr_t length) {
    uintptr_t signature = (uintptr_t)&fixture_print_message_call_site;
    uintptr_t original = (uintptr_t)&fixture_print_message_original;
    if (length > 128) return 0;
    if (address >= signature && address <= signature + 128 && address + length <= signature + 128) return 1;
    if (address >= original && address <= original + 256 && address + length <= original + 256) return 1;
    return 0;
}

__declspec(dllexport) int32_t fixture_chat_executable(uintptr_t address) {
    return address == (uintptr_t)&fixture_print_message_call_site ||
           address == (uintptr_t)&fixture_print_message_original;
}

/* Independent canonical duty-ready callee.  The detour must snapshot the
 * packet before this function mutates its condition id and must forward the
 * original pointer exactly once. */
__attribute__((noinline, used)) static void fixture_duty_original(void *packet) {
    uint8_t *bytes = (uint8_t *)packet;
    DUTY_CALLS++;
    DUTY_PACKET = (uintptr_t)packet;
    if (packet != NULL) {
        DUTY_BEFORE_ID = (uint16_t)bytes[0x1c] | ((uint16_t)bytes[0x1d] << 8);
        bytes[0x1c] = 0xef;
        bytes[0x1d] = 0xbe;
        DUTY_AFTER_ID = (uint16_t)bytes[0x1c] | ((uint16_t)bytes[0x1d] << 8);
    }
}

/* The first 13 bytes are the reviewed canonical binding pattern.  This is a
 * real executable route; tests resolve it through the binding scanner and
 * MinHook rather than calling this helper directly. */
__attribute__((naked, noinline, used)) static void fixture_duty_packet_call_site(void *packet) {
    (void)packet;
    __asm__ volatile(
        ".byte 0x40, 0x53, 0x57, 0x48, 0x83, 0xec, 0x78, 0x48, 0x8b, 0xd9, 0x48, 0x8d, 0x0d\n\t"
        ".long 0f - . - 4\n\t"
        "0:\n\t"
        "mov %rbx, %rcx\n\t"
        "call fixture_duty_original\n\t"
        "add $0x78, %rsp\n\t"
        "pop %rdi\n\t"
        "pop %rbx\n\t"
        "ret\n\t");
}

__declspec(dllexport) int32_t fixture_duty_reset(void) {
    DUTY_CALLS = 0;
    DUTY_PACKET = 0;
    DUTY_BEFORE_ID = 0;
    DUTY_AFTER_ID = 0;
    return 1;
}

__declspec(dllexport) uintptr_t fixture_duty_signature_address(void) {
    return (uintptr_t)&fixture_duty_packet_call_site;
}

__declspec(dllexport) uintptr_t fixture_duty_original_address(void) {
    return (uintptr_t)&fixture_duty_original;
}

__declspec(dllexport) void fixture_duty_probe(uint64_t *out) {
    out[0] = DUTY_CALLS;
    out[1] = DUTY_PACKET;
    out[2] = DUTY_BEFORE_ID;
    out[3] = DUTY_AFTER_ID;
}
