#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

typedef HCURSOR(WINAPI *FixtureSetCursorFn)(HCURSOR);
typedef unsigned char(WINAPI *FixtureInitializeFn)(HWND);
typedef unsigned char(WINAPI *FixtureFrameFn)(HWND, int, int, unsigned int);
typedef void(WINAPI *FixtureSetEnabledFn)(unsigned char);
typedef unsigned char(WINAPI *FixtureWrongGenerationFn)(HWND);

static HCURSOR custom_cursor;
static volatile LONG handback_count;
static volatile LONG set_cursor_message_count;

typedef struct {
  FixtureSetEnabledFn set_enabled;
  unsigned char enabled;
} SetEnabledRequest;

static void fail(const char *message) {
  fprintf(stderr, "cursor fixture: %s\n", message);
  exit(1);
}

static LRESULT CALLBACK fixture_host_wndproc(HWND hwnd, UINT message, WPARAM wparam, LPARAM lparam) {
  if (message == WM_SETCURSOR) {
    InterlockedIncrement(&set_cursor_message_count);
    InterlockedIncrement(&handback_count);
    SetCursor(custom_cursor);
    return TRUE;
  }
  return DefWindowProcW(hwnd, message, wparam, lparam);
}

static HWND create_fixture_window(void) {
  static const wchar_t class_name[] = L"AndromedaCursorFixtureWindow";
  WNDCLASSW window_class;
  HWND hwnd;

  ZeroMemory(&window_class, sizeof(window_class));
  window_class.lpfnWndProc = fixture_host_wndproc;
  window_class.hInstance = GetModuleHandleW(NULL);
  window_class.lpszClassName = class_name;
  if (RegisterClassW(&window_class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS) {
    fail("RegisterClassW failed");
  }
  hwnd = CreateWindowExW(0, class_name, L"Andromeda cursor fixture", WS_OVERLAPPEDWINDOW,
                         20, 20, 320, 240, NULL, NULL, window_class.hInstance, NULL);
  if (hwnd == NULL) {
    fail("CreateWindowExW failed");
  }
  return hwnd;
}

static HMODULE load_competing_dll(FixtureSetCursorFn *set_cursor) {
  HMODULE module = LoadLibraryW(L"cursor_competing.dll");
  if (module == NULL) {
    fail("LoadLibraryW(cursor_competing.dll) failed");
  }
  *set_cursor = (FixtureSetCursorFn)GetProcAddress(module, "cursor_fixture_set_cursor");
  if (*set_cursor == NULL) {
    fail("cursor_competing.dll export was missing");
  }
  return module;
}

static HMODULE load_production_fixture(const char *path,
                                       FixtureInitializeFn *initialize,
                                       FixtureFrameFn *frame,
                                       FixtureSetEnabledFn *set_enabled,
                                       FixtureWrongGenerationFn *wrong_generation) {
  fprintf(stderr, "fixture: loading production DLL\n");
  fflush(stderr);
  HMODULE module = LoadLibraryA(path);
  fprintf(stderr, "fixture: production DLL loaded=%p\n", (void *)module);
  fflush(stderr);
  if (module == NULL) {
    fail("LoadLibraryW(cursor_production_fixture.dll) failed");
  }
  *initialize = (FixtureInitializeFn)GetProcAddress(module, "cursor_fixture_initialize");
  *frame = (FixtureFrameFn)GetProcAddress(module, "cursor_fixture_frame");
  *set_enabled = (FixtureSetEnabledFn)GetProcAddress(module, "cursor_fixture_set_enabled");
  *wrong_generation = (FixtureWrongGenerationFn)GetProcAddress(module, "cursor_fixture_wrong_generation");
  if (*initialize == NULL || *frame == NULL || *set_enabled == NULL || *wrong_generation == NULL) {
    fail("private cursor fixture exports were missing");
  }
  return module;
}

static void pump_messages(void) {
  MSG message;
  while (PeekMessageW(&message, NULL, 0, 0, PM_REMOVE) != 0) {
    TranslateMessage(&message);
    DispatchMessageW(&message);
  }
}

static DWORD WINAPI set_enabled_thread(LPVOID parameter) {
  SetEnabledRequest *request = (SetEnabledRequest *)parameter;
  request->set_enabled(request->enabled);
  return 0;
}

static void set_enabled_offthread(FixtureSetEnabledFn set_enabled, unsigned char enabled) {
  SetEnabledRequest request = {set_enabled, enabled};
  HANDLE thread = CreateThread(NULL, 0, set_enabled_thread, &request, 0, NULL);
  if (thread == NULL) {
    fail("CreateThread for off-thread settings invalidation failed");
  }
  WaitForSingleObject(thread, INFINITE);
  CloseHandle(thread);
}

static unsigned int expect_negative_control(HCURSOR arrow, HCURSOR hand) {
  HCURSOR result;
  SetCursor(arrow);
  result = SetCursor(hand);
  printf("negative_control_return=%p negative_control_current=%p\n",
         (void *)result, (void *)GetCursor());
  /* This intentionally expects suppression without loading the production DLL. */
  return result == arrow && GetCursor() == arrow ? 0u : 3u;
}

static unsigned int run_positive(HWND hwnd, HMODULE production, FixtureSetCursorFn dll_set_cursor,
                                 FixtureInitializeFn initialize, FixtureFrameFn frame,
                                 FixtureSetEnabledFn set_enabled, HCURSOR arrow, HCURSOR hand) {
  HCURSOR result;
  HCURSOR dll_result;
  LONG initial_handback;

  if (!initialize(hwnd)) {
    fail("production cursor fixture initialization failed");
  }
  if (!frame(hwnd, 20, 20, 0)) {
    fail("first production cursor frame did not complete");
  }
  pump_messages();
  initial_handback = handback_count;
  SetCursor(arrow);
  result = SetCursor(hand);
  if (result != arrow || GetCursor() != arrow) {
    fail("host EXE SetCursor was not suppressed by the production claim");
  }
  if (handback_count != initial_handback) {
    fail("message pumping after the first claim caused an unexpected handback");
  }
  SendMessageW(hwnd, WM_SETCURSOR, (WPARAM)hwnd, HTCLIENT);
  SendMessageW(hwnd, WM_SETCURSOR, (WPARAM)hwnd, HTCLIENT);
  if (handback_count != initial_handback || GetCursor() != arrow) {
    fail("claimed WM_SETCURSOR reached the custom host procedure");
  }

  dll_result = dll_set_cursor(hand);
  if (dll_result != arrow || GetCursor() != hand) {
    fail("independent DLL SetCursor did not update the OS cursor");
  }
  if (!frame(hwnd, 20, 20, 0) || GetCursor() != arrow) {
    fail("cursor ownership was not re-established after DLL cursor update");
  }
  for (int index = 0; index != 3; ++index) {
    if (!frame(hwnd, 20, 20, index == 1 ? 1u : 0u)) {
      fail("repeated production cursor frame failed");
    }
    SendMessageW(hwnd, WM_SETCURSOR, (WPARAM)hwnd, HTCLIENT);
  }
  if (handback_count != initial_handback) {
    fail("repeated WM_SETCURSOR caused a host handback while claimed");
  }

  if (!frame(hwnd, 250, 180, 0)) {
    fail("outside-UI frame failed");
  }
  if (handback_count != initial_handback + 1) {
    fail("outside movement did not hand back to the retained host procedure once");
  }
  if (!frame(hwnd, 20, 20, 0)) {
    fail("inside-UI reacquisition frame failed");
  }
  result = SetCursor(hand);
  if (result != arrow || GetCursor() != arrow) {
    fail("cursor claim did not reacquire after outside movement");
  }

  set_enabled_offthread(set_enabled, 0);
  result = SetCursor(hand);
  if (result != arrow || GetCursor() != hand) {
    fail("epoch disable did not immediately forward host SetCursor");
  }
  pump_messages();
  set_enabled_offthread(set_enabled, 1);
  pump_messages();
  if (!frame(hwnd, 20, 20, 0)) {
    fail("cursor frame failed after epoch re-enable");
  }
  result = SetCursor(hand);
  if (result != arrow || GetCursor() != arrow) {
    fail("cursor claim did not recover after epoch re-enable");
  }
  printf("positive_host_return=%p positive_host_current=%p dll_return=%p handbacks=%ld wm_setcursor=%ld\n",
         (void *)result, (void *)GetCursor(), (void *)dll_result, handback_count, set_cursor_message_count);
  (void)production;
  return 0;
}

static unsigned int run_no_focus(HWND hwnd, FixtureInitializeFn initialize, FixtureFrameFn frame,
                                 HCURSOR arrow, HCURSOR hand) {
  HCURSOR result;
  if (!initialize(hwnd) || !frame(hwnd, 20, 20, 0)) {
    fail("no-focus cursor fixture setup failed");
  }
  SetCursor(arrow);
  result = SetCursor(hand);
  printf("no_focus_return=%p no_focus_current=%p thread_focus=%p\n",
         (void *)result, (void *)GetCursor(), (void *)GetFocus());
  return result == arrow && GetCursor() == hand ? 0u : 4u;
}

static unsigned int run_wrong_generation(HWND hwnd, FixtureInitializeFn initialize, FixtureFrameFn frame,
                                         FixtureWrongGenerationFn wrong_generation, HCURSOR arrow, HCURSOR hand) {
  HCURSOR result;
  if (!initialize(hwnd) || !wrong_generation(hwnd) || !frame(hwnd, 20, 20, 0)) {
    fail("wrong-generation cursor fixture setup failed");
  }
  SetCursor(arrow);
  result = SetCursor(hand);
  printf("wrong_generation_return=%p wrong_generation_current=%p\n",
         (void *)result, (void *)GetCursor());
  return result == arrow && GetCursor() == hand ? 0u : 5u;
}

int main(int argc, char **argv) {
  HCURSOR arrow = LoadCursorA(NULL, IDC_ARROW);
  HCURSOR hand = LoadCursorA(NULL, IDC_HAND);
  HWND hwnd;
  HMODULE competing;
  FixtureSetCursorFn dll_set_cursor;
  const char *mode = argc > 2 ? argv[2] : "";

  if (arrow == NULL || hand == NULL) {
    fail("LoadCursorW failed");
  }
  custom_cursor = LoadCursorA(NULL, IDC_IBEAM);
  hwnd = create_fixture_window();
  if (strcmp(mode, "--no-initial-focus") != 0) {
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    SetFocus(hwnd);
    pump_messages();
  }
  competing = load_competing_dll(&dll_set_cursor);

  if (argc > 1 && strcmp(argv[1], "--negative-control") == 0) {
    unsigned int status = expect_negative_control(arrow, hand);
    DestroyWindow(hwnd);
    FreeLibrary(competing);
    return (int)status;
  }
  if (argc < 2) {
    fail("production fixture path was required");
  }

  {
    FixtureInitializeFn initialize;
    FixtureFrameFn frame;
    FixtureSetEnabledFn set_enabled;
    FixtureWrongGenerationFn wrong_generation;
    HMODULE production = load_production_fixture(argv[1], &initialize, &frame, &set_enabled, &wrong_generation);
    fprintf(stderr, "fixture: invoking production initialize\n");
    fflush(stderr);
    unsigned int status;
    if (strcmp(mode, "--no-initial-focus") == 0) {
      status = run_no_focus(hwnd, initialize, frame, arrow, hand);
    } else if (strcmp(mode, "--wrong-generation") == 0) {
      status = run_wrong_generation(hwnd, initialize, frame, wrong_generation, arrow, hand);
    } else {
      status = run_positive(hwnd, production, dll_set_cursor, initialize, frame, set_enabled, arrow, hand);
    }
    DestroyWindow(hwnd);
    FreeLibrary(production);
    FreeLibrary(competing);
    return (int)status;
  }
}
