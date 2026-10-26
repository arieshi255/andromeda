#include <stdlib.h>
#include <windows.h>

int main(int argc, char **argv) {
  HANDLE process;
  DWORD exit_code;
  unsigned long pid;
  char *end;

  if (argc != 2) {
    return 2;
  }
  pid = strtoul(argv[1], &end, 10);
  if (*argv[1] == '\0' || *end != '\0' || pid == 0 || pid > 0xffffffffUL) {
    return 2;
  }
  process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, (DWORD)pid);
  if (process == NULL) {
    /* An inaccessible process is not evidence of termination. */
    return GetLastError() == ERROR_INVALID_PARAMETER ? 0 : 1;
  }
  if (!GetExitCodeProcess(process, &exit_code)) {
    (void)CloseHandle(process);
    return 1;
  }
  (void)CloseHandle(process);
  return exit_code == STILL_ACTIVE ? 1 : 0;
}
