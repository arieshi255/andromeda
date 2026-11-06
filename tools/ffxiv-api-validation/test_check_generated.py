import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


spec = importlib.util.spec_from_file_location("check_generated", Path(__file__).with_name("check_generated.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


class GeneratedCheckTests(unittest.TestCase):
    def invoke(self, body, deadline=5, timings=False):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            manifest = root / "Cargo.toml"
            manifest.write_text('[package]\nname="test"\nversion="0.0.0"\n')
            (root / "lib.rs").write_text("pub struct GenuineInput;\n")
            cargo = root / "cargo"
            cargo.write_text("#!/usr/bin/env python3\n" + body)
            cargo.chmod(0o755)
            with patch.dict(os.environ, {"PATH": str(root) + os.pathsep + os.environ["PATH"]}):
                result = runner.check(manifest, root / "target", root / "evidence", deadline, timings)
            self.assertEqual(result, json.loads((root / "evidence/result.json").read_text()))
            return result

    def test_requires_positive_cargo_completion(self):
        self.assertFalse(self.invoke('print("nothing compiled")\n')["passed"])
        self.assertFalse(self.invoke('print(\'{"reason":"build-finished","success":false}\')\n')["passed"])
        self.assertTrue(self.invoke('print(\'{"reason":"build-finished","success":true}\')\n')["passed"])

    def test_exit_status_cannot_be_replaced_by_success_record(self):
        self.assertFalse(self.invoke('print(\'{"reason":"build-finished","success":true}\')\nraise SystemExit(1)\n')["passed"])

    def test_deadline_is_not_success(self):
        result = self.invoke("import time\ntime.sleep(30)\n", deadline=0.1)
        self.assertTrue(result["timedOut"])
        self.assertFalse(result["passed"])

    def test_encoded_flags_are_preserved_when_timings_are_added(self):
        with patch.dict(os.environ, {"CARGO_ENCODED_RUSTFLAGS": "-C\x1fdebuginfo=1"}):
            result = self.invoke(
                "import os\nassert os.environ['CARGO_ENCODED_RUSTFLAGS'] == '-C\\x1fdebuginfo=1\\x1f-Ztime-passes'\n"
                'print(\'{"reason":"build-finished","success":true}\')\n', timings=True)
        self.assertTrue(result["passed"])


if __name__ == "__main__":
    unittest.main()
