# FFXIV Native API Foundation

This is a **partial full-surface foundation**, not whole-API completion. It is pinned to
`aers/FFXIVClientStructs` commit `cbc865fb8a24b434db4437daa565e024e4285f7b` and IR SHA-256
`f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f`.

## Accepted coverage freeze

On 2026-10-24, the user accepted freezing the promoted API at this partial baseline:

| Surface | Emitted / inventoried | Emission coverage |
|---|---:|---:|
| Source types | 3,142 / 3,334 | 94.2% |
| Source members, including fields and constants | 25,498 / 34,712 | 73.5% |
| Native callable bindings | 2,831 / 3,493 | 81.0% |

These are emission counts, not verified semantic equivalence or live-game coverage. The
5,848 promoted generated Rust files are identified by `promoted-foundation.json` below.
Unimplemented declarations, helpers, templates, and bindings remain explicitly unsupported;
exhaustive API parity is no longer a prerequisite for the current adapter work. Do not promote
additional coverage without a separate scope decision. Runtime routing behind existing bindings
may change, with its artifact hashes and evidence updated after validation.

The current scope is adapter integration and multi-version support. Version selection, binding
contracts, call admission, module retention, and hook lifecycle must be game-independent;
FFXIV-specific signatures, schemas, projections, and behavior remain adapter-owned. A compatible
new game build should require profile data and evidence, not another adapter implementation.

## Phase 4 native transport — bounded acceptance (2026-10-25)

Gate 4 attempt 2 accepted the bounded implementation on 2026-10-25. It generates C headers and C++ typed shims/function
tables from the same IR as the Rust API. It publishes `game.ffxiv.native` major
1, minor 0 through the generic `AnNativeApiV1` transport, using adapter-owned
opaque contexts and versioned interface/schema contracts. Game-specific
declarations and metadata remain generated per game.

The accepted implementation covers all 2,831 frozen descriptors: 2,824 lowerable rows and 7
explicitly unsupported callback registrations. The frozen foundation coverage
is unchanged. Generated hooks provide 2,714 on-demand typed bindings; 117
entries are classified as static data and are not C callback support. Schema
compatibility, admission, and module/callback lifetime rules remain enforced;
the seven callback registrations are describable but never retained or invoked.
The C/C++ fixtures demonstrate calls across two profiles, negotiation, and
stale/unknown-context rejection. This is bounded Phase 4 acceptance, not a
claim of live-game injection, safe unload, full parity, or MSVC execution; the
separately reviewed profile still requires exact executable identity and
matching authoritative source metadata.

The promoted runtime catalog is selected only for the exact reviewed executable
identity and the matching authoritative pinned `FFXIVClientStructs` source
profile. The adapter remains profile-gated: unchanged per-call ABI, route,
receiver, generation, module, and address checks apply, and unresolved or
ambiguous routes fail closed. This does not claim live FFXIV injection, native
Windows/game smoke execution, or full parity.

### Deferred validation: MSVC-C-CLIENT-VALIDATION

- [ ] Configure MSVC headers/runtime and compile both C11 and C++17 generated-header
  clients. Current evidence covers GNU/Wine execution and MSVC Rust test-graph
  compilation only. Gate 4 accepted this bounded toolchain limitation; it is not
  full cross-toolchain validation or MSVC execution evidence.

The initial parent matrix covered 227 Wine tests and 4/4 C11/C++17 client/profile
cases. Remediation reran 90 affected Wine tests and the 4 client/profile cases;
137 unchanged runtime/common/native/bootstrap tests were reused and were not
claimed as rerun. The MSVC C/C++ client-validation follow-up remains unchecked.

## Namespace map

The promoted generated tree is separately owned at
`andromeda-ffxiv-api/src/native/generated/`:

```text
application  client  common  component  havok  interop  shader  sqex  std
```

`native/mod.rs` registers each root with a relative `#[path]`, preserving generated
`crate::native::<namespace>` paths. Generated layout assertions are registered under the native
test configuration. The game-independent `andromeda-native` crate owns execution and binding
contracts; `native/support` preserves compatibility reexports. Maintained native STD operations
remain separate from generated records included from `native/generated/std/`.

## Safety and ownership

Native addresses are `u64`; callers copy bytes into owned storage and do not cast live addresses to
Rust references. Generated callable wrappers are `unsafe`, Win64-specific, and do not provide a
safe registration façade. Callback code, state, userdata, and backing modules must remain valid
through every later native use, including uses after registration returns. Retained registrations
must be explicitly unregistered and quiescent before release; callbacks must not unwind across the
ABI boundary.

The transport treats native addresses as explicitly unsafe in-process values.
Context and session checks authorize an operation, but do not prove object-pointer
provenance, object lifetime, exclusivity, or thread affinity. `copy_from_native`
is bounded by `CommonServices` and copies bytes into caller-owned storage; it is
not an object capability or lifetime proof. Trusted native code remains able to
crash or corrupt the process.

Descriptor declarations are not native data values. Descriptor-valued arrays use verified byte
transport when an extent and stride are known; otherwise the getter remains pending or raw. Large
copy transports do not imply heap safety. Descriptors, copy-only transports, unresolved aggregates,
and opaque records are not automatically eligible for by-value ABI calls. Allocator policies and
element strides are never blanket-mapped between generated STD records and the canonical vector.

## Known gaps retained by the freeze

The accepted foundation inventory records 3,142 emitted and 191 rejected source types,
25,498 emitted and 9,110 rejected source members, plus additional helper, template, callable,
semantic-layout, and proof gaps. Generated output is therefore useful public partial coverage, not
semantic parity with the pinned library. The compact binding manifest is
`scripts/ffxiv-api-coverage/promoted-foundation.json`; it hashes each promoted Rust file to the
pinned IR and records the accepted descriptor-array and callback-contract proofs.

The FFXIV adapter remains build-gated by exact executable identity and matching
authoritative source/profile metadata. These declarations do not establish
native Windows injection, live-game correctness, or execution of every
compiled binding; the existing runtime authorization and safety checks remain
required.

## Supersession of the former player placeholder

This generated native namespace supersedes the former game-player placeholder architecture. The
old plugin-facing C table, header, snapshot record, and SDK host extension are historical retired
references only; they are not an alternate view of these declarations and must never be restored as
compatibility shims. The
canonical API is the generated namespace under `native`, including `client::game::control::Control`
and `client::game::object::GameObject`.

Native calls require an adapter-owned, validated `native::support::NativeExecutionContext` created
after exact build/profile admission. The SDK only reexports canonical generated types and this
capability type; it does not construct providers or define a parallel ABI. The frozen coverage
counts, layouts, membership, and generated artifact set above are unchanged by this retirement.
