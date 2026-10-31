#include <windows.h>

/* This DLL deliberately owns an independent user32!SetCursor import.  The
 * production hook must patch only the main executable's IAT, never this DLL. */
__declspec(dllexport) HCURSOR WINAPI cursor_fixture_set_cursor(HCURSOR cursor) {
  return SetCursor(cursor);
}
