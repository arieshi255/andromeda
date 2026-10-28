#include <stdint.h>
#include <andromeda_lifecycle.h>

static uint64_t callback_count;
static uint64_t callback_sequence;
static uint64_t callback_cookie_before;
static uint64_t callback_cookie_after;
static uint32_t callback_header_size;
static uint32_t callback_cancel_flags;
static AnSubscription subscription;
static const AnLifecycleV1 *lifecycle_table;
static void *lifecycle_session;
static uint64_t cookie = UINT64_C(0x1122334455667788);

static AnStatus AN_CALL fixture_callback(void *userdata, const AnLifecycleStateV1 *state) {
    uint64_t *known_cookie = (uint64_t *)userdata;
    AnSubscriptionStateV1 output;

    if (known_cookie != &cookie || state == 0 || *known_cookie != UINT64_C(0x1122334455667788)) {
        return -11;
    }
    callback_cookie_before = *known_cookie;
    callback_count += 1;
    callback_sequence = state->sequence;
    callback_header_size = state->header.struct_size;
    if (lifecycle_table->unsubscribe(lifecycle_session, subscription, &output, (uint32_t)sizeof(output)) != 0) {
        return -11;
    }
    callback_cancel_flags = output.flags;
    callback_cookie_after = *known_cookie;
    return 0;
}

__attribute__((dllexport)) AnStatus lifecycle_fixture_run(const AnLifecycleV1 *table, void *session) {
    if (table == 0 || session == 0 || table->subscribe == 0) {
        return -1;
    }
    lifecycle_table = table;
    lifecycle_session = session;
    return table->subscribe(session, fixture_callback, &cookie, &subscription, (uint32_t)sizeof(subscription));
}

__attribute__((dllexport)) uint32_t lifecycle_fixture_observe(const AnLifecycleV1 *table) {
    if (table == 0 || callback_count != 1 || callback_sequence != 2 ||
        callback_cookie_before != UINT64_C(0x1122334455667788) ||
        callback_cookie_after != UINT64_C(0x1122334455667788) ||
        callback_cancel_flags != AN_SUBSCRIPTION_CLOSED ||
        callback_header_size != (uint32_t)sizeof(AnLifecycleStateV1)) {
        return 0;
    }
    return 1;
}

__attribute__((dllexport)) AnStatus lifecycle_fixture_cleanup(const AnLifecycleV1 *table, void *session) {
    AnSubscriptionStateV1 output;
    if (table == 0 || session == 0 || table->quiescence == 0 || table->release == 0) {
        return -1;
    }
    if (table->quiescence(session, subscription, &output, (uint32_t)sizeof(output)) != 0 || output.flags != 3) {
        return -11;
    }
    return table->release(session, subscription);
}
