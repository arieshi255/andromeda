# Plugin repositories and versions

Andromeda repositories need only static HTTP(S) file hosting: one JSON index and
the ZIP files it names. There is no repository server API, required directory
listing, or required filename. This follows Dalamud/Penumbra's hosted-index
pattern, **not** their package format or binary ABI.

## Using repositories

In **Settings → Repositories**, add the direct URL of an index. Adding a URL
persists it and immediately synchronizes metadata. Failed sources remain visible
for retry; **Resync** refreshes configured sources without installing anything.
The URL list is stored in `Andromeda/repositories.json`, separately from host
shortcut/cursor settings.

Use **All Plugins** to choose a release and review installation or an update.
The review lists the root and changed dependency versions and their sources.
Only explicit confirmation downloads packages. A previously unseen plugin ID is
staged immediately after installation and its first activation is queued through
the loader. An update to an already resident ID is different: it may use the
conservative hot-update path only when the host's checks pass and both the old
and new manifests explicitly set `"hot_update": true`; otherwise it is
restart-only. Current callbacks continue using the resident version until the
host completes the applicable transition. Hot-update loading is asynchronous;
if stop, loading, or activation fails, the old DLL remains resident and a
restart is required. No update silently replaces an already-published version.

Removing a repository drops its catalog and invalidates pending reviews. It does
not uninstall its plugins or discard their provenance. Intact selected packages
can still satisfy dependencies without their repository being online. A stale
review, failed sync, conflicting dependency, missing release, or changed active
selection requires a new review rather than silently substituting packages.

Repositories distribute **trusted native code in your process**, not sandboxed
extensions. Use sources you trust. HTTPS is recommended; HTTP is supported with
an unencrypted-transport warning. HTTPS redirects/downloads may not downgrade
to HTTP. SHA-256 verifies an archive against the chosen index; it is **not** a
publisher signature and cannot authenticate an index fetched over HTTP.

## Manifest and dependency contract

Each ZIP includes a root `plugin.json`:

```json
{
  "id": "com.example.overlay",
  "version": "1.2.0",
  "name": "Example Overlay",
  "description": "An overlay using Example Core.",
  "binary": "bin/overlay.dll",
  "logo": "assets/logo.png",
  "abi_major": 1,
  "hot_update": false,
  "required_interfaces": [],
  "dependencies": { "com.example.core": "^1.0.0" }
}
```

- Versions use semantic-version syntax: `1.2.0`, optionally prerelease/build
  metadata, not a Dalamud-style four-part assembly version. Dependency values
  use `semver::VersionReq` syntax, for example `^1.0.0`, `>=1.2.0, <2.0.0`, or
  `=1.4.2`. Prerelease matching follows semver requirements.
- Exactly one selected version exists per ID. Resolution prefers intact selected
  versions, but may change dependencies when needed; retained plugins' reverse
  requirements must still hold. Cycles, missing dependencies, incompatible
  requirements and ambiguous repository ownership fail with diagnostics.
- Plugin IDs use lowercase ASCII letters/digits with internal `.`, `-`, or `_`;
  start/end with a letter/digit. Windows reserved names and unsafe paths are
  rejected. Use forward-slash relative paths within the package.
- A dependency must successfully become Active before a dependent's exported
  entry/start callbacks. Losing or disabling a dependency stops further dependent
  callbacks, including transitive dependents; modules remain resident. This does
  not make arbitrary `DllMain` work safe or create a cross-plugin symbol API.
  Keep plugin initialization in entry/start, not `DllMain`.
- Dependency declarations grant no interfaces, native execution contexts, or
  plugin-message routes. Versioned manifest/binary paths remain part of the
  existing installation-identity authorization boundary; grants are not copied
  from an old version.
- `hot_update` defaults to `false`, preserving restart-only updates and backwards
  compatibility with manifests that omit the field. For an update to an
  already resident plugin, both the old and new manifests must explicitly set
  it to `true`. The host also requires an audited single-DLL package on both
  sides: a package containing any companion/private DLL is restart-only. The
  plugin must promise that stop synchronously retires every owned worker,
  callback, hook, and other process-facing resource before returning. Hot
  update is admitted only when there are no active or pending dependents, and
  these are host checks, not a proof of native-code safety or state
  compatibility. The old DLL is retained resident; it is not unloaded and no
  plugin state is migrated. Replacement loading is asynchronous, and a stop,
  load, or activation failure leaves restart required. Existing `richpresence`
  and `discordbridge` packages remain restart-only and must not enable this
  opt-in.
- Optional `games` and logo metadata work as described in the
  [developer guide](plugin-developer.md#plugin-logos-and-supported-games).

## Static index format

An index is a JSON object with `schema_version: 1` and a `plugins` array. Each
release contains the complete manifest fields, plus an explicit `download_url`
and the archive's 64-hex-character `sha256`:

```json
{
  "schema_version": 1,
  "plugins": [
    {
      "id": "com.example.core",
      "version": "1.0.0",
      "name": "Example Core",
      "binary": "core.dll",
      "abi_major": 1,
      "hot_update": false,
      "dependencies": {},
      "download_url": "https://files.example.org/core-1.0.0.zip",
      "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
    },
    {
      "id": "com.example.overlay",
      "version": "1.2.0",
      "name": "Example Overlay",
      "description": "An overlay using Example Core.",
      "binary": "bin/overlay.dll",
      "logo": "assets/logo.png",
      "abi_major": 1,
      "required_interfaces": [],
      "dependencies": { "com.example.core": "^1.0.0" },
      "download_url": "https://files.example.org/overlay-1.2.0.zip",
      "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
    }
  ]
}
```

The example URLs and zero digests are placeholders: replace them with your
hosted ZIP URLs and the output of `sha256sum <package.zip>`. Host the index at
any HTTP(S) URL, such as a raw GitHub file, a release attachment, or a static
web server. URLs may not contain credentials or fragments. No URL path is
derived from the repository URL.

Multiple versions of an ID may be listed in one index; duplicate ID/full-version
entries are rejected. Publishing another repository claiming an ID does not
silently take ownership of installed packages. Do not mutate a release's ZIP
after publishing it: publish a new version instead. Archived manifest fields
must agree semantically with the index, including versions, interfaces, game
constraints and dependency requirements.

## Package and installed layout

The ZIP must contain `plugin.json` at its root, **without a wrapper folder**:

```text
plugin.json
bin/overlay.dll
bin/private-support.dll
assets/logo.png
```

Private native DLL imports are resolved using the selected plugin DLL's own
directory and Windows default search directories; no process-global search path
is changed. Put imported private DLLs beside the importing DLL.

Installed files live outside the checkout:

```text
<config_dir>/Andromeda/
  repositories.json
  plugins/
    active.json
    com.example.overlay/
      1.2.0/
        plugin.json
        .installed.json
        bin/overlay.dll
        bin/private-support.dll
        assets/logo.png
      1.3.0/
        ...
```

`active.json` atomically selects the whole dependency graph. `.installed.json`
is a host-owned artifact/provenance receipt. Neither is a package-authored file;
do not hand-author receipts or select arbitrary directories. The loader never
chooses a version merely because its folder sorts highest, and ignores staging
and inactive versions. Failed transactions leave the old selection unchanged;
unselected directories can remain after a failure but are not loaded.

ZIPs are limited to 64 MiB input, 256 MiB expanded content and 2,048 entries.
Indices are limited to 4 MiB and 512 releases per repository; at most 32 sources
can be configured. Path traversal, drive/ADS/device paths, case-insensitive
duplicate files, symlink entries, package-authored receipts and existing
reparse/symlink paths at or below the configured plugin-store root are rejected.
Host-managed ancestors above that root may be links, including Proton's
`users/steamuser` profile alias. Store transactions use an OS lock
and reject plans based on an out-of-date active selection. These checks assume
a trusted local store; they are not race-proof against hostile concurrent local
filesystem mutation or a guarantee of power-loss durability.

Legacy flat `<plugins>/*.json` manifests remain a compatibility/development
path, not the managed storage format. Unversioned legacy plugins cannot satisfy
version requirements. A flat manifest with a managed ID blocks installation;
after quitting all host processes, move that legacy installation out of the
discovery root before installing the managed version. No existing files are
automatically migrated or deleted. An unreadable active-selection file fails
closed, rather than loading a possibly conflicting legacy copy.

## Controlled verification

The normal Windows GNU/Wine unit suites separately exercise static HTTP sync,
metadata-only review, dependency resolution, hash/ZIP checks, transaction
rollback, stale-plan rejection, selected-version discovery and callback gating.
They do not establish live-game injection or publisher trust.

A separate ignored test loads an **original local C fixture**, including a
private companion DLL, from an installed version directory. From the repository
root, using the existing MinGW compiler and Wine:

```sh
mkdir -p /tmp/opencode/plugin-repositories-native-fixture
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -static-libgcc \
  scripts/plugin-package-fixtures/support.c \
  -Wl,--out-implib,/tmp/opencode/plugin-repositories-native-fixture/libpackage_support.a \
  -o /tmp/opencode/plugin-repositories-native-fixture/package_support.dll
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -static-libgcc \
  -Iandromeda-abi/include scripts/plugin-package-fixtures/plugin.c \
  -L/tmp/opencode/plugin-repositories-native-fixture -lpackage_support \
  -o /tmp/opencode/plugin-repositories-native-fixture/package_fixture.dll
ANDROMEDA_PACKAGE_FIXTURE_DIR="$(winepath -w /tmp/opencode/plugin-repositories-native-fixture)" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all \
cargo test -p andromeda-lib --lib --offline \
  plugins::loader::tests::native_package_tests::selected_package_loads_real_native_dll_and_its_private_dependency \
  -- --ignored --exact --nocapture --test-threads=1
```

Acceptance requires one passing test **and** `NATIVE_PACKAGE_BODY_DONE` in its
output. Fixture setup is mandatory, not a successful zero-test/early-return
path. The fixture preserves its owned Windows temp store because loaded DLLs
remain resident. This gate proves controlled DLL loading and observable native
entry/start/frame/stop under Wine, not native Windows/game deployment safety.

The single-DLL hot-update gate uses `scripts/plugin-package-fixtures/hot_update.c`:

```sh
mkdir -p /tmp/opencode/plugin-repositories-hot-update-fixture
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -static-libgcc \
  -Iandromeda-abi/include scripts/plugin-package-fixtures/hot_update.c \
  -o /tmp/opencode/plugin-repositories-hot-update-fixture/package_hot_update_fixture.dll
ANDROMEDA_PACKAGE_FIXTURE_DIR="$(winepath -w /tmp/opencode/plugin-repositories-hot-update-fixture)" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all \
cargo test -p andromeda-lib --lib --offline \
  plugins::loader::tests::native_package_tests::managed_package_hot_update_loads_distinct_native_versions_and_callbacks \
  -- --ignored --exact --nocapture --test-threads=1
```

Acceptance requires one passing test and `NATIVE_PACKAGE_HOT_UPDATE_DONE` in its
output. This gate proves the controlled two-version single-DLL replacement
fixture and callback observations under Wine; it is not native Windows or
game-deployment safety evidence.

## Publishing a repository

After building a plugin, stage `plugin.json` and its payload files without a
wrapper directory, then package and index them with the standard-library
helpers:

```sh
python3 scripts/package-plugin.py path/to/staged-plugin path/to/repository \
  --base-url https://example.org/plugins/
# The command writes the ZIP and refreshes repo.json. Regeneration is also available independently:
python3 scripts/generate-plugin-repo.py path/to/repository \
  --base-url https://example.org/plugins/
```

The package command writes `<id>-<version>.zip` and refreshes `repo.json`; the
index command writes `repo.json` (or use `--output` for another path). Both
commands validate the managed manifest and archive safety limits before
publishing output.
