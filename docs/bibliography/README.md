# Bibliography register

Every public function shows its sources and its method. `python3 -I tools/bibliography.py --check` (in
`tools/gate.sh`) checks the files below; `--write` makes the generated files.

## Files you write

- `docs/bibliography/works.toml`: one table for each work, `[key]`. Keys: `kind` (paper, book, standard,
  report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the data were
  checked and the date, or "no". A key is the first author and the year (`otter1948`); a work with no
  checked year has no year in its key and no `year`.
- `docs/bibliography/functions.toml`: one table for each public function, `["name"]` or
  `["Type::method"]`. `["Type::*"]` covers the plain accessors that its `covers` list names. Keys:
  `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`, `note`; `of` for a same-as entry.
  A ref is `{ work, locator, read, via, role }`. `read` is `direct`, `via` (then `via` is the key of
  the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
  A work that nobody read has `read = "none"` and `locator = "missing"`.
- `kind` is one of: `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants`,
  `same-as` (a bulk, `_u`, `_into` or typed form of `of`; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates,
  the equation, the steps that the code does, the range and errors, and the source or the derivation.
  A `definition` section has a line that starts with `Definition:`. A `derived` section has a line
  that starts with `Derivation:` with the full derivation from stated equations.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
  `docs/bibliography/first-gaps.txt` holds the names at the start. It only gets shorter.

A function is complete when it is `definition` or `derived` with that text in its section, or has a
ref with a locator and `read` of `direct` or `via`, or is same-as a complete function. Fitted
coefficients cannot be derived. A work that is a paid standard is not read (see `AGENTS.md`).

## Files the tool writes

`docs/bibliography/works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc of
each function that has an entry, a `**Sources:**` line for each function in `docs/pages/functions.md`,
and one line of `README.md` with the true counts. Do not edit them by hand.

## The check fails when

A public function has no entry and is not in the gap list; a complete function is in the gap list; a
gap name is not in `first-gaps.txt`; a name is not in `src/`; a ref names no work; `via` or a heading
is missing; a direct or via ref has no locator; an incomplete function with an entry is not in the gap
list; a spec citation with `work:` says more in `read` than the register does; a written file differs
from what `--write` gives. Each message names the function and what to write.

Part 1 covered `charpoly`, `chromatic`, `families`, `graph` and `independence`. Part 2 covers `matching`,
`metric`, `poly`, `spectrum`, `trees` and `tutte`. Every public function has an entry; the gap list holds
the functions whose source nobody read.
