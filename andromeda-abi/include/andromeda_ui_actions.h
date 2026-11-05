#ifndef ANDROMEDA_UI_ACTIONS_H
#define ANDROMEDA_UI_ACTIONS_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @file @brief Optional render-owner dispatch for plugin-owned UI actions. */

#define AN_UI_ACTIONS_NAMESPACE "ui.actions"
#define AN_UI_ACTIONS_MAJOR 1u
#define AN_UI_ACTIONS_MINOR 0u
#define AN_UI_ACTIONS_TAG UINT64_C(0x414e554941435431)

/**
 * @brief Plugin-owned callback delivered before that plugin's frame callback.
 *
 * The frame and scope tokens are borrowed for this synchronous call. The host
 * retains the borrowed `user` pointer until callback admission is closed; the
 * plugin must keep it valid through callback quiescence, including callbacks
 * delivered on different OS threads. Userdata and callback-reachable state
 * must support serialized handoffs; thread-affine resources must not be used
 * or destroyed incompatibly. Invalid use may be undefined behavior; the host
 * does not detect or repair it. The callback is not admitted after stop,
 * revocation, or quarantine.
 */
typedef AnStatus (AN_CALL *AnUiActionFn)(
    uint64_t frame_token, uint64_t scope_token, void *user);

/**
 * @brief Register the optional main/config callbacks for one plugin session.
 *
 * Register once during start, before session activation. At least one callback
 * and `user` must be non-NULL. `user` remains plugin-owned; the host closes
 * callback admission automatically when the session stops or is revoked.
 * Registration does not require or provide a stable old render thread or
 * thread-local initialization guarantee.
 */
typedef AnStatus (AN_CALL *AnUiActionsRegisterFn)(
    void *session,
    AnUiActionFn main,
    AnUiActionFn config,
    void *user);

typedef struct AnUiActionsV1 {
    AnHeader header;
    AnUiActionsRegisterFn register_actions;
} AnUiActionsV1;

#ifdef __cplusplus
}
#endif
#endif /* ANDROMEDA_UI_ACTIONS_H */
