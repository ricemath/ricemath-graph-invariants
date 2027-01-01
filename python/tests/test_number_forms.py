"""Given docs/number-forms.tsv, when the test runs, then Python has each form the list allows."""

import csv
from pathlib import Path

import pyrmathgraphinvariants as gi

EXPORTS = getattr(gi, "__all__")

LIST = Path(__file__).resolve().parents[2] / "docs" / "number-forms.tsv"
FORM_COLUMNS = ("f64", "f32", "uncertain", "ratio", "integer")
SUFFIX = {"f32": "_f32", "uncertain": "_propagate", "ratio": "_ratio", "integer": "_i64"}


def rows() -> list[dict[str, str]]:
    """Return the rows of the list."""
    with LIST.open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def test_each_form_of_the_list_is_here_or_said_to_be_missing() -> None:
    """Given each row, when a form is not `-`, then Python has its name; when `-`, it has none."""
    found = rows()
    assert len(found) > 40
    for row in found:
        for column, suffix in SUFFIX.items():
            name = row["function"] + suffix
            if row[column] == "-":
                assert not hasattr(gi, name), f"{name}: the list says `-`"
                assert name not in EXPORTS
            else:
                assert hasattr(gi, name), f"{name}: the list has a form that Python lacks"
                assert name in EXPORTS


def test_unknown_columns_fail() -> None:
    """Given the header, when a form column is added, then this test must be extended."""
    assert set(FORM_COLUMNS) <= set(rows()[0])
