#ifndef ANDROMEDA_FFXIV_INTERCEPTION_H
#define ANDROMEDA_FFXIV_INTERCEPTION_H
#include "andromeda_interception.h"
#define AN_FFXIV_CLASS_CHANGE_PRESENTATION UINT64_C(0x4646584956434c31)
/* Native UIModuleInterface.ShowTextClassChange presentation only; this is not
 * the ClientState ClassJobChanged notification. PRE permits scalar mutation
 * and suppression; POST is read-only. Normal native API obligations apply. */
typedef struct AnFfxivClassChangePresentationV1 {
  uint32_t class_job_id;
} AnFfxivClassChangePresentationV1;
#endif
