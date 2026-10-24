#ifndef UNICODE
#define UNICODE
#endif
#ifndef _UNICODE
#define _UNICODE
#endif

#include <windows.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <wchar.h>

#define CAPTURE_FLAGS (SRCCOPY | CAPTUREBLT)

typedef struct {
  DWORD pid;
  const wchar_t *title;
  BOOL visible_only;
  HWND found;
} FindContext;

#pragma pack(push, 1)
typedef struct {
  WORD type;
  DWORD size;
  WORD reserved1;
  WORD reserved2;
  DWORD offset;
} BmpFileHeader;
#pragma pack(pop)

static int parse_u32(const wchar_t *text, DWORD *value) {
  wchar_t *end = NULL;
  unsigned long parsed = wcstoul(text, &end, 0);
  if (text == end || *end != L'\0' || parsed > 0xffffffffUL) {
    return 0;
  }
  *value = (DWORD)parsed;
  return 1;
}

static int parse_hwnd(const wchar_t *text, HWND *value) {
  wchar_t *end = NULL;
  unsigned long long parsed = wcstoull(text, &end, 0);
  if (text == end || *end != L'\0' || parsed == 0) {
    return 0;
  }
  *value = (HWND)(uintptr_t)parsed;
  return 1;
}

static int window_matches(HWND hwnd, FindContext *context) {
  DWORD pid = 0;
  wchar_t title[512];
  int length;

  if (GetWindowThreadProcessId(hwnd, &pid) == 0 || pid != context->pid ||
      (context->visible_only && !IsWindowVisible(hwnd))) {
    return 0;
  }
  length = GetWindowTextW(hwnd, title, (int)(sizeof(title) / sizeof(title[0])));
  return length > 0 && wcscmp(title, context->title) == 0;
}

static BOOL CALLBACK inspect_child(HWND hwnd, LPARAM parameter) {
  FindContext *context = (FindContext *)(uintptr_t)parameter;
  if (window_matches(hwnd, context)) {
    context->found = hwnd;
    return FALSE;
  }
  return TRUE;
}

static BOOL CALLBACK inspect_top_level(HWND hwnd, LPARAM parameter) {
  FindContext *context = (FindContext *)(uintptr_t)parameter;
  if (window_matches(hwnd, context)) {
    context->found = hwnd;
    return FALSE;
  }
  EnumChildWindows(hwnd, inspect_child, parameter);
  return context->found == NULL;
}

static HWND find_window_for_process(DWORD pid, const wchar_t *title) {
  FindContext context = {pid, title, TRUE, NULL};
  EnumWindows(inspect_top_level, (LPARAM)(uintptr_t)&context);
  return context.found;
}

static HWND find_any_window_for_process(DWORD pid, const wchar_t *title) {
  FindContext context = {pid, title, FALSE, NULL};
  EnumWindows(inspect_top_level, (LPARAM)(uintptr_t)&context);
  return context.found;
}

static HWND wait_for_window(DWORD pid, const wchar_t *title, DWORD timeout_ms) {
  DWORD elapsed = 0;
  HANDLE process = OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);

  while (elapsed <= timeout_ms) {
    HWND hwnd = find_window_for_process(pid, title);
    if (hwnd != NULL) {
      if (process != NULL) {
        CloseHandle(process);
      }
      return hwnd;
    }
    if (process != NULL && WaitForSingleObject(process, 0) == WAIT_OBJECT_0) {
      break;
    }
    Sleep(50);
    elapsed += 50;
  }
  if (process != NULL) {
    CloseHandle(process);
  }
  return NULL;
}

static int write_bmp(const wchar_t *path, int width, int height, const void *pixels) {
  BmpFileHeader file_header = {0x4d42, 0, 0, 0, sizeof(BmpFileHeader) + sizeof(BITMAPINFOHEADER)};
  BITMAPINFOHEADER info_header = {0};
  FILE *file;
  size_t bytes = (size_t)width * (size_t)height * 4;

  info_header.biSize = sizeof(info_header);
  info_header.biWidth = width;
  info_header.biHeight = -height;
  info_header.biPlanes = 1;
  info_header.biBitCount = 32;
  info_header.biCompression = BI_RGB;
  file_header.size = file_header.offset + (DWORD)bytes;

  file = _wfopen(path, L"wb");
  if (file == NULL) {
    return 0;
  }
  if (fwrite(&file_header, sizeof(file_header), 1, file) != 1 ||
      fwrite(&info_header, sizeof(info_header), 1, file) != 1 ||
      fwrite(pixels, bytes, 1, file) != 1) {
    fclose(file);
    return 0;
  }
  fclose(file);
  return 1;
}

static uint64_t pixel_energy(const uint8_t *pixels, size_t count) {
  uint64_t energy = 0;
  size_t index;
  for (index = 0; index < count; index += 16) {
    energy += pixels[index * 4] + pixels[index * 4 + 1] + pixels[index * 4 + 2];
  }
  return energy;
}

static int capture_window(HWND hwnd, const wchar_t *path) {
  RECT rect;
  HDC window_dc;
  HDC memory_dc;
  HBITMAP bitmap;
  HBITMAP previous;
  BITMAPINFO info = {0};
  void *pixels = NULL;
  int width;
  int height;
  BOOL printed;
  int result;

  if (!GetWindowRect(hwnd, &rect)) {
    fwprintf(stderr, L"GetWindowRect failed last_error=%lu\n", GetLastError());
    return 0;
  }
  width = rect.right - rect.left;
  height = rect.bottom - rect.top;
  if (width <= 0 || height <= 0) {
    fwprintf(stderr, L"window has invalid size %dx%d\n", width, height);
    return 0;
  }

  info.bmiHeader.biSize = sizeof(info.bmiHeader);
  info.bmiHeader.biWidth = width;
  info.bmiHeader.biHeight = -height;
  info.bmiHeader.biPlanes = 1;
  info.bmiHeader.biBitCount = 32;
  info.bmiHeader.biCompression = BI_RGB;
  memory_dc = CreateCompatibleDC(NULL);
  bitmap = CreateDIBSection(memory_dc, &info, DIB_RGB_COLORS, &pixels, NULL, 0);
  if (memory_dc == NULL || bitmap == NULL || pixels == NULL) {
    fwprintf(stderr, L"DIB allocation failed last_error=%lu\n", GetLastError());
    if (bitmap != NULL) {
      DeleteObject(bitmap);
    }
    if (memory_dc != NULL) {
      DeleteDC(memory_dc);
    }
    return 0;
  }
  previous = (HBITMAP)SelectObject(memory_dc, bitmap);
  window_dc = GetWindowDC(hwnd);
  printed = PrintWindow(hwnd, memory_dc, PW_RENDERFULLCONTENT);
  if (!printed || pixel_energy((const uint8_t *)pixels, (size_t)width * (size_t)height) < (uint64_t)width * height) {
    if (window_dc != NULL) {
      BitBlt(memory_dc, 0, 0, width, height, window_dc, 0, 0, CAPTURE_FLAGS);
    }
  }
  result = write_bmp(path, width, height, pixels);
  wprintf(L"capture=%ls hwnd=0x%p print_window=%s bitblt_fallback=%s size=%dx%d result=%s\n",
          path,
          hwnd,
          printed ? L"true" : L"false",
          (!printed || pixel_energy((const uint8_t *)pixels, (size_t)width * (size_t)height) < (uint64_t)width * height) ? L"true" : L"false",
          width,
          height,
          result ? L"true" : L"false");
  if (window_dc != NULL) {
    ReleaseDC(hwnd, window_dc);
  }
  SelectObject(memory_dc, previous);
  DeleteObject(bitmap);
  DeleteDC(memory_dc);
  return result;
}

static int usage(void) {
  fwprintf(stderr, L"usage: runner-window-control.exe wait PID TITLE TIMEOUT_MS | find PID TITLE | resize HWND WIDTH HEIGHT | minimize HWND | restore HWND | cycle HWND WIDTH HEIGHT | f12 HWND | capture HWND BMP | exercise HWND WIDTH HEIGHT UI_BMP\n");
  return 2;
}

int wmain(int argc, wchar_t **argv) {
  DWORD pid;
  DWORD timeout_ms;
  DWORD width;
  DWORD height;
  HWND hwnd;

  SetProcessDPIAware();
  if (argc < 3) {
    return usage();
  }
  if (wcscmp(argv[1], L"wait") == 0) {
    if (argc != 5 || !parse_u32(argv[2], &pid) || !parse_u32(argv[4], &timeout_ms)) {
      return usage();
    }
    hwnd = wait_for_window(pid, argv[3], timeout_ms);
    if (hwnd == NULL) {
      fwprintf(stderr, L"window_not_found pid=%lu title=%ls\n", pid, argv[3]);
      return 3;
    }
    wprintf(L"hwnd=0x%p pid=%lu title=%ls\n", hwnd, pid, argv[3]);
    return 0;
  }
  if (wcscmp(argv[1], L"find") == 0) {
    if (argc != 4 || !parse_u32(argv[2], &pid)) {
      return usage();
    }
    hwnd = find_any_window_for_process(pid, argv[3]);
    if (hwnd == NULL) {
      fwprintf(stderr, L"window_not_found pid=%lu title=%ls\n", pid, argv[3]);
      return 3;
    }
    wprintf(L"hwnd=0x%p pid=%lu title=%ls visible=%s\n", hwnd, pid, argv[3], IsWindowVisible(hwnd) ? L"true" : L"false");
    return 0;
  }
  if (wcscmp(argv[1], L"restore") == 0 && argc == 3) {
    BOOL positioned;
    if (!parse_hwnd(argv[2], &hwnd)) {
      return usage();
    }
    ShowWindow(hwnd, SW_RESTORE);
    positioned = SetWindowPos(hwnd, NULL, 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOZORDER | SWP_SHOWWINDOW);
    wprintf(L"restore hwnd=0x%p is_window=%s result=%s\n", hwnd, IsWindow(hwnd) ? L"true" : L"false", positioned ? L"true" : L"false");
    return positioned ? 0 : 4;
  }
  if (wcscmp(argv[1], L"cycle") == 0 && argc == 5) {
    BOOL positioned;
    if (!parse_hwnd(argv[2], &hwnd) || !parse_u32(argv[3], &width) || !parse_u32(argv[4], &height) || !IsWindow(hwnd)) {
      return usage();
    }
    ShowWindow(hwnd, SW_MINIMIZE);
    ShowWindow(hwnd, SW_RESTORE);
    positioned = SetWindowPos(hwnd, NULL, 0, 0, (int)width, (int)height, SWP_NOMOVE | SWP_NOZORDER | SWP_SHOWWINDOW);
    wprintf(L"cycle hwnd=0x%p minimized=true restored=true size=%lux%lu result=%s\n", hwnd, width, height, positioned ? L"true" : L"false");
    return positioned ? 0 : 4;
  }
  if (wcscmp(argv[1], L"exercise") == 0 && argc == 6) {
    BOOL down;
    BOOL up;
    BOOL positioned;
    BOOL captured;
    if (!parse_hwnd(argv[2], &hwnd) || !parse_u32(argv[3], &width) || !parse_u32(argv[4], &height) || !IsWindow(hwnd)) {
      return usage();
    }
    positioned = SetWindowPos(hwnd, NULL, 0, 0, (int)width, (int)height, SWP_NOMOVE | SWP_NOZORDER | SWP_SHOWWINDOW);
    ShowWindow(hwnd, SW_MINIMIZE);
    ShowWindow(hwnd, SW_RESTORE);
    down = PostMessageW(hwnd, WM_KEYDOWN, VK_F12, 0x00580001);
    up = PostMessageW(hwnd, WM_KEYUP, VK_F12, 0xc0580001);
    Sleep(500);
    captured = capture_window(hwnd, argv[5]);
    wprintf(L"exercise hwnd=0x%p keydown=%s keyup=%s minimized=true restored=true size=%lux%lu capture=%s result=%s\n",
            hwnd,
            down ? L"true" : L"false",
            up ? L"true" : L"false",
            width,
            height,
            captured ? L"true" : L"false",
            down && up && positioned ? L"true" : L"false");
    return down && up && positioned ? 0 : 5;
  }
  if (argc < 3 || !parse_hwnd(argv[2], &hwnd) || !IsWindow(hwnd)) {
    return usage();
  }
  if (wcscmp(argv[1], L"resize") == 0) {
    if (argc != 5 || !parse_u32(argv[3], &width) || !parse_u32(argv[4], &height) ||
        !SetWindowPos(hwnd, NULL, 0, 0, (int)width, (int)height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)) {
      return 4;
    }
    wprintf(L"resize hwnd=0x%p size=%lux%lu result=true\n", hwnd, width, height);
    return 0;
  }
  if (wcscmp(argv[1], L"minimize") == 0 && argc == 3) {
    ShowWindow(hwnd, SW_MINIMIZE);
    wprintf(L"minimize hwnd=0x%p result=true\n", hwnd);
    return 0;
  }
  if (wcscmp(argv[1], L"f12") == 0 && argc == 3) {
    BOOL down = PostMessageW(hwnd, WM_KEYDOWN, VK_F12, 0x00580001);
    BOOL up = PostMessageW(hwnd, WM_KEYUP, VK_F12, 0xc0580001);
    wprintf(L"f12 hwnd=0x%p keydown=%s keyup=%s\n", hwnd, down ? L"true" : L"false", up ? L"true" : L"false");
    return down && up ? 0 : 5;
  }
  if (wcscmp(argv[1], L"capture") == 0 && argc == 4) {
    return capture_window(hwnd, argv[3]) ? 0 : 6;
  }
  return usage();
}
