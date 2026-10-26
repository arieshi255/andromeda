#!/usr/bin/env python3
"""Game-neutral runtime handoff for the Windows loader."""

import os
import re
import stat
import sys
from dataclasses import dataclass
from typing import Optional, Sequence


USAGE = (
    "usage: andromeda-launch.py --backend wine|proton|umu --runtime ABSFILE "
    "--loader ABSFILE --bootstrap ABSFILE [backend options] [--cwd ABS_DIR] "
    "[--timeout-ms N] [--verb run|waitforexitandrun] [--foreign-owner REF] "
    "-- ABS_TARGET [ARG ...]"
)
WINDOWS_TIMEOUT_MAX = 0xFFFF_FFFF
PROTON_VERBS = ("run", "waitforexitandrun")
DEFAULT_PROTON_VERB = "waitforexitandrun"
UMU_VERB = "runinprefix"
KNOWN_RUNTIME_REQUIREMENTS = {
    "1391110": "steamrt2",
    "1628350": "steamrt3",
    "4183110": "steamrt4",
}
RUNTIME_PLATFORM_NAMES = {
    "steamrt2": "soldier",
    "steamrt3": "sniper",
    "steamrt4": "steamrt4",
}
MANIFEST_MAX_BYTES = 64 * 1024


class LaunchError(Exception):
    """An expected failure whose public diagnostic contains no input data."""


@dataclass(frozen=True)
class Invocation:
    backend: str
    runtime: str
    loader: str
    bootstrap: str
    cwd: Optional[str]
    timeout_ms: Optional[str]
    foreign_owner: Optional[str]
    prefix: Optional[str]
    compat_data: Optional[str]
    steam_client: Optional[str]
    proton: Optional[str]
    umu_data: Optional[str]
    game_id: Optional[str]
    store: Optional[str]
    verb: str
    target: str
    target_args: Sequence[str]


def _parse(argv: Sequence[str]) -> Invocation:
    if not argv:
        raise LaunchError("invalid invocation")
    try:
        separator = argv.index("--")
    except ValueError as error:
        raise LaunchError("invalid invocation") from error

    options = argv[:separator]
    targets = argv[separator + 1 :]
    values: dict[str, str] = {}
    options_with_values = {
        "--backend",
        "--runtime",
        "--loader",
        "--bootstrap",
        "--cwd",
        "--timeout-ms",
        "--prefix",
        "--compat-data",
        "--steam-client",
        "--proton",
        "--umu-data",
        "--game-id",
        "--store",
        "--verb",
        "--foreign-owner",
    }
    index = 0
    while index < len(options):
        option = options[index]
        if option not in options_with_values or option in values or index + 1 >= len(options):
            raise LaunchError("invalid invocation")
        value = options[index + 1]
        if value == "--" or value.startswith("--"):
            raise LaunchError("invalid invocation")
        values[option] = value
        index += 2

    required = ("--backend", "--runtime", "--loader", "--bootstrap")
    if any(option not in values for option in required) or not targets:
        raise LaunchError("invalid invocation")
    if values["--backend"] not in {"wine", "proton", "umu"}:
        raise LaunchError("invalid invocation")

    timeout_ms = values.get("--timeout-ms")
    if timeout_ms is not None:
        if not re.fullmatch(r"[0-9]+", timeout_ms):
            raise LaunchError("invalid invocation")
        significant = timeout_ms.lstrip("0")
        if len(significant) > 10:
            raise LaunchError("invalid invocation")
        timeout_value = int(significant or "0")
        if timeout_value == 0 or timeout_value > WINDOWS_TIMEOUT_MAX:
            raise LaunchError("invalid invocation")
        timeout_ms = str(timeout_value)

    backend = values["--backend"]
    if backend == "proton":
        verb = values.get("--verb", DEFAULT_PROTON_VERB)
        if verb not in PROTON_VERBS:
            raise LaunchError("invalid invocation")
    elif backend == "umu":
        verb = values.get("--verb", UMU_VERB)
        if verb != UMU_VERB:
            raise LaunchError("invalid invocation")
    else:
        verb = ""
    backend_options = {
        "wine": ("--prefix",),
        "proton": ("--compat-data", "--steam-client"),
        "umu": ("--prefix", "--proton", "--umu-data", "--game-id"),
    }[backend]
    if any(option not in values for option in backend_options):
        raise LaunchError("invalid invocation")
    allowed = {
        "--backend",
        "--runtime",
        "--loader",
        "--bootstrap",
        "--cwd",
        "--timeout-ms",
        "--foreign-owner",
        *backend_options,
    }
    if backend in {"proton", "umu"}:
        allowed.add("--verb")
    if backend == "umu":
        allowed.add("--store")
    if any(option not in allowed for option in values):
        raise LaunchError("invalid invocation")
    foreign_owner = values.get("--foreign-owner")
    if foreign_owner:
        raise LaunchError("foreign controller declared")

    return Invocation(
        backend=backend,
        runtime=values["--runtime"],
        loader=values["--loader"],
        bootstrap=values["--bootstrap"],
        cwd=values.get("--cwd"),
        timeout_ms=timeout_ms,
        foreign_owner=foreign_owner,
        prefix=values.get("--prefix"),
        compat_data=values.get("--compat-data"),
        steam_client=values.get("--steam-client"),
        proton=values.get("--proton"),
        umu_data=values.get("--umu-data"),
        game_id=values.get("--game-id"),
        store=values.get("--store"),
        verb=verb,
        target=targets[0],
        target_args=tuple(targets[1:]),
    )


def _is_absolute(path: str) -> bool:
    try:
        return bool(path) and os.path.isabs(path)
    except (TypeError, ValueError):
        return False


def _regular_file(path: str, executable: bool = False) -> bool:
    try:
        mode = os.stat(path, follow_symlinks=True).st_mode
        return stat.S_ISREG(mode) and (not executable or os.access(path, os.X_OK))
    except (OSError, ValueError):
        return False


def _directory(path: str) -> bool:
    try:
        return stat.S_ISDIR(os.stat(path, follow_symlinks=True).st_mode)
    except (OSError, ValueError):
        return False


def _wine_prefix(prefix: str) -> bool:
    if not _directory(prefix):
        return False
    required_files = ("system.reg", "user.reg")
    required_directories = ("dosdevices", os.path.join("drive_c", "windows", "system32"))
    return all(_regular_file(os.path.join(prefix, name)) for name in required_files) and all(
        _directory(os.path.join(prefix, name)) for name in required_directories
    )


def _validate_common(invocation: Invocation) -> None:
    path_values = (invocation.runtime, invocation.loader, invocation.bootstrap, invocation.target)
    if any(not _is_absolute(path) for path in path_values):
        raise LaunchError("path validation failed")
    if invocation.cwd is not None and not _is_absolute(invocation.cwd):
        raise LaunchError("path validation failed")
    if not _regular_file(invocation.runtime, executable=True):
        raise LaunchError("path validation failed")
    if not _regular_file(invocation.loader) or not _regular_file(invocation.bootstrap):
        raise LaunchError("path validation failed")
    if not _regular_file(invocation.target):
        raise LaunchError("path validation failed")
    if invocation.cwd is not None and not _directory(invocation.cwd):
        raise LaunchError("path validation failed")


def _validate_backend(invocation: Invocation, environment: dict[str, str]) -> None:
    if invocation.backend == "wine":
        assert invocation.prefix is not None
        if not _is_absolute(invocation.prefix) or not _wine_prefix(invocation.prefix):
            raise LaunchError("path validation failed")
        return

    if invocation.backend == "proton":
        assert invocation.compat_data is not None and invocation.steam_client is not None
        if not _is_absolute(invocation.compat_data) or not _directory(invocation.compat_data):
            raise LaunchError("path validation failed")
        if not _is_absolute(invocation.steam_client) or not _directory(invocation.steam_client):
            raise LaunchError("path validation failed")
        if not _wine_prefix(os.path.join(invocation.compat_data, "pfx")):
            raise LaunchError("path validation failed")
        return

    assert invocation.prefix is not None
    assert invocation.proton is not None and invocation.umu_data is not None and invocation.game_id is not None
    if not _is_absolute(invocation.prefix) or not _wine_prefix(invocation.prefix):
        raise LaunchError("path validation failed")
    if not _umu_prefix_metadata(invocation.prefix):
        raise LaunchError("path validation failed")
    if not _is_absolute(invocation.proton) or not _directory(invocation.proton):
        raise LaunchError("path validation failed")
    if not _is_absolute(invocation.umu_data) or not _directory(invocation.umu_data):
        raise LaunchError("path validation failed")
    if not _directory(os.path.join(invocation.umu_data, "umu")):
        raise LaunchError("path validation failed")
    if not invocation.game_id:
        raise LaunchError("invalid invocation")
    if any(name in environment for name in ("UMU_NO_RUNTIME", "UMU_NO_PROTON", "RUNTIMEPATH")):
        raise LaunchError("conflicting environment")
    _validate_umu_install(invocation)


def _validate_umu_install(invocation: Invocation) -> None:
    assert invocation.proton is not None
    if not _regular_file(os.path.join(invocation.proton, "proton"), executable=True):
        raise LaunchError("runtime readiness failed")
    manifest = os.path.join(invocation.proton, "toolmanifest.vdf")
    if not _regular_file(manifest):
        raise LaunchError("runtime readiness failed")
    try:
        if os.stat(manifest, follow_symlinks=True).st_size > MANIFEST_MAX_BYTES:
            raise LaunchError("runtime readiness failed")
        with open(manifest, "rb") as stream:
            contents = stream.read(MANIFEST_MAX_BYTES + 1)
    except (OSError, UnicodeError):
        raise LaunchError("runtime readiness failed")
    if len(contents) > MANIFEST_MAX_BYTES:
        raise LaunchError("runtime readiness failed")
    try:
        manifest_fields = _parse_flat_manifest(contents.decode("utf-8"))
    except (LaunchError, UnicodeError):
        raise LaunchError("runtime readiness failed")
    requirement = manifest_fields.get("require_tool_appid")
    if requirement is None or requirement not in KNOWN_RUNTIME_REQUIREMENTS:
        raise LaunchError("runtime readiness failed")
    runtime_name = KNOWN_RUNTIME_REQUIREMENTS[requirement]
    # UMU_FOLDERS_PATH/umu/compatibilitytools/<tool> is the selected tool;
    # the sibling runtime and shim live under UMU_FOLDERS_PATH/umu.
    assert invocation.umu_data is not None
    root = os.path.join(invocation.umu_data, "umu")
    runtime_root = os.path.join(root, runtime_name)
    required_files = (".installed.ok", "VERSIONS.txt")
    if not _directory(runtime_root):
        raise LaunchError("runtime readiness failed")
    if any(not _regular_file(os.path.join(runtime_root, name)) for name in required_files):
        raise LaunchError("runtime readiness failed")
    if not _regular_file(os.path.join(runtime_root, "_v2-entry-point"), executable=True):
        raise LaunchError("runtime readiness failed")
    if not _regular_file(os.path.join(runtime_root, "umu"), executable=True):
        raise LaunchError("runtime readiness failed")
    pressure_vessel = os.path.join(runtime_root, "pressure-vessel")
    pressure_vessel_wrap = os.path.join(pressure_vessel, "bin", "pressure-vessel-wrap")
    if not _directory(pressure_vessel) or not _regular_file(pressure_vessel_wrap, executable=True):
        raise LaunchError("runtime readiness failed")
    platform_name = RUNTIME_PLATFORM_NAMES[runtime_name]
    try:
        platform_dirs = tuple(
            entry
            for entry in os.listdir(runtime_root)
            if entry.startswith(platform_name + "_platform_") and _directory(os.path.join(runtime_root, entry))
        )
    except OSError:
        raise LaunchError("runtime readiness failed")
    if not platform_dirs or not _regular_file(os.path.join(root, "umu-shim"), executable=True):
        raise LaunchError("runtime readiness failed")


def _umu_prefix_metadata(prefix: str) -> bool:
    """Require stat-only metadata markers, not cross-version prefix certification."""
    for name in ("version", "tracked_files", "config_info"):
        try:
            metadata = os.stat(os.path.join(prefix, name), follow_symlinks=True)
        except (OSError, ValueError):
            return False
        if not stat.S_ISREG(metadata.st_mode) or metadata.st_size <= 0:
            return False
    return True


def _parse_flat_manifest(contents: str) -> dict[str, str]:
    """Parse the small quoted, flat manifest shape used for UMU tool metadata."""
    tokens: list[tuple[str, str]] = []
    index = 0
    while index < len(contents):
        if contents[index].isspace():
            index += 1
            continue
        if contents.startswith("//", index):
            newline = contents.find("\n", index + 2)
            index = len(contents) if newline < 0 else newline + 1
            continue
        if contents[index] in "{}":
            tokens.append((contents[index], contents[index]))
            index += 1
            continue
        if contents[index] != '"':
            raise LaunchError("runtime readiness failed")
        start = index
        index += 1
        value: list[str] = []
        while index < len(contents):
            character = contents[index]
            if character == '"':
                index += 1
                tokens.append(("string", "".join(value)))
                break
            if character == "\\":
                if index + 1 >= len(contents):
                    raise LaunchError("runtime readiness failed")
                value.append(contents[index + 1])
                index += 2
                continue
            value.append(character)
            index += 1
        else:
            raise LaunchError("runtime readiness failed")
        if index <= start:
            raise LaunchError("runtime readiness failed")

    if len(tokens) < 3 or tokens[0][0] != "string" or tokens[1][0] != "{" or tokens[-1][0] != "}":
        raise LaunchError("runtime readiness failed")
    if any(kind != "string" for kind, _ in tokens[2:-1]) or len(tokens[2:-1]) % 2:
        raise LaunchError("runtime readiness failed")
    fields: dict[str, str] = {}
    for index in range(2, len(tokens) - 1, 2):
        key = tokens[index][1]
        value = tokens[index + 1][1]
        if key in fields:
            raise LaunchError("runtime readiness failed")
        fields[key] = value
    return fields


def _environment(invocation: Invocation, inherited: dict[str, str]) -> dict[str, str]:
    environment = inherited.copy()
    if invocation.backend == "wine":
        assert invocation.prefix is not None
        environment["WINEPREFIX"] = invocation.prefix
    elif invocation.backend == "proton":
        assert invocation.compat_data is not None and invocation.steam_client is not None
        environment["STEAM_COMPAT_DATA_PATH"] = invocation.compat_data
        environment["STEAM_COMPAT_CLIENT_INSTALL_PATH"] = invocation.steam_client
    else:
        assert invocation.prefix is not None and invocation.proton is not None
        assert invocation.umu_data is not None and invocation.game_id is not None
        environment["WINEPREFIX"] = invocation.prefix
        environment["PROTONPATH"] = invocation.proton
        environment["UMU_FOLDERS_PATH"] = invocation.umu_data
        environment["UMU_RUNTIME_UPDATE"] = "0"
        environment["GAMEID"] = invocation.game_id
        environment["PROTON_VERB"] = invocation.verb
        if invocation.store is not None:
            environment["STORE"] = invocation.store
    return environment


def _controller(invocation: Invocation) -> list[str]:
    command = [invocation.loader, "launch", "--unix-paths", "--bootstrap", invocation.bootstrap]
    if invocation.cwd is not None:
        command.extend(("--cwd", invocation.cwd))
    if invocation.timeout_ms is not None:
        command.extend(("--timeout-ms", invocation.timeout_ms))
    command.extend(("--", invocation.target, *invocation.target_args))
    return command


def _command(invocation: Invocation) -> list[str]:
    controller = _controller(invocation)
    if invocation.backend == "proton":
        return [invocation.runtime, invocation.verb, *controller]
    return [invocation.runtime, *controller]


def _launch(invocation: Invocation) -> None:
    inherited = os.environ.copy()
    _validate_common(invocation)
    _validate_backend(invocation, inherited)
    environment = _environment(invocation, inherited)
    try:
        os.execve(invocation.runtime, _command(invocation), environment)
    except OSError as error:
        raise LaunchError("launch failed") from error


def main(argv: Optional[Sequence[str]] = None) -> int:
    arguments = tuple(sys.argv[1:] if argv is None else argv)
    if arguments == ("--help",):
        print(USAGE)
        print("Proton defaults to waitforexitandrun; UMU requires runinprefix on an initialized prefix.")
        return 0
    try:
        invocation = _parse(arguments)
        _launch(invocation)
    except LaunchError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
