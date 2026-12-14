p = "docs/worker-notes/gen_pages.py"
s = open(p).read()
s = s.replace('("laplacian_spectrum", "LaplacianSpectrum", "spec"', '("laplacian_spectrum", "LaplacianSpectrum", "specmax"')
s = s.replace('("normalized_laplacian_spectrum", "NormalizedLaplacianSpectrum", "spec"', '("normalized_laplacian_spectrum", "NormalizedLaplacianSpectrum", "specmax"')
GO_NEW = '''    if kind == "specmax":
        return head + f"out := make([]float64, g.Order())\\ncount, err := graphinvariants.{go}(&g, out)\\n" + CHK + 'fmt.Printf("%d values, the largest is %.4f\\\\n", count, out[count-1])\\n'
    if kind == "spec":
        return head + f"out'''
s = s.replace('    if kind == "spec":\n        return head + f"out', GO_NEW, 1)
PL_NEW = '''    if kind == "specmax":
        return use + f"my @out = (0) x $g->order;\\nmy $count = {rust}( $g, \\\\@out );\\n" + 'printf "%d values, the largest is %.4f\\\\n", $count, $out[-1];\\n'
    if kind == "spec":
        return use + f"my @out'''
s = s.replace('    if kind == "spec":\n        return use + f"my @out', PL_NEW, 1)
s = s.replace('if kind == "spec":\n            rows', 'if kind in ("spec", "specmax"):\n            rows')
s = s.replace('if kind == "spec":\n                ks', 'if kind in ("spec", "specmax"):\n                ks')
s = s.replace('        if kind == "spec":\n            extra', '        if kind in ("spec", "specmax"):\n            extra')
s = s.replace('"spec": "(int, error)"', '"spec": "(int, error)", "specmax": "(int, error)"')
s = s.replace('"spec": "integer"', '"spec": "integer", "specmax": "integer"')
s = s.replace('("g *Graph, out []T" if kind == "spec" else', '("g *Graph, out []T" if kind in ("spec", "specmax") else')
s = s.replace("{'[T Float]' if kind == 'spec' else ''}", "{'[T Float]' if kind in ('spec', 'specmax') else ''}")
s = s.replace('("$g, \\\\@out" if kind == "spec" else', '("$g, \\\\@out" if kind in ("spec", "specmax") else')
s = s.replace('extra = " The values are in `out`, from low to high." +', 'extra = ("" if "`out`" in d["res"] else " The values are in `out`, from low to high.") +')
s = s.replace('A(f"- **Errors:** {errs}\\n")', 'A(f"- **Errors:**{errs}\\n" if errs.startswith("\\n") else f"- **Errors:** {errs}\\n")')
open(p, "w").write(s)
