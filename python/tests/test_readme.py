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


def examples(document: str) -> list[tuple[str, str]]:
    """Return each python block with the text block right after it ("" when none follows)."""
    blocks = re.findall(r"```(\w+)\n(.*?)```", document, flags=re.DOTALL)
    found = []
    for index, (language, body) in enumerate(blocks):
        if language != "python":
            continue
        following = blocks[index + 1] if index + 1 < len(blocks) else None
        expected = following[1] if following and following[0] == "text" else ""
        found.append((body, expected))
    return found


def test_readme_example_output() -> None:
    """Given every python block of the page, when run, then stdout equals the text block after it."""
    found = examples(readme_text())
    assert len(found) >= 40
    assert sum(1 for _, expected in found if expected) >= 40
    for code, expected in found:
        completed = subprocess.run(
            [sys.executable, "-"],
            input=code,
            check=True,
            capture_output=True,
            text=True,
            timeout=20,
        )
        assert completed.stdout == expected, (code, completed.stdout)
        assert not completed.stderr, completed.stderr


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the sections are present in order."""
    document = readme_text()
    assert document.startswith("# pyrmathgraphinvariants\n")
    headings = re.findall(r"^## (.+)$", document, flags=re.MULTILINE)
    assert headings == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    install = document.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathgraphinvariants" in install
    assert document.rstrip().endswith("<!-- user-page -->")


def test_readme_function_sections() -> None:
    """Given the public functions, when the page is read, then each has a full section."""
    document = readme_text()
    stub = (PYTHON / "pyrmathgraphinvariants" / "__init__.pyi").read_text(
        encoding="utf-8"
    )
    names = [
        name
        for name in re.findall(r"^def ([a-z]\w*)\(", stub, flags=re.MULTILINE)
        if not name.endswith("_f32")
    ]
    assert names
    for name in names:
        assert f"\n### `{name}`\n" in document, name
        section = document.split(f"\n### `{name}`\n", 1)[1].split("\n### ", 1)[0]
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            assert f"**{label}:**" in section, (name, label)


def test_readme_links_are_absolute() -> None:
    """Given the readme, when its links are listed, then each is https:// or a # link."""
    links = re.findall(r"\]\(([^)]*)\)", readme_text())
    assert links
    for link in links:
        assert link.startswith(("https://", "#")), link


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
