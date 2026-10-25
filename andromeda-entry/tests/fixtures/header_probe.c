#include "andromeda_entry.h"

int main(void) {
  return (sizeof(AndromedaStatus) == 16 && _Alignof(AndromedaStatus) == 4) ? 0 : 1;
}
