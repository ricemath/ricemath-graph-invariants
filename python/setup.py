"""Build the C library with Cargo and place it inside a platform wheel."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in wheel
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LIBRARY = {
    "darwin": "libricemath_graph_invariants_capi.dylib",
    "win32": "ricemath_graph_invariants_capi.dll",
}.get(sys.platform, "libricemath_graph_invariants_capi.so")


class BuildWithCargo(build_py):
    """Run the release Cargo build of the C library and copy it into `_lib/`."""

    def run(self) -> None:
        """Build the Python files, then the C library next to them."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmgraphinvariants wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        package = "ricemath-graph-invariants-capi"
        command = [cargo, "build", "--release", "--locked", "--manifest-path", manifest]
        self.spawn([*command, "-p", package])
        target_dir = Path(os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")))
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = target_dir / triple / "release" if triple else target_dir / "release"
        destination = Path(self.build_lib) / "pyrmgraphinvariants" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / LIBRARY, destination / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        platform = super().get_tag()[2]
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution that holds a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part so the wheel gets a platform tag."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithCargo, "bdist_wheel": PlatformWheel},
)
