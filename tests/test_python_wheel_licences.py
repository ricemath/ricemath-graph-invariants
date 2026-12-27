"""Focused checks for Python wheel licence staging and release workflow wiring."""

from __future__ import annotations

import importlib.util
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location(
    "check_wheel_licences", ROOT / "tools/python/check_wheel_licences.py"
)
assert SPEC is not None
assert SPEC.loader is not None
checker = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(checker)


class WheelLicenceTests(unittest.TestCase):
    """Exercise licence staging, wheel verification, and workflow wiring."""

    def test_stage_copies_all_root_licences_and_fails_when_one_is_missing(self) -> None:
        """Stage all files and reject a missing root licence."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "tools/python").mkdir(parents=True)
            (root / "python").mkdir()
            for name in checker.LICENCES:
                (root / name).write_text(name + " text\n", encoding="utf-8")
            script = (ROOT / "tools/python/stage_licences.sh").read_text(encoding="utf-8")
            staged = root / "tools/python/stage_licences.sh"
            staged.write_text(script, encoding="utf-8")
            staged.chmod(0o755)
            result = subprocess.run(
                ["bash", str(staged)], cwd=root, capture_output=True, text=True, check=False
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            for name in checker.LICENCES:
                self.assertEqual(
                    (root / "python" / name).read_text(encoding="utf-8"), name + " text\n"
                )
            (root / "NOTICE").unlink()
            result = subprocess.run(
                ["bash", str(staged)], cwd=root, capture_output=True, text=True, check=False
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("missing root licence file: NOTICE", result.stderr)

    def test_wheel_licences_match_root_ignoring_line_ending_changes(self) -> None:
        """Accept normalized line endings and reject changed licence contents."""
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            entries = {
                f"pyrmathgraphinvariants-1.dist-info/licenses/{name}": (ROOT / name)
                .read_bytes()
                .replace(b"\n", b"\r\n")
                for name in checker.LICENCES
            }
            wheel = folder / "sample.whl"
            with zipfile.ZipFile(wheel, "w") as archive:
                for name, content in entries.items():
                    archive.writestr(name, content)
            self.assertEqual(checker.check_folder(folder), [])
            with zipfile.ZipFile(wheel, "w") as archive:
                for name, content in entries.items():
                    changed_content = b"changed\n" if name.endswith("NOTICE") else content
                    archive.writestr(name, changed_content)
            self.assertTrue(
                any("NOTICE differs" in error for error in checker.check_folder(folder))
            )

    def test_workflow_requires_staging_and_checking_for_each_wheel_build(self) -> None:
        """Reject workflow copies with staging or checking removed."""
        module_spec = importlib.util.spec_from_file_location(
            "check_wheels_workflow", ROOT / "tools/check_wheels_workflow.py"
        )
        assert module_spec is not None
        assert module_spec.loader is not None
        workflow_checker = importlib.util.module_from_spec(module_spec)
        module_spec.loader.exec_module(workflow_checker)
        text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
        self.assertEqual(workflow_checker.check(text), [])
        mutated = text.replace(
            "bash tools/python/stage_licences.sh", "bash tools/python/skip_staging.sh", 1
        )
        self.assertTrue(workflow_checker.check(mutated))
        mutated = text.replace(
            "check_wheel_licences.py wheelhouse", "skip_wheel_check.py wheelhouse", 1
        )
        self.assertTrue(workflow_checker.check(mutated))


if __name__ == "__main__":
    unittest.main()
