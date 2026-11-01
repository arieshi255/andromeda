/* Independent native consumer of the generic game.commands v1 service. */
#include "../../andromeda-abi/include/andromeda_commands.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>

_Static_assert(sizeof(AnCommandSubscription) == 32, "command handle ABI");
_Static_assert(sizeof(AnCommandInvocationV1) == 48, "command invocation ABI");
_Static_assert(sizeof(AnCommandsV1) == 48, "commands table ABI");
_Static_assert(offsetof(AnCommandInvocationV1, token) == 16, "command token offset");
_Static_assert(offsetof(AnCommandInvocationV1, arguments) == 32, "command arguments offset");
_Static_assert(offsetof(AnCommandsV1, release) == 40, "commands release offset");

static const AnCommandsV1 *API;
static void *SESSION_CONTEXT;
static AnCommandSubscription COMMAND_HANDLE;
static _Atomic uint64_t CALLBACKS, ERRORS;
static _Atomic uint64_t TOKEN_BYTES, ARGUMENT_BYTES;
static _Atomic uint64_t CALLBACK_TID;

static const uint8_t EXPECTED_TOKEN[] = "mixed_token";
static const uint8_t EXPECTED_ARGUMENTS[] = "  exact bytes: [a=b]  ";

static AnStatus AN_CALL callback(void *user, const AnCommandInvocationV1 *invocation) {
  (void)user;
  atomic_fetch_add(&CALLBACKS, 1);
  atomic_store(&CALLBACK_TID, GetCurrentThreadId());
  if (!invocation || invocation->header.struct_size != sizeof(*invocation) ||
      invocation->header.major != AN_COMMANDS_MAJOR || invocation->header.minor != AN_COMMANDS_MINOR ||
      invocation->reserved ||
      invocation->token.len != sizeof(EXPECTED_TOKEN) - 1 ||
      invocation->arguments.len != sizeof(EXPECTED_ARGUMENTS) - 1 ||
      !invocation->token.ptr || !invocation->arguments.ptr ||
      memcmp(invocation->token.ptr, EXPECTED_TOKEN, sizeof(EXPECTED_TOKEN) - 1) != 0 ||
      memcmp(invocation->arguments.ptr, EXPECTED_ARGUMENTS, sizeof(EXPECTED_ARGUMENTS) - 1) != 0) {
    atomic_fetch_add(&ERRORS, 1);
    return AN_STATUS_FAULT;
  }
  atomic_store(&TOKEN_BYTES, invocation->token.len);
  atomic_store(&ARGUMENT_BYTES, invocation->arguments.len);
  return AN_OK;
}

/* The host owns publication and session context; this consumer deliberately
 * obtains the table through the normal plugin host query path. */
__declspec(dllexport) AnStatus commands_client_begin(const AnHostV1 *host) {
  if (!host || host->header.struct_size != sizeof(*host) || host->header.major != AN_ABI_MAJOR ||
      host->header.minor != AN_ABI_MINOR || !host->session_context || !host->query_interface)
    return AN_STATUS_VERSION;

  const void *output = NULL;
  AnStatus status = host->query_interface(
      host->session_context,
      (AnStr){(const uint8_t *)AN_COMMANDS_NAMESPACE, sizeof(AN_COMMANDS_NAMESPACE) - 1},
      AN_COMMANDS_MAJOR,
      0,
      sizeof(AnCommandsV1),
      &output);
  if (status != AN_OK || !output) return status == AN_OK ? AN_STATUS_NOT_FOUND : status;

  const AnCommandsV1 *api = (const AnCommandsV1 *)output;
  if (api->header.struct_size != sizeof(*api) || api->header.major != AN_COMMANDS_MAJOR ||
      api->header.minor != AN_COMMANDS_MINOR || !api->register_command || !api->unregister ||
      !api->quiescence || !api->release)
    return AN_STATUS_VERSION;

  API = api;
  SESSION_CONTEXT = host->session_context;
  atomic_store(&CALLBACKS, 0);
  atomic_store(&ERRORS, 0);
  atomic_store(&TOKEN_BYTES, 0);
  atomic_store(&ARGUMENT_BYTES, 0);
  atomic_store(&CALLBACK_TID, 0);

  /* Registration must copy its token: the stack spelling is overwritten as
   * soon as the call returns, while dispatch must provide the lowercase form. */
  char token[] = "MiXeD_ToKeN";
  status = API->register_command(
      SESSION_CONTEXT,
      (AnStr){(const uint8_t *)token, sizeof(token) - 1},
      callback,
      NULL,
      &COMMAND_HANDLE,
      sizeof(COMMAND_HANDLE));
  memset(token, 'x', sizeof(token) - 1);
  return status;
}

__declspec(dllexport) void commands_client_probe(uint64_t *out) {
  out[0] = atomic_load(&CALLBACKS);
  out[1] = atomic_load(&ERRORS);
  out[2] = atomic_load(&TOKEN_BYTES);
  out[3] = atomic_load(&ARGUMENT_BYTES);
  out[4] = atomic_load(&CALLBACK_TID);
}

__declspec(dllexport) AnStatus commands_client_end(void) {
  if (!API || !SESSION_CONTEXT) return AN_STATUS_REVOKED;
  AnSubscriptionStateV1 state;
  AnStatus status = API->unregister(SESSION_CONTEXT, COMMAND_HANDLE, &state, sizeof(state));
  if (status != AN_OK || state.flags != (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT))
    return AN_STATUS_FAULT;
  return API->release(SESSION_CONTEXT, COMMAND_HANDLE);
}
