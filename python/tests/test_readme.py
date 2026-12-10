"""Given the PyPI readme, then its example runs and its text is written for package users."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def example_and_output(document: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    _, opened, rest = document.partition("```python\n")
    assert opened
    code, closed, rest = rest.partition("```")
    assert closed
    assert code.strip()
    _, opened, rest = rest.partition("```text\n")
    assert opened
    output, closed, _ = rest.partition("```")
    assert closed
    assert output.strip()
    return code, output


def test_readme_example_output() -> None:
    """Given the readme example, when run, then stdout equals the output block after it."""
    code, expected = example_and_output(readme_text())
    completed = subprocess.run(
        [sys.executable, "-"],
        input=code,
        check=True,
        capture_output=True,
        text=True,
        timeout=20,
    )
    assert completed.stdout == expected, completed.stdout
    assert not completed.stderr, completed.stderr


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the required sections are present."""
    document = readme_text()
    assert document.startswith("# pyrmathgraphinvariants\n")
    for section in ("Install", "Example", "Rust core", "Licence"):
        assert f"\n## {section}\n" in document, section
    install = document.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathgraphinvariants" in install


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are listed, then every link starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", readme_text())
    assert links
    for link in links:
        assert link.startswith("https://"), link


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when searched, then no work text of the repository occurs."""
    document = readme_text()
    for word in FORBIDDEN:
        assert word not in document, word


def test_pyproject_uses_the_readme_file() -> None:
    """Given pyproject.toml, when read, then it names README.md and the project urls."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert project["urls"][key].startswith("https://"), key
