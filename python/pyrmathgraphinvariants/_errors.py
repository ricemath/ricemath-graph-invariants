"""Exceptions copied from the detail of one C call."""

from ctypes import Structure

from ._native import LIB


class GraphInvariantsError(Exception):
    """A native failure with optional numeric detail fields."""

    code: int
    kind: int
    kind_name: str
    position: int | None
    field: str
    reason: str
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, code: int, detail: Structure) -> None:
        """Copy the status, kind, position, and this call's details."""
        self.code = code
        self.kind = LIB.rm_graphinv_error_kind(code)
        self.kind_name = LIB.rm_graphinv_error_kind_name(code).decode()
        self.position = (code >> 8) - 1 if code >= 256 else None
        self.field, self.reason = detail.field.decode(), detail.reason.decode()
        self.expected: int | None = detail.expected if detail.set & 1 else None
        self.found: int | None = detail.found if detail.set & 2 else None
        self.index: int | None = detail.index if detail.set & 4 else None
        self.expected_value: float | None = detail.expected_value if detail.set & 8 else None
        self.found_value: float | None = detail.found_value if detail.set & 16 else None
        super().__init__(f"{self.kind_name}: {self.field}: {self.reason}")


class InvalidInputError(GraphInvariantsError, ValueError):
    """A core input is invalid (kind 1)."""


class NoValueError(GraphInvariantsError, ArithmeticError):
    """The requested value does not exist or overflows (kind 2)."""


class NullPointerError(GraphInvariantsError):
    """A required C pointer is null (kind 3)."""


def check(code: int, detail: Structure) -> None:
    """Raise the exception for a failed call using its own detail struct."""
    if code:
        error = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError}.get(
            LIB.rm_graphinv_error_kind(code), GraphInvariantsError
        )
        raise error(code, detail)
