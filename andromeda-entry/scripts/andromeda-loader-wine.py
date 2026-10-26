#!/usr/bin/env python3
"""Run the Windows loader through one explicitly selected Wine executable."""

import os
import re
import stat
import subprocess
import sys
from dataclasses import dataclass
from typing import Optional, Sequence


USAGE = (
    "usage: andromeda-loader-wine.py --wine ABS_WINE --prefix ABS_PREFIX "
    "--loader ABS_LOADER_EXE --bootstrap ABS_BOOTSTRAP_DLL "
    "[--cwd ABS_DIR] [--timeout-ms N] -- ABS_TARGET_EXE [ARG ...]"
)
WINEPATH_EXE = r"C:\windows\system32\winepath.exe"
# This is deliberately independent of the loader startup timeout.  Conversion
# happens before the target is launched and is never a reason to supervise it.
CONVERTER_TIMEOUT_SECONDS = 5.0
WINDOWS_TIMEOUT_MAX = 0xFFFF_FFFF


class WrapperError(Exception):
    """An expected, deliberately non-descriptive wrapper failure."""


@dataclass(frozen=True)
class Invocation:
    wine: str
    prefix: str
    loader: str
    bootstrap: str
    cwd: Optional[str]
    timeout_ms: Optional[str]
    target: str
    target_args: Sequence[str]


def _parse(argv: Sequence[str]) -> Invocation:
    if not argv:
        raise WrapperError("invalid invocation")

    try:
        separator = argv.index("--")
    except ValueError as error:
        raise WrapperError("invalid invocation") from error

    option_args = argv[:separator]
    target_args = argv[separator + 1 :]
    values = {}
    index = 0
    options_with_values = {"--wine", "--prefix", "--loader", "--bootstrap", "--cwd", "--timeout-ms"}
    while index < len(option_args):
        option = option_args[index]
        if option not in options_with_values or option in values:
            raise WrapperError("invalid invocation")
        if index + 1 >= len(option_args):
            raise WrapperError("invalid invocation")
        value = option_args[index + 1]
        if value == "--" or value.startswith("--"):
            raise WrapperError("invalid invocation")
        values[option] = value
        index += 2

    required = ("--wine", "--prefix", "--loader", "--bootstrap")
    if any(option not in values for option in required) or not target_args:
        raise WrapperError("invalid invocation")

    timeout_ms = values.get("--timeout-ms")
    if timeout_ms is not None:
        if not re.fullmatch(r"[0-9]+", timeout_ms):
            raise WrapperError("invalid invocation")
        significant_digits = timeout_ms.lstrip("0")
        if len(significant_digits) > 10:
            raise WrapperError("invalid invocation")
        timeout_value = int(significant_digits or "0")
        if timeout_value == 0 or timeout_value > WINDOWS_TIMEOUT_MAX:
            raise WrapperError("invalid invocation")
        timeout_ms = str(timeout_value)

    return Invocation(
        wine=values["--wine"],
        prefix=values["--prefix"],
        loader=values["--loader"],
        bootstrap=values["--bootstrap"],
        cwd=values.get("--cwd"),
        timeout_ms=timeout_ms,
        target=target_args[0],
        target_args=tuple(target_args[1:]),
    )


def _absolute(path: str) -> bool:
    try:
        return bool(path) and os.path.isabs(path)
    except (TypeError, ValueError):
        return False


def _validate(invocation: Invocation) -> None:
    paths = (invocation.wine, invocation.prefix, invocation.loader, invocation.bootstrap, invocation.target)
    if any(not _absolute(path) for path in paths):
        raise WrapperError("path validation failed")
    if invocation.cwd is not None and not _absolute(invocation.cwd):
        raise WrapperError("path validation failed")

    try:
        if not os.path.isfile(invocation.wine) or not os.access(invocation.wine, os.X_OK):
            raise WrapperError("path validation failed")
        if not _is_wine_prefix(invocation.prefix):
            raise WrapperError("path validation failed")
        if any(not os.path.isfile(path) for path in (invocation.loader, invocation.bootstrap, invocation.target)):
            raise WrapperError("path validation failed")
        if invocation.cwd is not None and not os.path.isdir(invocation.cwd):
            raise WrapperError("path validation failed")
    except (OSError, ValueError):
        raise WrapperError("path validation failed")


def _is_wine_prefix(prefix: str) -> bool:
    """Check only the filesystem markers that identify an existing Wine prefix."""
    required_files = ("system.reg", "user.reg")
    required_directories = (os.path.join("dosdevices"), os.path.join("drive_c", "windows", "system32"))
    try:
        for name in required_files:
            if not stat.S_ISREG(os.stat(os.path.join(prefix, name), follow_symlinks=True).st_mode):
                return False
        for name in required_directories:
            if not stat.S_ISDIR(os.stat(os.path.join(prefix, name), follow_symlinks=True).st_mode):
                return False
    except (OSError, ValueError):
        return False
    return True


def _windows_absolute(path: str) -> bool:
    if re.match(r"^[A-Za-z]:[\\/]", path):
        return True
    if not path.startswith("\\\\"):
        return False
    components = re.split(r"[\\/]", path[2:])
    return len(components) >= 2 and bool(components[0]) and bool(components[1])


def _clean_converter_output(output: object) -> str:
    if isinstance(output, bytes):
        try:
            output = output.decode("utf-8")
        except UnicodeDecodeError as error:
            raise WrapperError("conversion failed") from error
    if not isinstance(output, str):
        raise WrapperError("conversion failed")

    if output.endswith("\r\n"):
        output = output[:-2]
    elif output.endswith("\n") or output.endswith("\r"):
        output = output[:-1]
    if not output or "\x00" in output or "\r" in output or "\n" in output:
        raise WrapperError("conversion failed")
    if not _windows_absolute(output):
        raise WrapperError("conversion failed")
    return output


def _convert_path(path: str, wine: str, environment: dict[str, str]) -> str:
    command = [wine, WINEPATH_EXE, "-w", path]
    try:
        result = subprocess.run(
            command,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="strict",
            timeout=CONVERTER_TIMEOUT_SECONDS,
            check=False,
        )
    except subprocess.TimeoutExpired as error:
        raise WrapperError("conversion failed") from error
    except (OSError, UnicodeError) as error:
        raise WrapperError("conversion failed") from error

    if result.returncode != 0:
        raise WrapperError("conversion failed")
    return _clean_converter_output(result.stdout)


def _launch(invocation: Invocation) -> None:
    environment = os.environ.copy()
    environment["WINEPREFIX"] = invocation.prefix

    converted_loader = _convert_path(invocation.loader, invocation.wine, environment)
    converted_bootstrap = _convert_path(invocation.bootstrap, invocation.wine, environment)
    converted_cwd = (
        _convert_path(invocation.cwd, invocation.wine, environment) if invocation.cwd is not None else None
    )
    converted_target = _convert_path(invocation.target, invocation.wine, environment)

    command = [invocation.wine, converted_loader, "launch", "--bootstrap", converted_bootstrap]
    if converted_cwd is not None:
        command.extend(("--cwd", converted_cwd))
    if invocation.timeout_ms is not None:
        command.extend(("--timeout-ms", invocation.timeout_ms))
    command.extend(("--", converted_target, *invocation.target_args))

    try:
        # Keep the supplied executable spelling in both the exec path and argv[0].
        os.execve(invocation.wine, command, environment)
    except OSError as error:
        raise WrapperError("launch failed") from error


def main(argv: Optional[Sequence[str]] = None) -> int:
    arguments = tuple(sys.argv[1:] if argv is None else argv)
    if arguments == ("--help",):
        print(USAGE)
        return 0
    try:
        invocation = _parse(arguments)
        _validate(invocation)
        _launch(invocation)
    except WrapperError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
