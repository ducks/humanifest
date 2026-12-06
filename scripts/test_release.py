"""Release preparation tests. Never invoke a registry or publish a package."""
import datetime
import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("bump", Path(__file__).with_name("bump-version.py"))
bump = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bump)

class ReleaseTests(unittest.TestCase):
    def test_calendar_increment_and_explicit_validation(self):
        day = datetime.date(2026, 12, 5)
        self.assertEqual(bump.next_version("20260723.0.1", day), "20261205.0.0")
        self.assertEqual(bump.next_version("20261205.0.2", day), "20261205.0.3")
        for invalid in ["20260230.0.0", "1.2.3", "20261205.0.01", "20261205.0.-1"]:
            with self.assertRaises(ValueError):
                bump.validate_version(invalid)

    def test_failed_cargo_check_restores_manifest_and_lock(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "cli").mkdir()
            manifest = root / "cli/Cargo.toml"
            lock = root / "cli/Cargo.lock"
            original = b'[package]\nname = "humanifest"\nversion = "20260723.0.1"\n'
            manifest.write_bytes(original)
            lock.write_bytes(b"original lock")
            def fail(*args, **kwargs):
                lock.write_bytes(b"partial lock")
                raise subprocess.CalledProcessError(1, "cargo")
            with patch.object(bump, "ROOT", root), patch("sys.argv", ["bump-version.py", "--version", "20261205.0.0"]), patch.object(bump.subprocess, "run", side_effect=fail):
                with self.assertRaises(subprocess.CalledProcessError):
                    bump.main()
            self.assertEqual(manifest.read_bytes(), original)
            self.assertEqual(lock.read_bytes(), b"original lock")

    def test_success_updates_only_package_version_and_checks_offline(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "cli").mkdir()
            manifest = root / "cli/Cargo.toml"
            manifest.write_text('[package]\nname = "humanifest"\nversion = "20260723.0.1"\n[dependencies]\nexample = "1"\n')
            (root / "cli/Cargo.lock").write_text("original lock")
            with patch.object(bump, "ROOT", root), patch("sys.argv", ["bump-version.py", "--version", "20261205.0.0"]), patch.object(bump.subprocess, "run") as cargo:
                bump.main()
                self.assertIn("--offline", cargo.call_args.args[0])
                self.assertNotIn("publish", cargo.call_args.args[0])
            self.assertIn('version = "20261205.0.0"', manifest.read_text())
            self.assertIn('example = "1"', manifest.read_text())

if __name__ == "__main__":
    unittest.main()
