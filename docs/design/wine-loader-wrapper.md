# Wine loader wrapper — Step 3 contract

Status: approved and committed as `cc6b4a5`. The user authorized Step 4 and
deferred potential UMU/Proton integration to that step. This document records
the accepted direct-Wine scope; it does not itself claim new backend support.

Step 2 was approved and committed as `b73e48f`. This step wraps that Windows
loader; it does not change injection, bootstrap status, capture arming, or the
Step 1 ABI. All Rust targets remain in `andromeda-entry`; add no Cargo project.

Implement a Python-standard-library executable under `andromeda-entry/scripts/`:

```text
andromeda-loader-wine.py --wine ABS_WINE --prefix ABS_PREFIX
  --loader ABS_LOADER_EXE --bootstrap ABS_BOOTSTRAP_DLL
  [--cwd ABS_DIR] [--timeout-ms N] -- ABS_TARGET_EXE [ARG...]
```

Require explicit existing absolute paths: executable Wine binary, existing Wine
prefix, existing loader/bootstrap/target files, optional existing working
directory. No runtime/prefix autodetection, PATH fallback, Wine downloads,
wineboot, registry edits, file staging, launcher configuration, DLL overrides,
proxy replacement, game launch during tests, or authentication handling.

Clone the inherited environment and set only WINEPREFIX to the explicit prefix.
Preserve graphics/runtime variables, working directory and launch arguments.
Convert only loader/bootstrap/target/explicit cwd path operands by invoking
`winepath.exe -w` through the selected Wine executable and prefix, never a
winepath executable selected from PATH. Conversion is bounded and must produce
one valid absolute Windows path. Fail closed on conversion errors or malformed
output. Target arguments are opaque: do not split, rejoin, shell-expand, rewrite
paths in, or log them. Require `--` before the target.

After validation/conversion, replace the wrapper process with the exact Wine
command using an argument vector and `execve`, not a shell or a new supervisor.
This naturally preserves the loader's exit status and leaves signals/lifecycle
with Wine and the existing loader; do not claim a new safe cancellation policy.
Do not introduce a competing timeout that kills an initializing loader. The
existing `--timeout-ms` applies to Windows loader startup. Conversion timeouts
occur before any target launch. Errors must not echo target arguments, inherited
environment values, or converter stdout/stderr that could contain secrets.

The default target cwd remains the Windows loader's inherited cwd. Optional
`--cwd` explicitly selects another directory. Help can describe usage but must
not dump the command line on invalid input. Do not add a dry-run mode that
prints authentication arguments.

## Evidence ownership

- Implementation specialist: wrapper and deterministic mock-Wine tests under
  `andromeda-entry/tests/wine-wrapper/`; cover exact executable/prefix/environment,
  path conversions, preserved argument vector, exec/PID/exit behavior, invalid
  paths/options, converter failure/timeout/malformed output, and redacted errors.
- Parent: inspect artifacts and independently run tests. Then reuse the existing
  controlled entry fixture through this wrapper with a dedicated prefix, plus a
  fail-positive mutation control. No real FFXIV or XLCore configuration needed.

Use standard library only and preserve evidence under `target/early-launch-loader/`.
The exact runtime/prefix are provided by a future launcher integration, not
discovered by reading XLCore credentials. Step 4 remains unstarted. Pause for
review after Step 3 verification; do not commit it without approval.

## Usage

Supply the exact Wine executable and existing prefix chosen by the launcher.
Do not substitute the system Wine or default prefix when using an XLCore setup.
No automatic XLCore settings discovery is implemented in this step.

Only direct Wine invocation is currently supported and validated. `umu-run` and
the Proton launcher are not interchangeable with the `--wine` executable: their
launch verbs, environment preparation, prefix conventions and container path
mapping require explicit integration and controlled tests. Invoking Proton's
internal Wine binary directly bypasses that setup and is not evidence of Proton
support. The Windows loader itself may be usable within a correctly prepared
runtime, but that has not been validated here.

```sh
python3 andromeda-entry/scripts/andromeda-loader-wine.py \
  --wine "$WINE_BINARY" --prefix "$WINE_PREFIX" \
  --loader "$WINDOWS_LOADER_EXE" --bootstrap "$BOOTSTRAP_DLL" \
  --cwd "$TARGET_DIRECTORY" --timeout-ms 30000 -- "$TARGET_EXE" "$ARGUMENT"
```

All path operands above are absolute Linux filesystem paths. `$ARGUMENT` stands
for an opaque target argument, not a shell command or a credential to print.
Pass additional arguments as separate, quoted shell arguments. The wrapper
converts only its explicit path operands; arguments already intended for the
target remain unchanged.

The prefix must already contain `system.reg`, `user.reg`, `dosdevices/` and
`drive_c/windows/system32/`. Validation checks their existence/type without
reading registry contents. Path conversion uses the selected runtime's
`C:\windows\system32\winepath.exe` and has a five-second timeout per operand.
After conversion the wrapper replaces itself with Wine; there is no surviving
wrapper supervisor. Native loader cancellation behavior is unchanged.

Only wrapper-generated diagnostics are sanitized. Wine and the target may emit
their own logs according to the inherited environment; the wrapper deliberately
does not override their debug settings. Wine itself can update runtime state in
the selected existing prefix, even though the wrapper does not initialize or
configure prefixes.

## Verification notes

Deterministic tests run with:

```sh
python3 -m unittest discover -s andromeda-entry/tests/wine-wrapper -p 'test*.py'
```

The real Wine check is `scripts/check-entry-wine-wrapper.sh`. In this session,
fresh fixture preparation reached its bounded wineboot timeout; it was not
retried as a loader failure. Verification instead reuses the approved Step 2
fixture bundle (unchanged native loader code) through the script's explicit
`--prepared` option. That mode does not build, initialize a prefix, or rewrite
fixture configuration. The fixture exercises actual conversion/launch, exit 23
and ordered bootstrap proof; a fake-ready bootstrap must instead produce the
child's payload-count failure and exit 31. Invalid prefixes are rejected before
launch. This proves the wrapper with the selected system Wine and controlled
prefix, not a real XLCore installation or live FFXIV.

Parent evidence is under `target/early-launch-loader/wine-wrapper-parent/`:
14 deterministic tests passed, as did the real Wine positive, invalid-prefix
and fake-ready mutation checks. Help, shell syntax, formatting, architecture
and diff checks passed. No Rust/Cargo files changed in Step 3; the native loader
and compilation evidence from `b73e48f` remain unchanged. No game installation,
XLCore configuration, proxy DLL, or launcher integration was modified.
