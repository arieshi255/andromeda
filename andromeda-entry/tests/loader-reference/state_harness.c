#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <intrin.h>
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum {
  CONTEXT_MAGIC = 0x414e4452,
  CONTEXT_VERSION = 1,
  CONTROL_AT_ENTRY = 1,
  CONTROL_AUTHORIZE = 2,
  CONTROL_COMPLETE = 3,
  CONTROL_CONTINUE = 4,
  CONTROL_ABORTED = 5,
  CONTEXT_SIZE = 296,
  XSAVE_OFFSET = 320,
  CONTEXT_XSAVE_ALIGNMENT = 64,
  STATUS_SIZE = 16,
  STATUS_VERSION = 1,
  STATUS_READY = 2,
  XSAVE_SIZE_LIMIT = 64 * 1024,
  WAIT_TIMEOUT_MS = 5000
};

typedef struct Context {
  uint32_t magic;
  uint32_t version;
  uint32_t size;
  volatile uint32_t control;
  volatile uint32_t at_entry;
  uint32_t init_result;
  uint32_t query_result;
  uint32_t reserved;
  uint64_t module;
  uint64_t load_library_w;
  uint64_t get_proc_address;
  uint64_t set_event;
  uint64_t wait_for_single_object;
  uint64_t completion_event;
  uint64_t release_event;
  uint64_t entry;
  uint64_t path;
  uint64_t initialize_name;
  uint64_t query_name;
  uint64_t xsave_mask;
  uint64_t xsave;
  uint32_t status[4];
  uint32_t completion_signal_result;
  uint32_t release_wait_result;
  uint64_t gpr[16];
  uint64_t rflags;
} Context;

_Static_assert(sizeof(Context) == CONTEXT_SIZE, "Context size changed");
_Static_assert(XSAVE_OFFSET % CONTEXT_XSAVE_ALIGNMENT == 0, "XSAVE offset is not aligned");
_Static_assert(offsetof(Context, magic) == 0, "Context.magic offset changed");
_Static_assert(offsetof(Context, version) == 4, "Context.version offset changed");
_Static_assert(offsetof(Context, size) == 8, "Context.size offset changed");
_Static_assert(offsetof(Context, control) == 12, "Context.control offset changed");
_Static_assert(offsetof(Context, at_entry) == 16, "Context.at_entry offset changed");
_Static_assert(offsetof(Context, init_result) == 20, "Context.init_result offset changed");
_Static_assert(offsetof(Context, query_result) == 24, "Context.query_result offset changed");
_Static_assert(offsetof(Context, reserved) == 28, "Context.reserved offset changed");
_Static_assert(offsetof(Context, module) == 32, "Context.module offset changed");
_Static_assert(offsetof(Context, load_library_w) == 40, "Context.load_library_w offset changed");
_Static_assert(offsetof(Context, get_proc_address) == 48, "Context.get_proc_address offset changed");
_Static_assert(offsetof(Context, set_event) == 56, "Context.set_event offset changed");
_Static_assert(offsetof(Context, wait_for_single_object) == 64, "Context.wait_for_single_object offset changed");
_Static_assert(offsetof(Context, completion_event) == 72, "Context.completion_event offset changed");
_Static_assert(offsetof(Context, release_event) == 80, "Context.release_event offset changed");
_Static_assert(offsetof(Context, entry) == 88, "Context.entry offset changed");
_Static_assert(offsetof(Context, path) == 96, "Context.path offset changed");
_Static_assert(offsetof(Context, initialize_name) == 104, "Context.initialize_name offset changed");
_Static_assert(offsetof(Context, query_name) == 112, "Context.query_name offset changed");
_Static_assert(offsetof(Context, xsave_mask) == 120, "Context.xsave_mask offset changed");
_Static_assert(offsetof(Context, xsave) == 128, "Context.xsave offset changed");
_Static_assert(offsetof(Context, status) == 136, "Context.status offset changed");
_Static_assert(offsetof(Context, completion_signal_result) == 152, "Context.completion_signal_result offset changed");
_Static_assert(offsetof(Context, release_wait_result) == 156, "Context.release_wait_result offset changed");
_Static_assert(offsetof(Context, gpr) == 160, "Context.gpr offset changed");
_Static_assert(offsetof(Context, rflags) == 288, "Context.rflags offset changed");

extern void run_probe(void);
extern void state_bridge(void);
extern void stress_clobber(void);

void *volatile g_thunk;
volatile uint64_t g_expected_rsp;
volatile uint64_t g_expected_rflags;
volatile uint64_t g_after_rax;
volatile uint64_t g_after_rbx;
volatile uint64_t g_after_rcx;
volatile uint64_t g_after_rdx;
volatile uint64_t g_after_rsp;
volatile uint64_t g_after_rbp;
volatile uint64_t g_after_rsi;
volatile uint64_t g_after_rdi;
volatile uint64_t g_after_r8;
volatile uint64_t g_after_r9;
volatile uint64_t g_after_r10;
volatile uint64_t g_after_r11;
volatile uint64_t g_after_r12;
volatile uint64_t g_after_r13;
volatile uint64_t g_after_r14;
volatile uint64_t g_after_r15;
volatile uint64_t g_after_rflags;
volatile uint64_t g_caller_rbx;
volatile uint64_t g_caller_rbp;
volatile uint64_t g_caller_rsi;
volatile uint64_t g_caller_rdi;
volatile uint64_t g_caller_r12;
volatile uint64_t g_caller_r13;
volatile uint64_t g_caller_r14;
volatile uint64_t g_caller_r15;
__attribute__((aligned(64))) unsigned char g_before_fxsave[512];
__attribute__((aligned(64))) unsigned char g_after_fxsave[512];
__attribute__((aligned(64))) unsigned char g_caller_fxsave[512];
__attribute__((aligned(32))) unsigned char g_before_ymm0[32];
__attribute__((aligned(32))) unsigned char g_before_ymm1[32];
__attribute__((aligned(32))) unsigned char g_before_ymm2[32];
__attribute__((aligned(32))) unsigned char g_before_ymm3[32];
__attribute__((aligned(32))) unsigned char g_before_ymm4[32];
__attribute__((aligned(32))) unsigned char g_before_ymm5[32];
__attribute__((aligned(32))) unsigned char g_after_ymm0[32];
__attribute__((aligned(32))) unsigned char g_after_ymm1[32];
__attribute__((aligned(32))) unsigned char g_after_ymm2[32];
__attribute__((aligned(32))) unsigned char g_after_ymm3[32];
__attribute__((aligned(32))) unsigned char g_after_ymm4[32];
__attribute__((aligned(32))) unsigned char g_after_ymm5[32];

static HANDLE g_done_event;

static uint64_t xgetbv_zero(void) {
  unsigned eax;
  unsigned edx;
  __asm__ volatile("xgetbv" : "=a"(eax), "=d"(edx) : "c"(0));
  return ((uint64_t)edx << 32) | eax;
}

static int fail(const char *message) {
  fprintf(stderr, "STATE_PRESERVATION_FAIL %s\n", message);
  return 1;
}

static void *stub_load_library(const wchar_t *path) {
  (void)path;
  stress_clobber();
  return (void *)(uintptr_t)0x12345000;
}

static void *stub_get_proc(void *module, const char *name);
static uint32_t stub_initialize(void *unused) {
  (void)unused;
  stress_clobber();
  return 0;
}

static uint32_t stub_query(uint32_t *status) {
  status[0] = STATUS_SIZE;
  status[1] = STATUS_VERSION;
  status[2] = STATUS_READY;
  status[3] = 0;
  stress_clobber();
  return 0;
}

static void *stub_get_proc(void *module, const char *name) {
  void *result;
  (void)module;
  if (strcmp(name, "AndromedaInitialize") == 0) {
    result = (void *)(uintptr_t)&stub_initialize;
  } else if (strcmp(name, "AndromedaQueryStatus") == 0) {
    result = (void *)(uintptr_t)&stub_query;
  } else {
    result = NULL;
  }
  stress_clobber();
  return result;
}

static DWORD WINAPI worker_main(void *unused) {
  (void)unused;
  run_probe();
  SetEvent(g_done_event);
  return 0;
}

static int read_blob(const char *path, unsigned char **bytes, size_t *length) {
  FILE *file = fopen(path, "rb");
  long size;
  unsigned char *buffer;
  if (file == NULL || fseek(file, 0, SEEK_END) != 0) {
    if (file != NULL) fclose(file);
    return fail("could not open thunk dump");
  }
  size = ftell(file);
  if (size <= 0 || size > 4096 || fseek(file, 0, SEEK_SET) != 0) {
    fclose(file);
    return fail("thunk dump size is outside the bounded fixture range");
  }
  buffer = (unsigned char *)malloc((size_t)size);
  if (buffer == NULL || fread(buffer, 1, (size_t)size, file) != (size_t)size) {
    free(buffer);
    fclose(file);
    return fail("could not read thunk dump");
  }
  fclose(file);
  *bytes = buffer;
  *length = (size_t)size;
  return 0;
}

static int patch_context_and_entry(unsigned char *bytes, size_t length, Context *context) {
  const uint64_t old_context = UINT64_C(0x1122334455667788);
  const uint64_t old_entry = UINT64_C(0x8877665544332211);
  uint64_t context_address = (uint64_t)(uintptr_t)context;
  uint64_t entry_address = (uint64_t)(uintptr_t)&state_bridge;
  size_t context_immediate = SIZE_MAX;
  size_t entry_literal = SIZE_MAX;
  size_t context_matches = 0;
  size_t entry_matches = 0;
  for (size_t i = 0; i + 10 <= length; ++i) {
    if (bytes[i] == 0x48 && bytes[i + 1] == 0xb8 && memcmp(bytes + i + 2, &old_context, 8) == 0) {
      context_immediate = i + 2;
      ++context_matches;
    }
  }
  for (size_t i = 0; i + 14 <= length; ++i) {
    if (memcmp(bytes + i, "\xff\x25\0\0\0\0", 6) == 0 && memcmp(bytes + i + 6, &old_entry, 8) == 0) {
      entry_literal = i + 6;
      ++entry_matches;
    }
  }
  if (context_matches != 1 || entry_matches != 1) {
    fprintf(stderr, "STATE_PRESERVATION_FAIL verified literals context=%zu entry=%zu\n", context_matches, entry_matches);
    return 1;
  }
  memcpy(bytes + context_immediate, &context_address, 8);
  memcpy(bytes + entry_literal, &entry_address, 8);
  return 0;
}

static int mutate_gpr_restore(unsigned char *bytes, size_t length) {
  const unsigned char pattern[] = {0x49, 0x8b, 0x87, 0xa0, 0x00, 0x00, 0x00};
  size_t found = SIZE_MAX;
  size_t matches = 0;
  for (size_t i = 0; i + sizeof(pattern) <= length; ++i) {
    if (memcmp(bytes + i, pattern, sizeof(pattern)) == 0) {
      found = i;
      ++matches;
    }
  }
  if (matches != 1) return fail("could not identify unique RAX restoration load");
  bytes[found + 2] = 0x8f; /* mov rcx, [r15+GPR_RAX], still a valid load */
  printf("STATE_MUTANT mutation=restore_rax_destination offset=0x%zx\n", found + 2);
  return 0;
}

static int compare_gprs(void) {
  const uint64_t expected[] = {
    UINT64_C(0x1111111111111111), UINT64_C(0x2222222222222222),
    UINT64_C(0x3333333333333333), UINT64_C(0x4444444444444444),
    g_expected_rsp, UINT64_C(0x5555555555555555), UINT64_C(0x6666666666666666),
    UINT64_C(0x7777777777777777), UINT64_C(0x8888888888888888),
    UINT64_C(0x9999999999999999), UINT64_C(0xaaaaaaaaaaaaaaaa),
    UINT64_C(0xbbbbbbbbbbbbbbbb), UINT64_C(0xcccccccccccccccc),
    UINT64_C(0xdddddddddddddddd), UINT64_C(0xeeeeeeeeeeeeeeee),
    UINT64_C(0xffffffffffffffff)
  };
  const uint64_t actual[] = {
    g_after_rax, g_after_rbx, g_after_rcx, g_after_rdx, g_after_rsp,
    g_after_rbp, g_after_rsi, g_after_rdi, g_after_r8, g_after_r9,
    g_after_r10, g_after_r11, g_after_r12, g_after_r13, g_after_r14, g_after_r15
  };
  static const char *names[] = {
    "rax", "rbx", "rcx", "rdx", "rsp", "rbp", "rsi", "rdi",
    "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"
  };
  for (size_t i = 0; i < 16; ++i) {
    if (actual[i] != expected[i]) {
      fprintf(stderr, "STATE_PRESERVATION_FAIL gpr=%s expected=0x%016llx actual=0x%016llx\n",
        names[i], (unsigned long long)expected[i], (unsigned long long)actual[i]);
      return 1;
    }
  }
  return 0;
}

static int compare_fp_state(int *active_x87) {
  const unsigned flags_mask = 0x8d5u | 0x400u;
  unsigned char before_ftw;
  unsigned char after_ftw;
  if ((g_after_rflags & flags_mask) != (g_expected_rflags & flags_mask) || (g_after_rflags & 0x400u) != 0) {
    return fail("RFLAGS arithmetic/DF mask mismatch");
  }
  if (memcmp(g_before_fxsave, g_after_fxsave, 2) != 0 ||
      memcmp(g_before_fxsave + 2, g_after_fxsave + 2, 2) != 0 ||
      g_before_fxsave[4] != g_after_fxsave[4] ||
      memcmp(g_before_fxsave + 24, g_after_fxsave + 24, 4) != 0) {
    return fail("x87 control/status/tag or MXCSR mismatch");
  }
  before_ftw = g_before_fxsave[4];
  after_ftw = g_after_fxsave[4];
  if (before_ftw != after_ftw) return fail("x87 abridged tag mismatch");
  *active_x87 = 0;
  for (unsigned i = 0; i < 8; ++i) {
    if (before_ftw & (1u << i)) {
      ++*active_x87;
      if (memcmp(g_before_fxsave + 32 + i * 16, g_after_fxsave + 32 + i * 16, 16) != 0) {
        return fail("active x87 stack register mismatch");
      }
    }
  }
  for (unsigned i = 0; i < 6; ++i) {
    if (memcmp(g_before_fxsave + 160 + i * 16, g_after_fxsave + 160 + i * 16, 16) != 0) {
      return fail("XMM0-5 mismatch");
    }
  }
  const unsigned char *before_ymm[] = {g_before_ymm0, g_before_ymm1, g_before_ymm2, g_before_ymm3, g_before_ymm4, g_before_ymm5};
  const unsigned char *after_ymm[] = {g_after_ymm0, g_after_ymm1, g_after_ymm2, g_after_ymm3, g_after_ymm4, g_after_ymm5};
  for (unsigned i = 0; i < 6; ++i) {
    if (memcmp(before_ymm[i], after_ymm[i], 32) != 0) return fail("YMM0-5 mismatch");
  }
  return 0;
}

int main(int argc, char **argv) {
  unsigned char *code = NULL;
  size_t code_length = 0;
  void *context_memory = NULL;
  void *xsave_memory = NULL;
  void *executable_memory = NULL;
  HANDLE completion = NULL;
  HANDLE release = NULL;
  HANDLE worker = NULL;
  Context *context;
  int mutant = argc > 2 && strcmp(argv[2], "--mutate-gpr-restore") == 0;
  int result = 1;
  int active_x87 = 0;
  int registers[4];
  int max_leaf;
  uint64_t xsave_mask;
  size_t xsave_size;
  static const wchar_t path[] = L"state-preservation-stub.dll";
  static const char initialize_name[] = "AndromedaInitialize";
  static const char query_name[] = "AndromedaQueryStatus";

  if (argc < 2) return fail("usage: state_harness.exe THUNK_BIN [--mutate-gpr-restore]");
  __cpuid(registers, 0);
  max_leaf = registers[0];
  __cpuid(registers, 1);
  if ((registers[2] & (1 << 26 | 1 << 27 | 1 << 28)) != (1 << 26 | 1 << 27 | 1 << 28) || max_leaf < 0xd) {
    return fail("CPU/OS lacks required XSAVE, OSXSAVE, or AVX support");
  }
  xsave_mask = xgetbv_zero();
  if ((xsave_mask & 7) != 7) return fail("OS did not enable x87/SSE/AVX state");
  __cpuidex(registers, 0xd, 0);
  xsave_size = (size_t)(unsigned)registers[1];
  if (xsave_size < 832 || xsave_size > XSAVE_SIZE_LIMIT) return fail("XSAVE size outside validated bound");
  if (read_blob(argv[1], &code, &code_length) != 0) goto cleanup;
  context_memory = VirtualAlloc(NULL, XSAVE_OFFSET, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  xsave_memory = VirtualAlloc(NULL, xsave_size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  if (context_memory == NULL || xsave_memory == NULL) {
    fail("VirtualAlloc for context/XSAVE failed");
    goto cleanup;
  }
  context = (Context *)context_memory;
  memset(context, 0, XSAVE_OFFSET);
  memset(xsave_memory, 0, xsave_size);
  context->magic = CONTEXT_MAGIC;
  context->version = CONTEXT_VERSION;
  context->size = sizeof(Context);
  context->xsave_mask = xsave_mask;
  context->xsave = (uint64_t)(uintptr_t)xsave_memory;
  context->entry = (uint64_t)(uintptr_t)&state_bridge;
  context->path = (uint64_t)(uintptr_t)path;
  context->initialize_name = (uint64_t)(uintptr_t)initialize_name;
  context->query_name = (uint64_t)(uintptr_t)query_name;
  if (patch_context_and_entry(code, code_length, context) != 0) goto cleanup;
  if (mutant && mutate_gpr_restore(code, code_length) != 0) goto cleanup;
  {
    DWORD old_protection;
    executable_memory = VirtualAlloc(NULL, code_length, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (executable_memory == NULL) {
      fail("executable thunk allocation/copy failed");
      goto cleanup;
    }
    memcpy(executable_memory, code, code_length);
    if (!VirtualProtect(executable_memory, code_length, PAGE_EXECUTE_READ, &old_protection) ||
        !FlushInstructionCache(GetCurrentProcess(), executable_memory, code_length)) {
      fail("executable thunk protection/flush failed");
      goto cleanup;
    }
    g_thunk = executable_memory;
  }
  completion = CreateEventW(NULL, TRUE, FALSE, NULL);
  release = CreateEventW(NULL, TRUE, FALSE, NULL);
  g_done_event = CreateEventW(NULL, TRUE, FALSE, NULL);
  if (completion == NULL || release == NULL || g_done_event == NULL) {
    fail("event creation failed");
    goto cleanup;
  }
  context->load_library_w = (uint64_t)(uintptr_t)&stub_load_library;
  context->get_proc_address = (uint64_t)(uintptr_t)&stub_get_proc;
  context->set_event = (uint64_t)(uintptr_t)&SetEvent;
  context->wait_for_single_object = (uint64_t)(uintptr_t)&WaitForSingleObject;
  context->completion_event = (uint64_t)(uintptr_t)completion;
  context->release_event = (uint64_t)(uintptr_t)release;
  worker = CreateThread(NULL, 0, worker_main, NULL, 0, NULL);
  if (worker == NULL) {
    fail("worker thread creation failed");
    goto cleanup;
  }
  for (DWORD elapsed = 0; elapsed < WAIT_TIMEOUT_MS; ++elapsed) {
    if (context->control == CONTROL_AT_ENTRY && context->at_entry == 1) break;
    Sleep(1);
    if (elapsed + 1 == WAIT_TIMEOUT_MS) {
      fail("thunk did not reach AtEntry");
      goto cleanup;
    }
  }
  context->control = CONTROL_AUTHORIZE;
  MemoryBarrier();
  if (WaitForSingleObject(completion, WAIT_TIMEOUT_MS) != WAIT_OBJECT_0 ||
      context->control != CONTROL_COMPLETE || context->completion_signal_result == 0 ||
      context->init_result != 0 || context->query_result != 0 ||
      context->status[0] != STATUS_SIZE || context->status[1] != STATUS_VERSION ||
      context->status[2] != STATUS_READY || context->status[3] != 0) {
    fprintf(stderr, "STATE_PRESERVATION_DIAGNOSTIC control=%u at_entry=%u module=0x%llx init=%u query=%u "
      "status=%u/%u/%u/%u completion=%u\n", context->control, context->at_entry,
      (unsigned long long)context->module, context->init_result, context->query_result,
      context->status[0], context->status[1], context->status[2], context->status[3],
      context->completion_signal_result);
    fail("controlled local API handshake did not reach Ready");
    goto cleanup;
  }
  context->control = CONTROL_CONTINUE;
  MemoryBarrier();
  if (!SetEvent(release) || WaitForSingleObject(g_done_event, WAIT_TIMEOUT_MS) != WAIT_OBJECT_0) {
    fail("release/bridge completion timed out");
    goto cleanup;
  }
  if (compare_gprs() != 0 || compare_fp_state(&active_x87) != 0) goto cleanup;
  printf("STATE_PRESERVATION_PASS callbacks=4 caller_abi=nonvol8+fxrstor gprs=16 flags_mask=0x%03x x87_active=%d xmm=6 avx_ymm=6 xsave_mask=0x%llx\n",
    0x8d5 | 0x400, active_x87, (unsigned long long)xsave_mask);
  result = 0;

cleanup:
  if (worker != NULL) CloseHandle(worker);
  if (g_done_event != NULL) CloseHandle(g_done_event);
  if (completion != NULL) CloseHandle(completion);
  if (release != NULL) CloseHandle(release);
  if (context_memory != NULL) VirtualFree(context_memory, 0, MEM_RELEASE);
  if (xsave_memory != NULL) VirtualFree(xsave_memory, 0, MEM_RELEASE);
  if (executable_memory != NULL) VirtualFree(executable_memory, 0, MEM_RELEASE);
  free(code);
  return result;
}
