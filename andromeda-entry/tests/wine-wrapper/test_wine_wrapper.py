import importlib.util
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr
from io import StringIO
from pathlib import Path
from unittest import mock


ROOT = Path(__file__).resolve().parents[3]
WRAPPER = ROOT / "andromeda-entry" / "scripts" / "andromeda-loader-wine.py"
EVIDENCE_DIR = ROOT / "target" / "early-launch-loader" / "wine-wrapper-parentunit"
PRESERVED_ENV_KEYS = (
    "PATH",
    "WINE_TEST_RUNTIME",
    "DXVK_HUD",
    "DXVK_LOG_PATH",
    "XDG_DATA_HOME",
    "DISPLAY",
    "SYNTHETIC_UNKNOWN_ENV",
)
SPEC = importlib.util.spec_from_file_location("andromeda_loader_wine", WRAPPER)
assert SPEC is not None and SPEC.loader is not None
wrapper = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = wrapper
SPEC.loader.exec_module(wrapper)


MOCK_WINE = "#!" + sys.executable + "\n" + r'''
import json
import os
import sys

record = os.environ["MOCK_RECORD"]
record_keys = json.loads(os.environ["MOCK_RECORD_KEYS"])
with open(record, "a", encoding="utf-8") as stream:
    recorded_env = {key: os.environ.get(key) for key in record_keys}
    stream.write(json.dumps({"pid": os.getpid(), "argv0": sys.argv[0], "argv": sys.argv[1:], "env": recorded_env}) + "\n")

if len(sys.argv) >= 3 and sys.argv[1].lower().endswith("winepath.exe") and sys.argv[2] == "-w":
    source = sys.argv[3]
    mode = os.environ.get("MOCK_MODE", "normal")
    if mode == "failure":
        print("SECRET converter stdout")
        print("SECRET converter stderr", file=sys.stderr)
        raise SystemExit(19)
    if mode == "multiline":
        print("C:\\mapped\\bad\nSECRET")
        raise SystemExit(0)
    if mode == "nul":
        sys.stdout.write("C:\\mapped\\bad\x00\n")
        raise SystemExit(0)
    if mode == "relative":
        print("relative")
        raise SystemExit(0)
    mappings = json.loads(os.environ["MOCK_MAPPINGS"])
    if source in mappings:
        print(mappings[source])
    else:
        print("C:\\mapped\\unknown")
    raise SystemExit(0)

raise SystemExit(int(os.environ.get("MOCK_EXIT", "23")))
'''


class WineWrapperTests(unittest.TestCase):
    def setUp(self):
        EVIDENCE_DIR.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="fixture-", dir=str(EVIDENCE_DIR))
        self.root = Path(self.temp.name)
        self.prefix = self.root / "prefix"
        self.prefix.mkdir()
        (self.prefix / "system.reg").write_bytes(b"fixture marker")
        (self.prefix / "user.reg").write_bytes(b"fixture marker")
        (self.prefix / "dosdevices").mkdir()
        (self.prefix / "drive_c" / "windows" / "system32").mkdir(parents=True)
        self.empty_prefix = self.root / "empty-prefix"
        self.empty_prefix.mkdir()
        self.wine = self.root / "custom wine"
        self.wine.write_text(MOCK_WINE, encoding="utf-8")
        self.wine.chmod(self.wine.stat().st_mode | stat.S_IXUSR)
        self.wine_link = self.root / "wine-runtime-link"
        self.wine_link.symlink_to(self.wine)
        self.non_executable_wine = self.root / "not-executable-wine"
        self.non_executable_wine.write_text(MOCK_WINE, encoding="utf-8")
        self.loader = self.root / "loader.exe"
        self.bootstrap = self.root / "bootstrap.dll"
        self.target = self.root / "target.exe"
        for path in (self.loader, self.bootstrap, self.target):
            path.write_bytes(b"fixture")
        self.cwd = self.root / "working directory"
        self.cwd.mkdir()
        self.record = self.root / "record.jsonl"
        self.mappings = {
            str(self.loader): r"C:\mapped dir\loader.exe",
            str(self.bootstrap): r"C:\mapped dir\bootstrap.dll",
            str(self.target): r"C:\mapped dir\target.exe",
            str(self.cwd): r"C:\mapped dir\working directory",
        }

    def tearDown(self):
        self.temp.cleanup()

    def wrapper_command(self, *extra, target=None, wine=None, prefix=None, include_separator=True):
        target = self.target if target is None else Path(target)
        command = [
            sys.executable,
            str(WRAPPER),
            "--wine",
            str(self.wine_link if wine is None else wine),
            "--prefix",
            str(self.prefix if prefix is None else prefix),
            "--loader",
            str(self.loader),
            "--bootstrap",
            str(self.bootstrap),
            *extra,
        ]
        if include_separator:
            command.extend(("--", str(target)))
        else:
            command.append(str(target))
        return command

    def wrapper_environment(self, env=None):
        child_env = os.environ.copy()
        child_env.update(
            {
                "MOCK_RECORD": str(self.record),
                "MOCK_RECORD_KEYS": json.dumps(("WINEPREFIX", *PRESERVED_ENV_KEYS)),
                "MOCK_MAPPINGS": json.dumps(self.mappings),
                "MOCK_EXIT": "23",
                "WINEPREFIX": "inherited-prefix-must-be-overridden",
                "WINE_TEST_RUNTIME": "synthetic-wine-runtime",
                "DXVK_HUD": "synthetic-dxvk-hud",
                "DXVK_LOG_PATH": "synthetic-dxvk-log",
                "XDG_DATA_HOME": "synthetic-xdg-data",
                "DISPLAY": "synthetic-display",
                "SYNTHETIC_UNKNOWN_ENV": "synthetic-unknown-value",
            }
        )
        if env:
            child_env.update(env)
        return child_env

    def run_wrapper(self, *extra, target=None, env=None, wine=None, prefix=None, include_separator=True):
        command = self.wrapper_command(
            *extra, target=target, wine=wine, prefix=prefix, include_separator=include_separator
        )
        child_env = self.wrapper_environment(env)
        return subprocess.run(command, env=child_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

    def records(self):
        return [json.loads(line) for line in self.record.read_text(encoding="utf-8").splitlines()]

    def test_exec_preserves_exact_arguments_environment_pid_and_exit(self):
        opaque = ['quoted "value"', "", "%AUTH_SECRET%", "$(not-shell)", "--flag=secrettoken", r"space\\unicode-é"]
        command = self.wrapper_command(
            "--cwd", str(self.cwd), "--timeout-ms", "73", target=self.target, wine=self.wine_link
        )
        command.extend(opaque)
        child_env = self.wrapper_environment()
        child_env["MOCK_EXIT"] = "73"
        process = subprocess.Popen(command, env=child_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        stdout, stderr = process.communicate()
        self.assertEqual(process.returncode, 73)
        self.assertEqual(stdout, "")
        self.assertEqual(stderr, "")
        entries = self.records()
        self.assertEqual(len(entries), 5)
        for entry, source in zip(entries[:-1], (self.loader, self.bootstrap, self.cwd, self.target)):
            self.assertEqual(entry["argv0"], str(self.wine_link))
            self.assertEqual(entry["argv"][:2], [r"C:\windows\system32\winepath.exe", "-w"])
            self.assertEqual(entry["argv"][2], str(source))
        final = entries[-1]
        self.assertEqual(final["argv0"], str(self.wine_link))
        self.assertEqual(final["argv"], [r"C:\mapped dir\loader.exe", "launch", "--bootstrap", r"C:\mapped dir\bootstrap.dll", "--cwd", r"C:\mapped dir\working directory", "--timeout-ms", "73", "--", r"C:\mapped dir\target.exe", *opaque])
        self.assertEqual(final["env"]["WINEPREFIX"], str(self.prefix))
        self.assertEqual(
            final["env"],
            {
                "WINEPREFIX": str(self.prefix),
                "PATH": child_env["PATH"],
                "WINE_TEST_RUNTIME": "synthetic-wine-runtime",
                "DXVK_HUD": "synthetic-dxvk-hud",
                "DXVK_LOG_PATH": "synthetic-dxvk-log",
                "XDG_DATA_HOME": "synthetic-xdg-data",
                "DISPLAY": "synthetic-display",
                "SYNTHETIC_UNKNOWN_ENV": "synthetic-unknown-value",
            },
        )
        self.assertEqual(final["pid"], process.pid)
        self.assertNotIn(final["pid"], [entry["pid"] for entry in entries[:-1]])

    def test_preflight_failure_does_not_execute_converter(self):
        missing = self.root / "missing.exe"
        result = self.run_wrapper(target=missing)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn(str(missing), result.stderr)
        self.assertFalse(self.record.exists())

    def test_empty_prefix_is_rejected_without_wine_invocation(self):
        result = self.run_wrapper(prefix=self.empty_prefix)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("path validation failed", result.stderr)
        self.assertFalse(self.record.exists())

    def test_preflight_rejects_nonexecutable_or_relative_or_missing_paths(self):
        cases = (
            {"wine": self.non_executable_wine},
            {"target": "relative-target.exe"},
            {"extra": ("--cwd", str(self.root / "missing-cwd"))},
        )
        for case in cases:
            with self.subTest(case=case):
                result = self.run_wrapper(*case.get("extra", ()), wine=case.get("wine"), target=case.get("target"))
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(self.record.exists())

    def test_missing_separator_and_duplicate_options_are_rejected(self):
        for extra, include_separator in (
            (("--timeout-ms", "1", "--timeout-ms", "2"), True),
            (("--unknown-option", "SECRET"), True),
            ((), False),
        ):
            with self.subTest(extra=extra, include_separator=include_separator):
                result = self.run_wrapper(*extra, include_separator=include_separator)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(self.record.exists())

    def test_huge_timeout_is_generic_bounded_error(self):
        result = self.run_wrapper("--timeout-ms", "9" * 4300)
        self.assertEqual(result.returncode, 2)
        self.assertIn("error: invalid invocation", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertFalse(self.record.exists())

    def test_leading_zero_timeout_is_normalized_without_unbounded_parse(self):
        command = self.wrapper_command("--timeout-ms", "0" * 4300 + "73")
        arguments = command[2:]
        with mock.patch.object(wrapper, "_launch") as launch:
            result = wrapper.main(arguments)
        self.assertEqual(result, 0)
        launch.assert_called_once()
        self.assertEqual(launch.call_args.args[0].timeout_ms, "73")

    def test_exec_preserves_unusual_wine_exit_status(self):
        result = self.run_wrapper()
        self.assertEqual(result.returncode, 23)
        self.assertEqual(result.stdout, "")
        self.assertEqual(result.stderr, "")

    def test_invalid_invocation_redacts_values(self):
        secret = "--flag=secrettoken"
        result = subprocess.run(
            [sys.executable, str(WRAPPER), "--wine", secret],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn(secret, result.stderr)

    def test_converter_rejects_malformed_output_and_nonzero_status(self):
        environment = {"WINEPREFIX": str(self.prefix)}
        with mock.patch.object(wrapper.subprocess, "run", return_value=subprocess.CompletedProcess([], 0, "relative\n", "secret")):
            with self.assertRaises(wrapper.WrapperError):
                wrapper._convert_path(str(self.target), str(self.wine), environment)
        with mock.patch.object(wrapper.subprocess, "run", return_value=subprocess.CompletedProcess([], 7, "C:\\ok\\x\n", "secret")):
            with self.assertRaises(wrapper.WrapperError):
                wrapper._convert_path(str(self.target), str(self.wine), environment)

    def test_public_converter_errors_are_redacted_and_do_not_exec(self):
        wrapper_args = self.wrapper_command(target=self.target, wine=self.wine_link)[2:]
        cases = (
            subprocess.CompletedProcess([], 19, "SECRET stdout", "SECRET stderr"),
            subprocess.CompletedProcess([], 0, "C:\\mapped\\bad\nSECRET", "SECRET stderr"),
            subprocess.CompletedProcess([], 0, "C:\\mapped\\bad\x00\n", "SECRET stderr"),
            subprocess.CompletedProcess([], 0, "relative\n", "SECRET stderr"),
        )
        for completed in cases:
            with self.subTest(returncode=completed.returncode, stdout=repr(completed.stdout)):
                stderr = StringIO()
                with mock.patch.object(wrapper.subprocess, "run", return_value=completed), mock.patch.object(
                    wrapper.os, "execve"
                ) as execve, redirect_stderr(stderr):
                    result = wrapper.main(wrapper_args)
                self.assertEqual(result, 2)
                self.assertEqual(stderr.getvalue(), "error: conversion failed\n")
                self.assertNotIn("SECRET", stderr.getvalue())
                execve.assert_not_called()

    def test_converter_timeout_is_bounded(self):
        environment = {"WINEPREFIX": str(self.prefix)}
        with mock.patch.object(wrapper, "CONVERTER_TIMEOUT_SECONDS", 0.01):
            with mock.patch.object(wrapper.subprocess, "run", side_effect=subprocess.TimeoutExpired("wine", 0.01)) as run:
                with self.assertRaises(wrapper.WrapperError):
                    wrapper._convert_path(str(self.target), str(self.wine), environment)
        self.assertEqual(run.call_args.kwargs["timeout"], 0.01)

    def test_public_converter_timeout_is_redacted_and_does_not_exec(self):
        wrapper_args = self.wrapper_command(target=self.target, wine=self.wine_link)[2:]
        stderr = StringIO()
        timeout = subprocess.TimeoutExpired("wine", 0.01, output="SECRET stdout", stderr="SECRET stderr")
        with mock.patch.object(wrapper.subprocess, "run", side_effect=timeout), mock.patch.object(
            wrapper.os, "execve"
        ) as execve, redirect_stderr(stderr):
            result = wrapper.main(wrapper_args)
        self.assertEqual(result, 2)
        self.assertEqual(stderr.getvalue(), "error: conversion failed\n")
        self.assertNotIn("SECRET", stderr.getvalue())
        execve.assert_not_called()

    def test_help_is_usage_only(self):
        result = subprocess.run([sys.executable, str(WRAPPER), "--help"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.assertEqual(result.returncode, 0)
        self.assertIn("usage:", result.stdout)
        self.assertEqual(result.stderr, "")


if __name__ == "__main__":
    unittest.main()
