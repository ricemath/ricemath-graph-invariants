"""One-time edit of the Languages line of each user page. Run from the repository root."""
import re
import subprocess
from pathlib import Path

base = "https://github.com/ricemath/ricemath-graph-invariants/blob/main/"
old = f"[C# and .NET (under construction)]({base}docs/pages/under-construction.md#csharp)"
new = f"[C# and .NET]({base}csharp/README.md)"
listing = subprocess.run(
    ["/usr/bin/git", "ls-files", "*.md"], capture_output=True, text=True, check=True
)
files = listing.stdout.split()
for f in files:
    p = Path(f)
    t = p.read_text()
    if old in t:
        p.write_text(t.replace(old, new))
        print("changed", f)
p = Path("docs/pages/under-construction.md")
t = p.read_text()
t = re.sub(r'<a id="csharp"></a>\n\n## C# and \.NET\n\n.*?\n\n(?=<a id=)', "", t, flags=re.DOTALL)
p.write_text(t)
