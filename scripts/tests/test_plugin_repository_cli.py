from __future__ import annotations

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile


ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "scripts" / "package-plugin.py"
INDEX = ROOT / "scripts" / "generate-plugin-repo.py"


class PluginRepositoryCliTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.repository = self.root / "repository"
        self.repository.mkdir()

    def tearDown(self) -> None:
        self.temp.cleanup()

    def run_cli(self, script: Path, *args: object) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(script), *(str(arg) for arg in args)],
            cwd=ROOT,
            text=True,
            capture_output=True,
        )

    def stage(self, name: str, version: str = "1.2.3+linux", *, binary: str = "bin/plugin.dll") -> Path:
        staged = self.root / name
        (staged / "bin").mkdir(parents=True)
        manifest = {
            "id": name,
            "version": version,
            "name": f"{name} plugin",
            "description": "test plugin",
            "binary": binary,
            "abi_major": 1,
            "hot_update": False,
            "required_interfaces": [],
            "dependencies": {},
            "x_test_unknown": {"kept": True},
        }
        (staged / "plugin.json").write_text(json.dumps(manifest), encoding="utf-8")
        if binary == "bin/plugin.dll":
            (staged / binary).write_bytes(b"native payload")
        return staged

    def package_stage(self, staged: Path) -> subprocess.CompletedProcess[str]:
        return self.run_cli(PACKAGE, staged, self.repository, "--base-url", "https://files.example/plugins/")

    def read_index(self) -> dict[str, object]:
        return json.loads((self.repository / "repo.json").read_text(encoding="utf-8"))

    def test_end_to_end_index_preserves_manifest_hash_and_encoded_url(self) -> None:
        first = self.package_stage(self.stage("sample.one"))
        self.assertEqual(first.returncode, 0, first.stderr)
        first_archive = self.repository / "sample.one-1.2.3+linux.zip"
        self.assertEqual(first.stdout.splitlines(), [str(first_archive), str(self.repository / "repo.json")])
        first_index = self.read_index()
        self.assertEqual(len(first_index["plugins"]), 1)
        self.assertEqual(first_index["plugins"][0]["sha256"], hashlib.sha256(first_archive.read_bytes()).hexdigest())

        second = self.package_stage(self.stage("sample.two", version="2.0.0+build.7"))
        self.assertEqual(second.returncode, 0, second.stderr)
        second_archive = self.repository / "sample.two-2.0.0+build.7.zip"
        index = self.read_index()
        self.assertEqual(len(index["plugins"]), 2)
        self.assertEqual(
            {item["sha256"] for item in index["plugins"]},
            {
                hashlib.sha256(first_archive.read_bytes()).hexdigest(),
                hashlib.sha256(second_archive.read_bytes()).hexdigest(),
            },
        )

        # The index CLI remains independently usable after package-plugin has
        # already generated the same repository metadata.
        result = self.run_cli(INDEX, self.repository, "--base-url", "https://files.example/plugins")
        self.assertEqual(result.returncode, 0, result.stderr)
        index = self.read_index()
        self.assertEqual(index["schema_version"], 1)
        self.assertEqual(len(index["plugins"]), 2)
        releases = {item["id"]: item for item in index["plugins"]}
        archive = second_archive
        self.assertEqual(releases["sample.two"]["x_test_unknown"], {"kept": True})
        self.assertEqual(releases["sample.two"]["sha256"], hashlib.sha256(archive.read_bytes()).hexdigest())
        self.assertEqual(
            releases["sample.two"]["download_url"],
            "https://files.example/plugins/sample.two-2.0.0%2Bbuild.7.zip",
        )
        with zipfile.ZipFile(archive) as opened:
            self.assertEqual(set(opened.namelist()), {"plugin.json", "bin/plugin.dll"})

    def test_package_rejects_invalid_base_url_before_writing_zip(self) -> None:
        staged = self.stage("invalid-url")
        result = self.run_cli(PACKAGE, staged, self.repository, "--base-url", "file:///tmp/plugins")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("absolute HTTP(S)", result.stderr)
        self.assertEqual(list(self.repository.glob("*.zip")), [])
        self.assertFalse((self.repository / "repo.json").exists())

    def test_package_rejects_traversal_and_missing_binary(self) -> None:
        traversal = self.stage("traversal")
        manifest = json.loads((traversal / "plugin.json").read_text())
        manifest["binary"] = "../outside.dll"
        (traversal / "plugin.json").write_text(json.dumps(manifest))
        result = self.package_stage(traversal)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("binary", result.stderr)

        missing = self.stage("missing")
        (missing / "bin/plugin.dll").unlink()
        result = self.package_stage(missing)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("declared binary is missing", result.stderr)

    def test_package_rejects_semver_alternatives_and_leading_zero_prerelease(self) -> None:
        alternatives = self.stage("alternatives")
        manifest = json.loads((alternatives / "plugin.json").read_text())
        manifest["dependencies"] = {"sample.core": "^1.0.0 || ^2.0.0"}
        (alternatives / "plugin.json").write_text(json.dumps(manifest))
        result = self.package_stage(alternatives)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("unsupported '||'", result.stderr)

        leading_zero = self.stage("leading-zero", version="1.0.0-01")
        result = self.package_stage(leading_zero)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("leading zero", result.stderr)

    def test_package_does_not_include_output_directory_inside_stage(self) -> None:
        staged = self.stage("nested-output")
        output = staged / "repository"
        result = self.run_cli(PACKAGE, staged, output, "--base-url", "https://files.example/plugins/")
        self.assertEqual(result.returncode, 0, result.stderr)
        with zipfile.ZipFile(output / "nested-output-1.2.3+linux.zip") as opened:
            self.assertEqual(set(opened.namelist()), {"plugin.json", "bin/plugin.dll"})

    def test_package_rejects_staging_directory_as_output(self) -> None:
        staged = self.stage("same-output")
        result = self.run_cli(PACKAGE, staged, staged, "--base-url", "https://files.example/plugins/")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("must differ", result.stderr)

    @unittest.skipUnless(hasattr(Path, "symlink_to"), "symlinks unavailable")
    def test_package_rejects_symlink_input(self) -> None:
        staged = self.stage("symlinked")
        target = self.root / "outside.dll"
        target.write_bytes(b"outside")
        (staged / "bin" / "private.dll").symlink_to(target)
        result = self.package_stage(staged)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("symlink input", result.stderr)

    def test_index_rejects_duplicate_release_without_overwriting_existing_index(self) -> None:
        result = self.package_stage(self.stage("duplicate"))
        self.assertEqual(result.returncode, 0, result.stderr)
        shutil.copy2(self.repository / "duplicate-1.2.3+linux.zip", self.repository / "second.zip")
        index = self.repository / "repo.json"
        index.write_text("sentinel\n", encoding="utf-8")
        result = self.run_cli(INDEX, self.repository, "--base-url", "https://files.example/plugins/")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("repeats release", result.stderr)
        self.assertEqual(index.read_text(encoding="utf-8"), "sentinel\n")

    def test_index_rejects_unsafe_zip_member(self) -> None:
        manifest = {
            "id": "unsafe",
            "version": "1.0.0",
            "binary": "plugin.dll",
            "abi_major": 1,
        }
        archive = self.repository / "unsafe-1.0.0.zip"
        with zipfile.ZipFile(archive, "w") as opened:
            opened.writestr("plugin.json", json.dumps(manifest))
            opened.writestr("plugin.dll", b"payload")
            opened.writestr("../escape", b"bad")
        result = self.run_cli(INDEX, self.repository, "--base-url", "https://files.example/plugins/")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("unsafe ZIP path", result.stderr)

    def test_index_rejects_directory_manifest_or_binary(self) -> None:
        for archive_name, directory_name, binary in (
            ("directory-binary.zip", "plugin.dll/", "plugin.dll"),
            ("directory-manifest.zip", "plugin.json/", "plugin.dll"),
        ):
            archive = self.repository / archive_name
            manifest = {"id": "directory", "version": "1.0.0", "binary": binary, "abi_major": 1}
            with zipfile.ZipFile(archive, "w") as opened:
                if directory_name == "plugin.json/":
                    opened.writestr(directory_name, b"")
                    opened.writestr(binary, b"payload")
                else:
                    opened.writestr("plugin.json", json.dumps(manifest))
                    opened.writestr(directory_name, b"")
            result = self.run_cli(INDEX, self.repository, "--base-url", "https://files.example/plugins/")
            self.assertNotEqual(result.returncode, 0)
            if directory_name == "plugin.json/":
                self.assertIn("root plugin.json", result.stderr)
            else:
                self.assertIn("missing declared binary", result.stderr)
            archive.unlink()

    def test_index_rejects_transport_fields_in_manifest(self) -> None:
        for field in ("download_url", "sha256"):
            archive = self.repository / f"transport-{field}.zip"
            manifest = {
                "id": "transport",
                "version": "1.0.0",
                "binary": "plugin.dll",
                "abi_major": 1,
                field: "publisher-supplied",
            }
            with zipfile.ZipFile(archive, "w") as opened:
                opened.writestr("plugin.json", json.dumps(manifest))
                opened.writestr("plugin.dll", b"payload")
            result = self.run_cli(INDEX, self.repository, "--base-url", "https://files.example/plugins/")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("generated index fields", result.stderr)
            archive.unlink()


if __name__ == "__main__":
    unittest.main()
