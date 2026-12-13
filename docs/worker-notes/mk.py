f = open("docs/pages/functions.md").read().split("\n")
langs = f[2]
foot = f[f.index("---"):]
P = "https://github.com/ricemath/ricemath-graph-invariants/blob/main"
py, c, ex = ("Python", "python/README.md"), ("C", "docs/c-api.md"), ("Excel", "docs/excel.md")
rows = [("r","R","R scripts",py),("java","Java","Java programs",c),("ada","Ada","Ada programs",c),
("kotlin","Kotlin","Kotlin programs",c),("fortran","Fortran","Fortran programs",c),
("csharp","C# and .NET",".NET programs",c),("php","PHP","PHP scripts",py),
("swift","Swift","Swift programs",c),("vb","Visual Basic","Visual Basic programs",ex)]
o = ["# Under construction", "", langs, "", "These languages have no package in this repository yet. Each section says what the package will do and which page to use now.", ""]
for k, n, w, (pn, pp) in rows:
    o += [f'<a id="{k}"></a>', "", f"## {n}", "", f"Under construction. The {n} package will give users of {n} the same functions as the Rust crate, in {w}. Use the [{pn}]({P}/{pp}) page now.", ""]
open("docs/pages/under-construction.md", "w").write("\n".join(o + foot))
