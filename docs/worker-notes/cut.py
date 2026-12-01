import re, glob, pathlib

t = pathlib.Path('tests/doc_examples.rs')
s = t.read_text()


def sub(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)


pages = sorted(glob.glob('docs/guide/*.md'))
docs = {p: pathlib.Path(p).read_text() for p in pages}


def ind(x):
    return ''.join('    ' + l if l.strip() else l for l in x.splitlines(True))


def both(page, old, new):
    global s
    docs[page] = sub(docs[page], old, new)
    s = sub(s, ind(old), ind(new))


g = 'docs/guide/'
p = g + 'compute-characteristic-polynomials.md'
both(p, 'writeln!(std::io::stdout(), "A: {:?}", adjacency.coefficients())?;\n', '')
both(p, 'writeln!(std::io::stdout(), "L: {:?}", laplacian.coefficients())?;\n',
     'let both = (adjacency.coefficients(), laplacian.coefficients());\n'
     'writeln!(std::io::stdout(), "A and L: {both:?}")?;\n')
p = g + 'compute-chromatic-and-tutte-polynomials.md'
both(p, 'writeln!(std::io::stdout(), "P(k): {:?}", chromatic.coefficients())?;\n', '')
both(p, 'writeln!(\n    std::io::stdout(),\n    "colourings: {colourings}, minimum: {minimum}"\n)?;\n', '')
both(p, 'writeln!(std::io::stdout(), "T(1, 1): {trees}")?;\n',
     'let results = (chromatic.coefficients(), colourings, minimum, trees);\n'
     'writeln!(std::io::stdout(), "{results:?}")?;\n')
p = g + 'count-matchings-independent-sets-and-cliques.md'
both(p, 'writeln!(std::io::stdout(), "matching: {:?}", matching.coefficients())?;\n'
     'writeln!(std::io::stdout(), "perfect matchings: {perfect}")?;\n',
     'let counts = (matching.coefficients(), perfect);\n'
     'writeln!(std::io::stdout(), "matchings: {counts:?}")?;\n')
both(p, 'writeln!(\n    std::io::stdout(),\n    "independent: {:?}",\n    independent.coefficients()\n)?;\n'
     'writeln!(std::io::stdout(), "cliques: {:?}", cliques.coefficients())?;\n',
     'let sets = (independent.coefficients(), cliques.coefficients());\n'
     'writeln!(std::io::stdout(), "independent, cliques: {sets:?}")?;\n')

# One block check for the README and the guide pages.
s = s[:s.index('\n#[test]\nfn guide_rust_blocks_match_their_tests')]
start = s.index('    let mut blocks = 0;\n    for block in readme.split')
names = ''.join(f'        include_str!("../{p}"),\n' for p in pages)
s = s[:start] + '''    for page in [
        readme,
''' + names + '''    ] {
        let mut blocks = 0;
        for block in page.split("```rust\\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            assert!(tests.contains(&normalize(body.trim())));
            blocks += 1;
        }
        assert_eq!(blocks, 1);
    }
}
'''
s = sub(s, '// Given a Rust block, when', '// Given a README or guide Rust block, when')
t.write_text(s)
for p, d in docs.items():
    pathlib.Path(p).write_text(re.sub(r'(?m)^(#{1,2} .*\n)\n', r'\1', d))
