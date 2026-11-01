#ifndef ANDROMEDA_COMMANDS_H
#define ANDROMEDA_COMMANDS_H

#include "andromeda.h"
#include "andromeda_lifecycle.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @file @brief Synchronous, session-owned `game.commands` interface. */

#define AN_COMMANDS_NAMESPACE "game.commands"
#define AN_COMMANDS_MAJOR 1u
#define AN_COMMANDS_MINOR 0u
#define AN_COMMANDS_TAG UINT64_C(0x414e434f4d4d4431)
#define AN_COMMANDS_MAX_TOKEN_LEN 64u
#define AN_COMMANDS_RESERVED_TOKEN "andromeda"

/**
 * @brief Generation-checked handle for one command registration.
 *
 * The handle is owned by the caller, but its native registration storage is
 * released only after the registration is closed and quiescent.
 */
typedef struct AnCommandSubscription {
    uint64_t interface_tag;
    uint64_t owner_generation;
    uint64_t session_generation;
    uint32_t slot;
    uint32_t generation;
} AnCommandSubscription;

/**
 * @brief Invocation record passed synchronously to a registered callback.
 *
 * `token` and `arguments` are borrowed spans and are valid only until the
 * callback returns.  The callback must copy any bytes it needs later.
 */
typedef struct AnCommandInvocationV1 {
    AnHeader header;
    uint32_t reserved;
    AnStr token;
    AnStr arguments;
} AnCommandInvocationV1;

/**
 * @brief Handle one command on the native thread that performed dispatch.
 * @param userdata Registration-owned opaque value supplied at registration.
 * @param invocation Borrowed invocation record valid until callback return.
 * @return `AN_OK` to consume the command.  Any other status, including a
 *         callback fault, faults and closes the owning session; the dispatch
 *         is then unhandled.
 */
typedef AnStatus (AN_CALL *AnCommandCallback)(
    void *userdata,
    const AnCommandInvocationV1 *invocation);
/**
 * @brief Synchronously register a command callback and reserve its token.
 * @param session Session-owned opaque context.
 * @param token One to `AN_COMMANDS_MAX_TOKEN_LEN` canonical ASCII bytes from
 *        `[A-Za-z0-9_-]`; comparison is ASCII case-insensitive and the token
 *        is copied by the host.
 * @param callback Callback invoked synchronously on the dispatching native
 *        caller thread.
 * @param userdata Opaque value passed back to `callback`; the host does not
 *        free it.
 * @param[out] out_subscription Caller-owned registration handle storage.
 * @param capacity Capacity of `out_subscription` in bytes.
 * @return `AN_OK` with a handle, or an error such as
 *         `AN_STATUS_AMBIGUOUS` for an existing process-wide reservation or
 *         `AN_STATUS_INVALID_ARGUMENT` for the reserved `andromeda` token.
 */
typedef AnStatus (AN_CALL *AnCommandRegisterFn)(
    void *session,
    AnStr token,
    AnCommandCallback callback,
    void *userdata,
    AnCommandSubscription *out_subscription,
    uint32_t capacity);
/**
 * @brief Close or observe a command registration without waiting.
 *
 * This type is used by both `AnCommandsV1::unregister` and
 * `AnCommandsV1::quiescence`.  `unregister` closes admission to new
 * callbacks; an already admitted callback may still be running.  `quiescence`
 * only reports the current flags.  Neither operation blocks waiting for a
 * callback; callers repeat quiescence until `AN_SUBSCRIPTION_QUIESCENT` is
 * present, then call release.
 * @param session Session-owned opaque context.
 * @param subscription Registration handle.
 * @param[out] out_state Caller-owned state output.
 * @param capacity Capacity of `out_state` in bytes.
 * @return `AN_OK` with the current closed/quiescent flags, or a handle/session
 *         status.
 */
typedef AnStatus (AN_CALL *AnCommandCleanupFn)(
    void *session,
    AnCommandSubscription subscription,
    AnSubscriptionStateV1 *out_state,
    uint32_t capacity);
/**
 * @brief Release closed and quiescent command-registration storage.
 * @param session Session-owned opaque context.
 * @param subscription Registration handle.
 * @return `AN_OK` only after both closed and quiescent state has been
 *         observed; `AN_STATUS_NOT_READY` otherwise.
 */
typedef AnStatus (AN_CALL *AnCommandReleaseFn)(
    void *session,
    AnCommandSubscription subscription);

/**
 * @brief Host-owned command service table.
 *
 * Token reservations are process-wide, including pending plugin starts.
 * Closing a busy registration retains its name until callback quiescence;
 * once it is closed and quiet, another registration may reserve the name even
 * before the old handle is released.  The spelling `andromeda` is reserved
 * for host/adapter use and cannot be registered by a plugin.
 */
typedef struct AnCommandsV1 {
    AnHeader header;
    AnCommandRegisterFn register_command;
    AnCommandCleanupFn unregister;
    AnCommandCleanupFn quiescence;
    AnCommandReleaseFn release;
} AnCommandsV1;

/**
 * @brief v1.0 command rules.
 *
 * Registration is synchronous and may occur during plugin start.  Dispatch
 * considers only activated sessions, invokes callbacks on the native caller's
 * thread, and never invokes callback code under the registry lock.  Callback
 * spans are borrowed until return.  A non-OK callback status faults and closes
 * its owning session; it does not count as a consumed command.
 */

#ifdef __cplusplus
}
#endif
#endif
