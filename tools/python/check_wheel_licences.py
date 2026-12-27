#!/usr/bin/env python3
"""Check that every wheel in a folder carries the three root licence texts."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Compare file contents while treating CRLF and CR as LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check_folder(folder: Path) -> list[str]:
    """Return errors for missing or incorrect licence files in any wheel."""
    expected = {name: normalized((ROOT / name).read_bytes()) for name in LICENCES}
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"no wheel files found in {folder}"]
    errors: list[str] = []
    for wheel in wheels:
        try:
            with zipfile.ZipFile(wheel) as archive:
                names = set(archive.namelist())
                for name, content in expected.items():
                    matches = [
                        path for path in names if path.endswith(f".dist-info/licenses/{name}")
                    ]
                    if not matches:
                        errors.append(f"{wheel}: missing *.dist-info/licenses/{name}")
                    elif not any(normalized(archive.read(path)) == content for path in matches):
                        errors.append(f"{wheel}: {name} differs from the root file")
        except (OSError, zipfile.BadZipFile) as error:
            errors.append(f"{wheel}: cannot read wheel: {error}")
    return errors


def main() -> int:
    """Validate the licence files in the requested wheel folder."""
    if len(sys.argv) != 2:
        print(f"usage: {Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    errors = check_folder(Path(sys.argv[1]))
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    print(f"wheel licences: checked {len(list(Path(sys.argv[1]).glob('*.whl')))} wheel(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
