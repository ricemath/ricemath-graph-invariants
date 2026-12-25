"""Register of the sources and methods of the public functions (standard library only).

Run `python3 -I tools/bibliography.py --check` (the gate does) or `--write`.
`--root DIR` points at another tree (the tests use a small sample). See docs/bibliography/README.md.
"""

import pathlib
import re
import sys
import tomllib
from collections.abc import Iterator

HERE = pathlib.Path(__file__).resolve().parents[1]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
READ_WORDS = {
    "direct": "read directly by the author of this entry",
    "via": "taken from another work that was read",
    "none": "not read; the entry names it, nobody checked the text",
}
BASE = "https://github.com/ricemath/ricemath-graph-invariants/blob/main/"
PUB_FN = re.compile(r"^(\s*)pub\s+(?:(?:const|unsafe)\s+)*fn\s+(\w+)")
CTX = re.compile(r"^(?:pub\s+)?(?:impl(?:<[^>]*>)?\s+(?:[\w:<>' ]+?\s+for\s+)?|trait\s+)(\w+)")
SECTION = re.compile(r"^\s*///\s?# (.*)$")


class Reg:
    """The register files of one tree."""

    def __init__(self, root: pathlib.Path) -> None:
        """Load the register files of a tree."""
        self.root = root
        b = root / "docs/bibliography"
        self.works = self.toml(b / "works.toml")
        self.funcs = self.toml(b / "functions.toml")
        self.gaps = self.table(root / "docs/missing-citations.txt")
        self.first = set(self.table(b / "first-gaps.txt"))
        self.public = self.scan()

    @staticmethod
    def toml(path: pathlib.Path) -> dict:
        """Toml (see the module text)."""
        return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}

    @staticmethod
    def table(path: pathlib.Path) -> dict[str, str]:
        """Table (see the module text)."""
        out: dict[str, str] = {}
        if path.is_file():
            for line in path.read_text(encoding="utf-8").splitlines():
                if line.strip() and not line.startswith("#"):
                    name, _, reason = line.partition("\t")
                    out[name.strip()] = reason.strip()
        return out

    def scan(self) -> dict[str, tuple[str, int]]:
        """Map each public function name to (file, line) outside the test modules."""
        found: dict[str, tuple[str, int]] = {}
        for path in sorted((self.root / "src").glob("*.rs")):
            ctx = ""
            for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
                if line.startswith("#[cfg(test)]"):
                    break
                if m := CTX.match(line):
                    ctx = m.group(1)
                elif line.startswith("}"):
                    ctx = ""
                if m := PUB_FN.match(line):
                    name = m.group(2) if not m.group(1) else f"{ctx}::{m.group(2)}"
                    found[name] = (str(path.relative_to(self.root)), i)
        return found

    def entry(self, name: str) -> tuple[str, dict] | None:
        """Give (key, entry) for a name, through a `Type::*` entry when it covers the name."""
        if name in self.funcs:
            return name, self.funcs[name]
        if "::" in name:
            wild = name.partition("::")[0] + "::*"
            if name in self.funcs.get(wild, {}).get("covers", []):
                return wild, self.funcs[wild]
        return None

    def heading_ok(self, method: str) -> bool:
        """Heading ok (see the module text)."""
        path, _, anchor = method.partition("#")
        f = self.root / path
        if not f.is_file():
            return False
        for line in f.read_text(encoding="utf-8").splitlines():
            if line.startswith("#") and slug(line.lstrip("#").strip()) == anchor:
                return True
        return False

    def section(self, method: str) -> str:
        """Section (see the module text)."""
        path, _, anchor = method.partition("#")
        out, on = [], False
        for line in (self.root / path).read_text(encoding="utf-8").splitlines():
            if line.startswith("#"):
                on = slug(line.lstrip("#").strip()) == anchor
            elif on:
                out.append(line)
        return "\n".join(out)

    def complete(self, name: str, seen: frozenset = frozenset()) -> bool:
        """Complete (see the module text)."""
        hit = self.entry(name)
        if hit is None or name in seen:
            return False
        e = hit[1]
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), seen | {name})
        method = e.get("method", "")
        if kind in ("definition", "derived"):
            word = "Definition:" if kind == "definition" else "Derivation:"
            return self.heading_ok(method) and word in self.section(method)
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator", "missing") not in ("", "missing")
            for r in e.get("refs", [])
        )


def slug(heading: str) -> str:
    """Slug (see the module text)."""
    return re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")


def check_names(reg: Reg) -> list[str]:
    """Check the public names against the entries and the gap list."""
    errs = [
        f"{n}: no entry. Add it to docs/bibliography/functions.toml with its method "
        "section, or add `name<TAB>reason` to docs/missing-citations.txt"
        for n in reg.public
        if reg.entry(n) is None and n not in reg.gaps
    ]
    for name, reason in reg.gaps.items():
        if name not in reg.public:
            errs.append(f"{name}: the gap list names a function not in src/. Remove the line")
        if name not in reg.first:
            errs.append(
                f"{name}: not in docs/bibliography/first-gaps.txt. "
                "The gap list may only get shorter"
            )
        if not reason:
            errs.append(f"{name}: the gap list needs a reason after the TAB")
        if reg.entry(name) is not None and reg.complete(name):
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
    return errs


def check(reg: Reg) -> list[str]:
    """Check the whole register and give the faults."""
    errs = check_names(reg)
    for key, e in reg.funcs.items():
        names = e.get("covers", []) if key.endswith("::*") else [key]
        for n in names:
            if n not in reg.public:
                errs.append(f"{n}: the entry names a function not in src/. Remove or rename it")
        errs += check_entry(reg, key, e)
        if key.endswith("::*"):
            continue
        if not reg.complete(key) and key not in reg.gaps:
            errs.append(
                f"{key}: not complete and not in the gap list. Add a locator with read direct or "
                "via, a full derivation, or a line in docs/missing-citations.txt"
            )
    errs += check_specs(reg)
    errs += check_files(reg)
    return errs


def check_entry(reg: Reg, key: str, e: dict) -> list[str]:
    """Check entry (see the module text)."""
    errs = []
    kind = e.get("kind")
    if kind not in KINDS:
        errs.append(f"{key}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if e.get("of") not in reg.public:
            errs.append(f"{key}: same-as needs `of` = a public function")
        return errs
    if "method" not in e or not reg.heading_ok(e["method"]):
        errs.append(
            f"{key}: the method heading is missing. Write a section at "
            f"{e.get('method', 'docs/methods/<module>.md#<heading>')}"
        )
    for r in e.get("refs", []):
        w = r.get("work")
        if w not in reg.works:
            errs.append(
                f"{key}: the ref names the work {w!r}, which is not in docs/bibliography/works.toml"
            )
        if r.get("read") not in READS:
            errs.append(f"{key}: ref {w}: read must be direct, via or none")
        if r.get("read") == "via" and r.get("via") not in reg.works:
            errs.append(f"{key}: ref {w}: read via needs `via` = the key of the work that was read")
        if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
            errs.append(f"{key}: ref {w}: a direct or via ref needs a locator that was read")
    return errs


def spec_citations(reg: Reg) -> Iterator[tuple[str, str, str]]:
    """Spec citations (see the module text)."""
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]:
            head = re.split(r"^\S", block, maxsplit=1, flags=re.MULTILINE)[0]
            work = re.search(r"^\s+work:\s*(\S+)", head, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\S+)", head, re.MULTILINE)
            if work and read:
                yield path.name, work.group(1), read.group(1)


def check_specs(reg: Reg) -> list[str]:
    """Check specs (see the module text)."""
    errs = []
    best: dict[str, int] = {}
    for e in reg.funcs.values():
        for r in e.get("refs", []):
            best[r.get("work", "")] = max(
                best.get(r.get("work", ""), 0), READS.get(r.get("read"), 0)
            )
    for spec, work, read in spec_citations(reg):
        if work not in reg.works:
            errs.append(f"spec/{spec}: work {work!r} is not in docs/bibliography/works.toml")
        elif READS.get(read, 0) > best.get(work, 0):
            errs.append(f"spec/{spec}: read {read} for {work} says more than the register does")
    return errs


def short(w: dict) -> str:
    """Short (see the module text)."""
    names = [a.split(",")[0] for a in w.get("authors", [])]
    who = names[0] if len(names) == 1 else " and ".join(names[:2]) if names else "?"
    return f"{who} ({w['year']})" if "year" in w else who


def cite(w: dict) -> str:
    """Cite (see the module text)."""
    out = ", ".join(w.get("authors", []))
    if "year" in w:
        out += f" ({w['year']})"
    out += f". {w.get('title', '')}"
    for k in ("container", "volume", "issue", "pages", "publisher", "edition"):
        if k in w:
            out += f", {k} {w[k]}" if k in ("volume", "issue", "pages", "edition") else f", {w[k]}"
    if "doi" in w:
        out += f". DOI {w['doi']}"
    return out + f". Kind: {w.get('kind', '?')}. Data checked: {w.get('checked', 'no')}."


def ref_line(reg: Reg, r: dict) -> str:
    """Ref line (see the module text)."""
    w = reg.works.get(r.get("work"), {})
    via = f" (via {short(reg.works.get(r.get('via'), {}))})" if r.get("read") == "via" else ""
    return (
        f"{short(w)}, {w.get('title', '?')}: locator {r.get('locator', 'missing')}; "
        f"read: {r.get('read')}{via}; role: {r.get('role', 'see-also')}"
    )


def function_lines(reg: Reg, name: str) -> list[str]:
    """Give the lines of the register for one function."""
    _, e = reg.entry(name) or (name, {})
    out = []
    if e.get("kind") == "same-as":
        out.append(f"Same method as `{e['of']}`.")
    else:
        out.append(f"Kind: {e.get('kind')}. Method: `{e.get('method')}`")
    out.extend(ref_line(reg, r) for r in e.get("refs", []))
    if name in reg.gaps:
        out.append(f"Gap: {reg.gaps[name]}")
    return out


def expected(reg: Reg) -> dict[str, str]:
    """Give the text of every written file under the root."""
    files: dict[str, str] = {}
    used: dict[str, list[str]] = {}
    for key, e in reg.funcs.items():
        for ref in e.get("refs", []):
            used.setdefault(ref.get("work", ""), []).append(key)
    bib = []
    page = [
        "# Bibliography",
        "",
        "Each work that a function names, the functions that use it and what was read.",
        "",
    ]
    for k, w in sorted(reg.works.items()):
        fields = [
            f"  author = {{{' and '.join(w.get('authors', []))}}}",
            f"  title = {{{w.get('title', '')}}}",
        ]
        for f in (
            "year",
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        ):
            fields += [
                f"  {f if f != 'container' else 'journal'} = {{{w[f]}}}" for f in (f,) if f in w
            ]
        bib.append(f"@misc{{{k},\n" + ",\n".join(fields) + "\n}\n")
        reads = sorted(
            {
                x.get("read")
                for e in reg.funcs.values()
                for x in e.get("refs", [])
                if x.get("work") == k
            }
        )
        words = "; ".join(READ_WORDS[x] for x in reads if x in READ_WORDS) or "no function names it"
        page += [
            f"## {k}",
            "",
            cite(w),
            "",
            f"Read state: {words}.",
            "",
            "Functions: " + (", ".join(f"`{x}`" for x in sorted(set(used.get(k, [])))) or "none"),
            "",
        ]
    files["docs/bibliography/works.bib"] = "\n".join(bib)
    files["docs/pages/bibliography.md"] = "\n".join(page)
    return files


def counts(reg: Reg) -> tuple[int, int, int]:
    """Count the public functions, the complete ones and the gaps."""
    total = len(reg.public)
    done = sum(1 for n in reg.public if reg.entry(n) and reg.complete(n))
    return total, done, len(reg.gaps)


def readme_line(reg: Reg) -> str:
    """Give the README line with the true counts."""
    total, done, gaps = counts(reg)
    return (
        f"The register of sources: {len(reg.works)} works, {total} public functions, "
        f"{done} with a complete source and method, {gaps} in the gap list. "
        f"See [the bibliography]({BASE}docs/pages/bibliography.md)."
    )


def with_readme(reg: Reg) -> str | None:
    """With readme (see the module text)."""
    p = reg.root / "README.md"
    if not p.is_file():
        return None
    text, line = p.read_text(encoding="utf-8"), readme_line(reg)
    lines = text.split("\n")
    for i, old in enumerate(lines):
        if old.startswith("The register of sources:"):
            lines[i] = line
            return "\n".join(lines)
    for i, old in enumerate(lines):
        if old.startswith("[PROVENANCE.md]"):
            lines.insert(i + 1, line)
            return "\n".join(lines)
    return text


def doc_block(lines: list[str], at: int) -> tuple[int, int]:
    """Doc block (see the module text)."""
    start = at
    while start > 0 and re.match(r"^\s*(///|#\[)", lines[start - 1]):
        start -= 1
    return start, at


def with_rustdoc(reg: Reg, rel: str) -> str:
    """With rustdoc (see the module text)."""
    path = reg.root / rel
    lines = path.read_text(encoding="utf-8").split("\n")
    for name, (f, at) in sorted(reg.public.items(), key=lambda kv: -kv[1][1]):
        if f != rel or reg.entry(name) is None:
            continue
        start, end = doc_block(lines, at)
        indent = lines[at][: len(lines[at]) - len(lines[at].lstrip())]
        blank = f"{indent}///"
        core = [f"{indent}/// # References", blank]
        core += [f"{indent}/// - {x}" for x in function_lines(reg, name)]
        block = lines[start:end]
        heads = [(i, m.group(1)) for i, b in enumerate(block) if (m := SECTION.match(b))]
        doc_end = next(
            (i for i, b in enumerate(block) if not b.lstrip().startswith("///")), len(block)
        )
        old = next((i for i, h in heads if h == "References"), None)
        if old is not None:
            nxt = next((i for i, h in heads if i > old), None)
            stop = nxt if nxt is not None else doc_end
            block[old:stop] = core + ([blank] if nxt is not None else [])
        else:
            at_num = next((i for i, h in heads if h == "Number type"), None)
            pos = at_num if at_num is not None else doc_end
            lead = [] if pos == 0 or block[pos - 1].strip() == "///" else [blank]
            block[pos:pos] = lead + core + ([blank] if at_num is not None else [])
        lines[start:end] = block
    return "\n".join(lines)


def with_functions_page(reg: Reg) -> str | None:
    """With functions page (see the module text)."""
    p = reg.root / "docs/pages/functions.md"
    if not p.is_file():
        return None
    out, cur = [], None
    for line in p.read_text(encoding="utf-8").split("\n"):
        if line.startswith("**Sources:**"):
            continue
        if m := re.match(r"^#{2,3} (.+?)\s*$", line):
            out = flush(reg, out, cur)
            cur = m.group(1) if line.startswith("###") else None
        out.append(line)
    out = flush(reg, out, cur)
    return "\n".join(out)


def flush(reg: Reg, out: list[str], cur: str | None) -> list[str]:
    """Flush (see the module text)."""
    if cur and reg.entry(cur):
        while out and out[-1] == "":
            out.pop()
        out += [
            "",
            "**Sources:** " + "; ".join(x.rstrip(".") for x in function_lines(reg, cur)) + ".",
            "",
        ]
    return out


def outputs(reg: Reg) -> dict[str, str]:
    """Give the text of every file that --write makes."""
    files = expected(reg)
    for rel in sorted({f for f, _ in reg.public.values()}):
        files[rel] = with_rustdoc(reg, rel)
    for rel, text in (
        ("README.md", with_readme(reg)),
        ("docs/pages/functions.md", with_functions_page(reg)),
    ):
        if text is not None:
            files[rel] = text
    return files


def check_files(reg: Reg) -> list[str]:
    """Check files (see the module text)."""
    errs = []
    for rel, text in outputs(reg).items():
        p = reg.root / rel
        if not p.is_file() or p.read_text(encoding="utf-8") != text:
            errs.append(
                f"{rel}: differs from the generated text. "
                "Run `python3 -I tools/bibliography.py --write`"
            )
    return errs


def main(argv: list[str]) -> int:
    """Run the tool with the arguments and give the exit code."""
    root = HERE
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1]).resolve()
    reg = Reg(root)
    if "--write" in argv:
        for rel, text in outputs(reg).items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            if not p.is_file() or p.read_text(encoding="utf-8") != text:
                p.write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    errs = check(reg)
    for e in errs:
        print("bibliography:", e)
    total, done, gaps = counts(reg)
    print(
        f"bibliography: {total} public functions, {done} complete, "
        f"{gaps} in the gap list, {len(errs)} faults"
    )
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
