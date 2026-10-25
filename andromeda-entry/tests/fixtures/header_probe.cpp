#include "andromeda_entry.h"

int main() {
  static_assert(sizeof(AndromedaStatus) == 16);
  static_assert(alignof(AndromedaStatus) == 4);
  return 0;
}
