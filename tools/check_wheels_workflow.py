"""Check .github/workflows/wheels.yml with plain text rules (standard library only).

The workflow cannot run in the factory, so the gate checks its structure offline:
the py-v* trigger, the job order (publish needs wheels), the id-token permission only on
publish, the version check before the upload, and a 40-hex commit pin with a version
comment on every uses: line. It also fails when any file under .github/workflows/ names a
retired macOS runner (macos-13 or macos-14), and when the version in python/pyproject.toml
differs from the version in the root Cargo.toml. Run with --self-test to check that each rule
rejects a bad file.
"""

import pathlib
import re
import sys
import tomllib

CARGO = pathlib.Path("Cargo.toml")
PYPROJECT = pathlib.Path("python/pyproject.toml")
WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
WORKFLOW_DIR = pathlib.Path(".github/workflows")
RETIRED_RUNNER = re.compile(r"macos-1[34](?![0-9])")
ML = re.MULTILINE
PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@[0-9a-f]{40} # v\d+(?:\.\d+)*\s*$"
)
STABLE_TOOLCHAIN_PIN = re.compile(
    r"^\s*(?:-\s+)?uses:\s+dtolnay/rust-toolchain@[0-9a-f]{40} # stable\s*$"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH_ACTION = "pypa/gh-action-pypi-publish@"
# A commit that does not exist in pypa/gh-action-pypi-publish: the first release failed on it.
BAD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PUBLISH_SHA = "7245906fb61fa33a13554f9d5fb856fe61758086"  # pypa/gh-action-pypi-publish v1.14.3
USES_SHA = re.compile(r"^\s*(?:-\s+)?uses:\s+[^\s@]+@(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
Jobs = list[tuple[str, list[str]]]

# Each rule of the publish job: a regular expression that must match, and the error text.
PUBLISH_RULES = (
    (r"^    needs:\s*\[?\s*wheels\s*\]?\s*$", "publish must need wheels"),
    (r"^    runs-on:\s*ubuntu-24\.04\s*$", "publish must run on ubuntu-24.04"),
    (
        r"^    if:\s*startsWith\(github\.ref,\s*'refs/tags/py-v'\)\s*$",
        "publish must run only when github.ref starts with refs/tags/py-v",
    ),
    (r"^    environment:\n      name: pypi\n", "publish must use the environment pypi"),
    (
        r"^      url: https://pypi\.org/p/pyrmathgraphinvariants\s*$",
        "publish environment url must be https://pypi.org/p/pyrmathgraphinvariants",
    ),
    (
        r"^    permissions:\n(?:      [a-z-]+: [a-z]+\n)*      id-token: write\n",
        "publish must have permissions id-token: write",
    ),
    (r"^      contents: read\s*$", "publish must have permissions contents: read"),
)


def split_jobs(lines: list[str]) -> tuple[list[str], Jobs]:
    """Return the top-level lines and an ordered list of (job name, job lines)."""
    top: list[str] = []
    jobs: Jobs = []
    current: tuple[str, list[str]] | None = None
    in_jobs = False
    for line in lines:
        if re.match(r"^\S", line):
            in_jobs = line.rstrip() == "jobs:"
            current = None
            top.append(line)
            continue
        match = JOB.match(line) if in_jobs else None
        if match:
            current = (match.group(1), [])
            jobs.append(current)
        elif current is not None:
            current[1].append(line)
        else:
            top.append(line)
    return top, jobs


def check_trigger(top: list[str], errors: list[str]) -> None:
    """Check the on: block and the workflow-level permissions."""
    text = "\n".join(top)
    if not re.search(r"^on:\s*$", text, ML):
        errors.append("no 'on:' block")
    tags = re.findall(r"^    tags:\s*\[(.*)\]\s*$", text, ML)
    if len(tags) != 1:
        errors.append("on.push needs exactly one 'tags: [...]' line")
    else:
        values = [v.strip().strip("\"'") for v in tags[0].split(",") if v.strip()]
        if values != ["py-v*"]:
            errors.append(f"on.push.tags must be exactly py-v*, found {values}")
    if not re.search(r"^  workflow_dispatch:\s*$", text, ML):
        errors.append("workflow_dispatch trigger missing")
    if "id-token" in text:
        errors.append("id-token permission must not be set at workflow level")


def check_jobs(jobs: Jobs, errors: list[str]) -> None:
    """Check the job order and the settings of the publish job."""
    names = [name for name, _ in jobs]
    if names != ["wheels", "sdist", "freethreaded", "publish"]:
        errors.append(f"jobs must be wheels, sdist, freethreaded, then publish, found {names}")
        return
    if "id-token" in "\n".join("\n".join(lines) for _, lines in jobs[:-1]):
        errors.append("id-token permission must be only on publish")
    # Publish needs wheels only: the sdist and freethreaded jobs upload artifacts named extra-.
    for name, lines in jobs[1:3]:
        uploads = re.findall(r"^          name: (\S.*)$", "\n".join(lines), ML)
        if not uploads or not all(upload.startswith("extra-") for upload in uploads):
            errors.append(f"the artifacts of the {name} job must have names that start with extra-")
    publish_lines = jobs[-1][1]
    publish = "\n".join(publish_lines) + "\n"
    errors.extend(message for rule, message in PUBLISH_RULES if not re.search(rule, publish, ML))
    if re.search(r"secrets\.|password:|api-token", publish):
        errors.append("publish must not use a token or a secret")
    check_publish_steps(publish_lines, errors)


def step_lines(lines: list[str], number: int) -> list[str]:
    """Return the lines from `number` to the start of the next step."""
    end = number + 1
    while end < len(lines) and not lines[end].startswith("      - "):
        end += 1
    return lines[number:end]


def find_steps(lines: list[str]) -> tuple[int | None, int | None, int | None]:
    """Return the line numbers of the download, version check and upload steps."""
    download = version = upload = None
    for number, line in enumerate(lines):
        if "actions/download-artifact@" in line and download is None:
            download = number
        if "python/pyproject.toml" in line and version is None:
            rest = "\n".join(step_lines(lines, number))
            if "${TAG#py-v}" in rest and "exit 1" in rest:
                version = number
        if PUBLISH_ACTION in line:
            upload = number
    return download, version, upload


def check_publish_steps(lines: list[str], errors: list[str]) -> None:
    """Check the steps of publish: download, version check, then upload."""
    download, version, upload = find_steps(lines)
    text = "\n".join(lines)
    if download is None:
        errors.append("publish must download the wheels with actions/download-artifact")
    settings = ("pattern: wheels-*", "merge-multiple: true", "path: dist")
    errors.extend(f"download-artifact needs '{s}'" for s in settings if s not in text)
    if version is None:
        errors.append("publish needs the version check of python/pyproject.toml against the tag")
    if "pyrmathgraphinvariants-*) ;;" not in text:
        errors.append("publish must check that every file in dist starts with the package name")
    if upload is None:
        errors.append("publish must run pypa/gh-action-pypi-publish")
    elif "packages-dir: dist" not in "\n".join(lines[upload:]):
        errors.append("pypa/gh-action-pypi-publish needs packages-dir: dist")
    if download is None or version is None or upload is None:
        return
    if not download < version < upload:
        errors.append("publish step order must be download, version check, upload")


def check_pins(lines: list[str], errors: list[str]) -> None:
    """Check that every uses: line pins a 40-hex commit with a version comment."""
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*#", line):
            continue
        if USES.match(line) and not (PIN.match(line) or STABLE_TOOLCHAIN_PIN.match(line)):
            errors.append(f"line {number}: uses: must pin a 40-hex commit with a version comment")
    if "owner: confirm the SHA" in "\n".join(lines):
        errors.append("remove the 'owner: confirm the SHA' comment")


def check_action_pins(name: str, text: str) -> list[str]:
    """Return one error per bad pin: the old publish commit, or a sha not 40 hex."""
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"^\s*#", line):
            continue
        if BAD_PUBLISH_PIN in line:
            errors.append(
                f"{name} line {number}: pypa/gh-action-pypi-publish pins a missing commit"
            )
        match = USES_SHA.match(line)
        if match and not FULL_SHA.match(match.group(1)):
            errors.append(f"{name} line {number}: uses: sha is not 40 lowercase hex characters")
    return errors


def wheel_build_steps(jobs: Jobs) -> list[tuple[str, list[str], int]]:
    """Return each wheel build and its enclosing workflow step."""
    wheel_builds: list[tuple[str, list[str], int]] = []
    for job_name, job_lines in jobs:
        if job_name == "sdist":
            continue
        for number, line in enumerate(job_lines):
            if "maturin build" in line:
                # The Linux command is inside a heredoc; the YAML run block is its step.
                start = number
                while start > 0 and not job_lines[start].startswith("      - "):
                    start -= 1
                end = number + 1
                while end < len(job_lines) and not job_lines[end].startswith("      - "):
                    end += 1
                wheel_builds.append((job_name, job_lines[start:end], number - start))
    return wheel_builds


def check_one_wheel_build(
    job_name: str, step: list[str], build_offset: int, errors: list[str]
) -> None:
    """Check staging and licence contents in one wheel build step."""
    if "tools/python/stage_licences.sh" not in "\n".join(step[:build_offset]):
        errors.append(
            f"{job_name} maturin build step must call tools/python/stage_licences.sh first"
        )
    step_text = "\n".join(step)
    build_at = step_text.find("maturin build")
    check_at = step_text.find("tools/python/check_wheel_licences.py")
    if check_at < build_at:
        check_at = step_text.find("tools/python/check_wheel_licences.py", build_at)
    if check_at < build_at:
        errors.append(f"{job_name} wheel build step must check wheel licences after build")


def check_wheel_build_steps(jobs: Jobs, errors: list[str]) -> None:
    """Require licence staging and content checks around every wheel build/upload."""
    wheel_builds = wheel_build_steps(jobs)
    if not wheel_builds:
        errors.append("workflow must build at least one wheel")
    for job_name, step, build_offset in wheel_builds:
        check_one_wheel_build(job_name, step, build_offset, errors)
    for job_name, job_lines in jobs:
        if job_name not in {"wheels", "freethreaded"}:
            continue
        upload = next(
            (n for n, line in enumerate(job_lines) if "actions/upload-artifact@" in line), None
        )
        if upload is None or "tools/python/check_wheel_licences.py" not in "\n".join(
            job_lines[:upload]
        ):
            errors.append(f"{job_name} job must check wheel licences before upload")


def check(text: str) -> list[str]:
    """Return the errors of the workflow text (empty when it is correct)."""
    lines = text.splitlines()
    errors: list[str] = []
    top, jobs = split_jobs(lines)
    check_trigger(top, errors)
    check_jobs(jobs, errors)
    check_wheel_build_steps(jobs, errors)
    check_pins(lines, errors)
    return errors


def check_runners(name: str, text: str) -> list[str]:
    """Return one error for each line of a workflow file that names a retired macOS runner."""
    return [
        f"{name} line {number}: GitHub retired this macOS runner: {match.group(0)}"
        for number, line in enumerate(text.splitlines(), 1)
        for match in RETIRED_RUNNER.finditer(line)
    ]


def check_versions(cargo: str, pyproject: str) -> list[str]:
    """Return an error when the Python package version is not the crate version."""
    crate = tomllib.loads(cargo)["package"]["version"]
    package = tomllib.loads(pyproject)["project"].get("version")
    if package == crate:
        return []
    return [f"{PYPROJECT} version {package} differs from {CARGO} version {crate}"]


MUTATIONS = (
    ('tags: ["py-v*"]', 'tags: ["v*"]'),
    ('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]'),
    ("  workflow_dispatch:\n", ""),
    ("    needs: wheels\n", ""),
    ("      id-token: write\n", "      id-token: none\n"),
    ("permissions:\n  contents: read\n", "permissions:\n  contents: read\n  id-token: write\n"),
    ("    if: startsWith(github.ref, 'refs/tags/py-v')\n", ""),
    ("${TAG#py-v}", "${TAG}"),
    ("            exit 1\n", ""),
    ("pyrmathgraphinvariants-*) ;;", "*) ;;"),
    ("pattern: wheels-*", "pattern: wheel"),
    ("packages-dir: dist", "packages-dir: wheelhouse"),
    ("      name: pypi\n", "      name: release\n"),
    ("9000827ccba6bdab643e8b6fd33ac0654aef8333", "v8"),
    (" # v7.0.2", ""),
    ("  publish:\n", "  upload:\n"),
    ("name: extra-sdist", "name: wheels-sdist"),
    ("name: extra-freethreaded-", "name: wheels-freethreaded-"),
    ("  sdist:\n", "  source:\n"),
)


def self_test(text: str) -> list[str]:
    """Return the failures: the real file must pass and each mutation must fail."""
    failures = []
    if check(text):
        failures.append("the real workflow does not pass")
    for old, new in MUTATIONS:
        if old not in text:
            failures.append(f"mutation source not found: {old!r}")
        elif not check(text.replace(old, new, 1)):
            failures.append(f"mutation not rejected: {old!r} -> {new!r}")
    return failures


def self_test_runners(text: str) -> list[str]:
    """Return the failures: the real files pass and each retired runner is rejected."""
    failures = [f"retired runner in the real file: {e}" for e in check_runners("wheels.yml", text)]
    for current, retired in (("macos-15-intel", "macos-13"), ("macos-15", "macos-14")):
        if f"os: {current}," not in text:
            failures.append(f"runner not found in the workflow: {current}")
        elif not check_runners("wheels.yml", text.replace(f"os: {current},", f"os: {retired},", 1)):
            failures.append(f"retired runner not rejected: {retired}")
    return failures


SELF_TEST_PINS = (
    ("bad pin", f"      - uses: {BAD_PUBLISH_PIN} # v1.14.3\n", True),
    ("short sha", "      - uses: actions/checkout@9000827ccba6 # v7.0.2\n", True),
    ("short toolchain sha", "      - uses: dtolnay/rust-toolchain@e97e2d8cc328 # stable\n", True),
    (
        "stable toolchain",
        "      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n",
        False,
    ),
    (
        "stable other action",
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # stable\n",
        True,
    ),
    (
        "correct file",
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PUBLISH_SHA} # v1.14.3\n",
        False,
    ),
)


def self_test_pins() -> list[str]:
    """Return the failures: bad pin and short sha are rejected, correct file passes."""
    failures = []
    for label, text, should_fail in SELF_TEST_PINS:
        errors = check_action_pins("case", text)
        check_pins(text.splitlines(), errors)
        failed = bool(errors)
        if failed != should_fail:
            expected = "reject" if should_fail else "pass"
            failures.append(f"action pin self-test {label}: expected {expected}")
    return failures


def self_test_versions(cargo: str, pyproject: str) -> list[str]:
    """Return the failures: the real files pass and a different version on either side fails."""
    failures = check_versions(cargo, pyproject)
    version = tomllib.loads(cargo)["package"]["version"]
    line = f'\nversion = "{version}"\n'
    other = f'\nversion = "{version}.post1"\n'
    if line not in cargo or line not in pyproject:
        return [*failures, "version line not found in Cargo.toml or pyproject.toml"]
    if not check_versions(cargo, pyproject.replace(line, other, 1)):
        failures.append("different pyproject.toml version not rejected")
    if not check_versions(cargo.replace(line, other, 1), pyproject):
        failures.append("different Cargo.toml version not rejected")
    return failures


def main() -> int:
    """Check the workflow, or run the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    cargo = CARGO.read_text(encoding="utf-8")
    pyproject = PYPROJECT.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(text) + self_test_runners(text) + self_test_pins()
        failures += self_test_versions(cargo, pyproject)
        for failure in failures:
            print(f"check_wheels_workflow self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print(
            f"check_wheels_workflow self-test: {len(MUTATIONS)} mutations, 2 runners, "
            f"{len(SELF_TEST_PINS)} pin cases, 2 version differences rejected"
        )
        return 0
    errors = check(text)
    for other in sorted(WORKFLOW_DIR.glob("*.y*ml")):
        other_text = other.read_text(encoding="utf-8")
        errors.extend(check_runners(str(other), other_text))
        errors.extend(check_action_pins(str(other), other_text))
    versions = check_versions(cargo, pyproject)
    for error in errors:
        print(f"gate: ERROR: {WORKFLOW}: {error}", file=sys.stderr)
    for error in versions:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    if errors or versions:
        return 1
    print(f"{WORKFLOW}: trigger, jobs, permissions, version check, pins and runners are correct")
    print(f"{PYPROJECT}: the version is the version of {CARGO}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
