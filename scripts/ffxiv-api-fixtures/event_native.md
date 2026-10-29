# Event native-call fixture

This fixture exercises the actual selected `Framework.Instance`, `Framework.Tick`
and `AgentModule.GetAgentByInternalId` wrappers, plus the unchanged shipping
`LogoutCallbackInterface.OnLogout` implementation item. Independent C callees
record their receivers, arguments and counters. The test uses the generated
original-address lobby base conversion, not its by-value field getter.

Use a **fresh, complete emitted candidate crate**, not a minimal substitute.
The current candidate emitter must contain the nullable-static-accessor fix.
Reuse the project's verified compiler, local dependency cache and Wine prefix:

```sh
python3 scripts/ffxiv-api-fixtures/run-event-native.py \
  --rust-root target/plugin-lifecycle/phase3-generator/event-native/candidate/rust \
  --out /tmp/opencode/andromeda-event-native/run \
  --cargo-target target/plugin-lifecycle/phase3-generator/inherited-base-recovery/cargo-target-gnu-final3 \
  --wine-prefix target/ffxiv-profile-digest-fix/wineprefix
```

The candidate needs its matching existing Cargo.lock. This runner adds tests to
that scratch crate and refuses automatic reruns. It does not create a new Cargo
project, fetch dependencies, change shipping metadata/profiles or launch a game.
The copied shipping metadata is byte-preserved; only the selected fixture
profile is used for calls. Original signature-follow and virtual-slot rules are
exercised against deterministic fixture signature regions, not a game scan.

Evidence requires the exact test to pass **and** emit `EVENT_NATIVE_BODY_DONE`.
A separate wrong-filter run must produce zero tests and fail that evidence
predicate. Commands, environment overrides, source/binary hashes, raw output and
exits are archived in `--out`. The single GNU build has a 350-second process
deadline; Wine runs are separately bounded. Full generated layout assertions
remain enabled. No MSVC or native Windows execution is implied.

Lifetime follows Dalamud's practical native-caller assumptions: use original
pointers synchronously in the callback and reacquire on the next callback. The
C fixture owns these lifetimes and deliberately replaces the singleton between
callbacks. Its explicit lifetime/thread checks are **test oracles**, not a new
production lifetime tracker or proof that the generic native context can detect
arbitrary object destruction. Production event setup, the complete receiver
acquisition chain, installed detour chaining and deferred plugin delivery are
separate integration work.
