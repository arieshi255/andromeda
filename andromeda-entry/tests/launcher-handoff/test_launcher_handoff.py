import importlib.util
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "andromeda-entry" / "scripts" / "andromeda-launch.py"
EVIDENCE_DIR = ROOT / "target" / "launcher-handoff" / "umu-followup" / "unit"
SPEC = importlib.util.spec_from_file_location("andromeda_launch", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
launcher = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = launcher
SPEC.loader.exec_module(launcher)

PRESERVED_KEYS = (
    "PATH",
    "WINE_TEST_RUNTIME",
    "DXVK_HUD",
    "XDG_DATA_HOME",
    "DISPLAY",
    "SYNTHETIC_UNKNOWN_ENV",
)

MOCK_RUNTIME = "#!" + sys.executable + "\n" + r'''
import json
import os
import sys

keys = json.loads(os.environ["MOCK_RECORD_KEYS"])
record = {
    "pid": os.getpid(),
    "argv0": sys.argv[0],
    "argv": sys.argv[1:],
    "env": {key: os.environ.get(key) for key in keys},
}
with open(os.environ["MOCK_RECORD"], "a", encoding="utf-8") as stream:
    stream.write(json.dumps(record) + "\n")
raise SystemExit(int(os.environ.get("MOCK_EXIT", "23")))
'''


class LauncherHandoffTests(unittest.TestCase):
    def setUp(self):
        EVIDENCE_DIR.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="fixture-", dir=str(EVIDENCE_DIR))
        self.root = Path(self.temp.name)
        self.loader = self.root / "loader with space.exe"
        self.bootstrap = self.root / "bootstrap-é.dll"
        self.target = self.root / "target.exe"
        for path in (self.loader, self.bootstrap, self.target):
            path.write_bytes(b"owned fixture")
        self.cwd = self.root / "cwd unicode-é"
        self.cwd.mkdir()

        self.wine = self._runtime("wine-runtime")
        self.proton_runtime = self._runtime("proton-runtime")
        self.umu_runtime = self._runtime("umu-run")
        self.wine_link = self.root / "wine-runtime-link"
        self.wine_link.symlink_to(self.wine)
        self.proton_link = self.root / "proton-runtime-link"
        self.proton_link.symlink_to(self.proton_runtime)

        self.prefix = self.root / "wine-prefix"
        self._prefix(self.prefix)
        self.compat_data = self.root / "compat-data"
        self._prefix(self.compat_data / "pfx")
        self.steam_client = self.root / "steam-client"
        self.steam_client.mkdir()

        self.umu_data = self.root / "umu-data"
        (self.umu_data / "umu").mkdir(parents=True)
        self.proton = self.umu_data / "umu" / "compatibilitytools" / "UMU-Latest"
        self.proton.mkdir(parents=True)
        (self.proton / "proton").write_text(MOCK_RUNTIME, encoding="utf-8")
        (self.proton / "proton").chmod(0o755)
        (self.proton / "toolmanifest.vdf").write_text(
            '"manifest"\n{\n    "require_tool_appid" "1628350"\n}\n', encoding="utf-8"
        )
        runtime_root = self.proton.parent.parent / "steamrt3"
        runtime_root.mkdir()
        for name in (".installed.ok", "VERSIONS.txt"):
            (runtime_root / name).write_bytes(b"owned readiness marker")
        for name in ("_v2-entry-point", "umu"):
            (runtime_root / name).write_text(MOCK_RUNTIME, encoding="utf-8")
            (runtime_root / name).chmod(0o755)
        (runtime_root / "pressure-vessel" / "bin").mkdir(parents=True)
        (runtime_root / "pressure-vessel" / "bin" / "pressure-vessel-wrap").write_text(
            MOCK_RUNTIME, encoding="utf-8"
        )
        (runtime_root / "pressure-vessel" / "bin" / "pressure-vessel-wrap").chmod(0o755)
        (runtime_root / "sniper_platform_0.20240101.1").mkdir()
        (self.proton.parent.parent / "umu-shim").write_bytes(b"owned shim")
        (self.proton.parent.parent / "umu-shim").chmod(0o755)

        self.record = self.root / "runtime-record.jsonl"

    def tearDown(self):
        self.temp.cleanup()

    def _runtime(self, name):
        path = self.root / name
        path.write_text(MOCK_RUNTIME, encoding="utf-8")
        path.chmod(path.stat().st_mode | stat.S_IXUSR)
        return path

    @staticmethod
    def _prefix(prefix):
        prefix.mkdir(parents=True)
        (prefix / "system.reg").write_bytes(b"marker")
        (prefix / "user.reg").write_bytes(b"marker")
        for name in ("version", "tracked_files", "config_info"):
            (prefix / name).write_bytes(b"synthetic initialized-prefix metadata")
        (prefix / "dosdevices").mkdir()
        (prefix / "drive_c" / "windows" / "system32").mkdir(parents=True)

    @staticmethod
    def _populate_runtime_root(root):
        runtime_root = root / "steamrt3"
        runtime_root.mkdir(parents=True)
        for name in (".installed.ok", "VERSIONS.txt"):
            (runtime_root / name).write_bytes(b"owned readiness marker")
        for name in ("_v2-entry-point", "umu"):
            (runtime_root / name).write_text(MOCK_RUNTIME, encoding="utf-8")
            (runtime_root / name).chmod(0o755)
        pressure_wrap = runtime_root / "pressure-vessel" / "bin" / "pressure-vessel-wrap"
        pressure_wrap.parent.mkdir(parents=True)
        pressure_wrap.write_text(MOCK_RUNTIME, encoding="utf-8")
        pressure_wrap.chmod(0o755)
        (runtime_root / "sniper_platform_0.20240101.1").mkdir()
        (root / "umu-shim").write_bytes(b"owned shim")
        (root / "umu-shim").chmod(0o755)

    def _command(self, backend, *backend_options, target=None, runtime=None, extra=None):
        target = self.target if target is None else Path(target)
        runtime = runtime or {
            "wine": self.wine_link,
            "proton": self.proton_link,
            "umu": self.umu_runtime,
        }[backend]
        command = [
            sys.executable,
            str(SCRIPT),
            "--backend",
            backend,
            "--runtime",
            str(runtime),
            "--loader",
            str(self.loader),
            "--bootstrap",
            str(self.bootstrap),
            *backend_options,
            "--cwd",
            str(self.cwd),
            "--timeout-ms",
            "73",
            "--",
            str(target),
        ]
        if extra:
            command.extend(extra)
        return command

    def _environment(self, **overrides):
        environment = os.environ.copy()
        environment.update(
            {
                "MOCK_RECORD": str(self.record),
                "MOCK_RECORD_KEYS": json.dumps(
                    (
                        "WINEPREFIX",
                        "STEAM_COMPAT_DATA_PATH",
                        "STEAM_COMPAT_CLIENT_INSTALL_PATH",
                        "UMU_FOLDERS_PATH",
                        "UMU_RUNTIME_UPDATE",
                        "PROTONPATH",
                        "GAMEID",
                        "PROTON_VERB",
                        "STORE",
                        *PRESERVED_KEYS,
                    )
                ),
                "MOCK_EXIT": "23",
                "WINE_TEST_RUNTIME": "synthetic-runtime",
                "DXVK_HUD": "synthetic-dxvk-hud",
                "XDG_DATA_HOME": "synthetic-xdg-data",
                "DISPLAY": "synthetic-display",
                "SYNTHETIC_UNKNOWN_ENV": "synthetic-unknown",
            }
        )
        environment.update(overrides)
        return environment

    def _run(self, command, **environment):
        return subprocess.run(
            command,
            env=self._environment(**environment),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )

    def _records(self):
        return [json.loads(line) for line in self.record.read_text(encoding="utf-8").splitlines()]

    def test_wine_exact_command_environment_symlink_pid_and_exit(self):
        opaque = ['quoted "value"', "", "%opaque%", "$(opaque)", "--flag=secret", "unicode-é"]
        command = self._command(
            "wine",
            "--prefix",
            str(self.prefix),
            extra=opaque,
        )
        process = subprocess.Popen(command, env=self._environment(MOCK_EXIT="73"), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        stdout, stderr = process.communicate()
        self.assertEqual(process.returncode, 73)
        self.assertEqual(stdout, "")
        self.assertEqual(stderr, "")
        record = self._records()[0]
        self.assertEqual(record["pid"], process.pid)
        self.assertEqual(record["argv0"], str(self.wine_link))
        self.assertEqual(
            record["argv"],
            [
                str(self.loader),
                "launch",
                "--unix-paths",
                "--bootstrap",
                str(self.bootstrap),
                "--cwd",
                str(self.cwd),
                "--timeout-ms",
                "73",
                "--",
                str(self.target),
                *opaque,
            ],
        )
        self.assertEqual(record["env"]["WINEPREFIX"], str(self.prefix))
        self.assertEqual(record["env"]["WINE_TEST_RUNTIME"], "synthetic-runtime")
        self.assertEqual(record["env"]["DXVK_HUD"], "synthetic-dxvk-hud")
        self.assertEqual(record["env"]["XDG_DATA_HOME"], "synthetic-xdg-data")
        self.assertEqual(record["env"]["DISPLAY"], "synthetic-display")
        self.assertEqual(record["env"]["SYNTHETIC_UNKNOWN_ENV"], "synthetic-unknown")

    def test_proton_uses_compat_data_pfx_and_safe_default_verb(self):
        result = self._run(
            self._command(
                "proton",
                "--compat-data",
                str(self.compat_data),
                "--steam-client",
                str(self.steam_client),
            )
        )
        self.assertEqual(result.returncode, 23)
        record = self._records()[0]
        self.assertEqual(record["argv"][:2], ["waitforexitandrun", str(self.loader)])
        self.assertEqual(record["env"]["STEAM_COMPAT_DATA_PATH"], str(self.compat_data))
        self.assertEqual(record["env"]["STEAM_COMPAT_CLIENT_INSTALL_PATH"], str(self.steam_client))

    def test_umu_exact_command_readiness_and_environment(self):
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
                "--store",
                "opaque-store",
            )
        )
        self.assertEqual(result.returncode, 23)
        record = self._records()[0]
        self.assertEqual(record["argv"][0], str(self.loader))
        self.assertEqual(record["env"]["WINEPREFIX"], str(self.prefix))
        self.assertEqual(record["env"]["PROTONPATH"], str(self.proton))
        self.assertEqual(record["env"]["UMU_FOLDERS_PATH"], str(self.umu_data))
        self.assertEqual(record["env"]["UMU_RUNTIME_UPDATE"], "0")
        self.assertEqual(record["env"]["GAMEID"], "opaque-game-id")
        self.assertEqual(record["env"]["PROTON_VERB"], "runinprefix")
        self.assertEqual(record["env"]["STORE"], "opaque-store")

    def test_umu_rejects_async_and_destructive_verbs_before_exec(self):
        for verb in ("run", "waitforexitandrun", "install", "wineboot", "runinprefix-and-wait"):
            with self.subTest(verb=verb):
                result = self._run(
                    self._command(
                        "umu",
                        "--prefix",
                        str(self.prefix),
                        "--proton",
                        str(self.proton),
                        "--umu-data",
                        str(self.umu_data),
                        "--game-id",
                        "opaque-game-id",
                        "--verb",
                        verb,
                    )
                )
                self.assertEqual(result.returncode, 2)
                self.assertFalse(self.record.exists())

    def test_runinprefix_is_not_added_to_other_backends(self):
        proton_result = self._run(
            self._command(
                "proton",
                "--compat-data",
                str(self.compat_data),
                "--steam-client",
                str(self.steam_client),
                "--verb",
                "runinprefix",
            )
        )
        self.assertEqual(proton_result.returncode, 2)
        self.assertFalse(self.record.exists())

        wine_result = self._run(
            self._command("wine", "--prefix", str(self.prefix), "--verb", "runinprefix")
        )
        self.assertEqual(wine_result.returncode, 2)
        self.assertFalse(self.record.exists())

    def test_umu_requires_initialized_prefix_metadata(self):
        plain_prefix = self.root / "plain-prefix"
        self._prefix(plain_prefix)
        for name in ("version", "tracked_files", "config_info"):
            (plain_prefix / name).unlink()
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(plain_prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

        for metadata_name in ("version", "tracked_files", "config_info"):
            metadata_path = self.prefix / metadata_name
            if metadata_path.is_dir():
                metadata_path.rmdir()
            metadata_path.write_bytes(b"synthetic initialized-prefix metadata")
        (self.prefix / "version").write_bytes(b"")
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

        for metadata_name in ("version", "tracked_files", "config_info"):
            metadata_path = self.prefix / metadata_name
            if metadata_path.is_dir():
                metadata_path.rmdir()
            metadata_path.write_bytes(b"synthetic initialized-prefix metadata")
        (self.prefix / "tracked_files").unlink()
        (self.prefix / "tracked_files").mkdir()
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

        for metadata_name in ("version", "tracked_files", "config_info"):
            metadata_path = self.prefix / metadata_name
            if metadata_path.is_dir():
                metadata_path.rmdir()
            metadata_path.write_bytes(b"synthetic initialized-prefix metadata")
        with (self.prefix / "tracked_files").open("wb") as tracked_files:
            tracked_files.truncate(64 * 1024 + 1)
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 23)
        self.assertEqual(len(self._records()), 1)

    def test_preflight_refuses_foreign_owner_and_invalid_prefixes_without_exec(self):
        cases = (
            self._command("wine", "--prefix", str(self.prefix), "--foreign-owner", "foreign-controller"),
            self._command("wine", "--prefix", str(self.root / "empty-prefix")),
            self._command("proton", "--compat-data", str(self.root / "missing"), "--steam-client", str(self.steam_client)),
        )
        (self.root / "empty-prefix").mkdir()
        for command in cases:
            with self.subTest(command=command[2:]):
                result = self._run(command)
                self.assertEqual(result.returncode, 2)
                self.assertFalse(self.record.exists())

    def test_umu_readiness_and_conflicting_environment_fail_closed(self):
        marker = self.proton.parent.parent / "steamrt3" / ".installed.ok"
        marker.unlink()
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

        marker.write_bytes(b"marker")
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            ),
            UMU_NO_RUNTIME="1",
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

    def test_umu_nonexecutable_shim_fails_before_exec(self):
        shim = self.proton.parent.parent / "umu-shim"
        shim.chmod(0o644)
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

    def test_umu_declared_root_cannot_reuse_cached_proton_ancestor_runtime(self):
        declared_data = self.root / "declared-data"
        (declared_data / "umu").mkdir(parents=True)
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(declared_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

    def test_umu_accepts_proton_outside_declared_runtime_data_root(self):
        declared_data = self.root / "declared-data"
        declared_root = declared_data / "umu"
        declared_root.mkdir(parents=True)
        self._populate_runtime_root(declared_root)
        external_proton = self.root / "official-or-custom-proton" / "UMU-Latest"
        external_proton.mkdir(parents=True)
        (external_proton / "proton").write_text(MOCK_RUNTIME, encoding="utf-8")
        (external_proton / "proton").chmod(0o755)
        (external_proton / "toolmanifest.vdf").write_text(
            '"manifest" { "require_tool_appid" "1628350" }', encoding="utf-8"
        )
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(external_proton),
                "--umu-data",
                str(declared_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 23)
        record = self._records()[0]
        self.assertEqual(record["env"]["UMU_FOLDERS_PATH"], str(declared_data))
        self.assertEqual(record["env"]["PROTONPATH"], str(external_proton))

    def test_unknown_requirement_and_bad_invocation_redact_without_exec(self):
        manifest = self.proton / "toolmanifest.vdf"
        manifest.write_text('"manifest" { "require_tool_appid" "unknown-secret" }', encoding="utf-8")
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertNotIn("unknown-secret", result.stderr)
        self.assertFalse(self.record.exists())

        result = subprocess.run(
            [sys.executable, str(SCRIPT), "--unknown", "SECRET"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        self.assertEqual(result.returncode, 2)
        self.assertNotIn("SECRET", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_manifest_comments_duplicates_and_trailing_data_fail_closed(self):
        manifests = (
            '// "require_tool_appid" "1628350"\n"manifest" { "require_tool_appid" "unknown" }',
            '"manifest" { "require_tool_appid" "1628350" "require_tool_appid" "1628350" }',
            '"manifest" { "require_tool_appid" "1628350" } trailing',
            '"manifest" { "require_tool_appid" { "1628350" } }',
        )
        for contents in manifests:
            with self.subTest(contents=contents):
                self.proton.joinpath("toolmanifest.vdf").write_text(contents, encoding="utf-8")
                result = self._run(
                    self._command(
                        "umu",
                        "--prefix",
                        str(self.prefix),
                        "--proton",
                        str(self.proton),
                        "--umu-data",
                        str(self.umu_data),
                        "--game-id",
                        "opaque-game-id",
                    )
                )
                self.assertEqual(result.returncode, 2)
                self.assertFalse(self.record.exists())

    def test_manifest_size_and_encoding_limits_fail_before_exec(self):
        manifest = self.proton / "toolmanifest.vdf"
        manifest.write_bytes(b"x" * (64 * 1024 + 1))
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

        manifest.write_bytes(b'"manifest" { "require_tool_appid" "1628350" }\xff')
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            )
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(self.record.exists())

    def test_store_is_preserved_when_not_explicit(self):
        result = self._run(
            self._command(
                "umu",
                "--prefix",
                str(self.prefix),
                "--proton",
                str(self.proton),
                "--umu-data",
                str(self.umu_data),
                "--game-id",
                "opaque-game-id",
            ),
            STORE="inherited-synthetic-store",
        )
        self.assertEqual(result.returncode, 23)
        self.assertEqual(self._records()[0]["env"]["STORE"], "inherited-synthetic-store")


if __name__ == "__main__":
    unittest.main()
