package graphinvariants

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const readmeModule = "github.com/ricemath/ricemath-graph-invariants-rust/go"

// readmeBlocks matches one fenced block: its language, its text and its end.
var readmeBlocks = regexp.MustCompile("(?m)^```(\\w*)\n((?:[^`\n][^\n]*\n|\n)*)```\n")

// readmePairs gives each Go block with the text block that follows it at once.
func readmePairs(doc string) [][2]string {
	var pairs [][2]string
	found := readmeBlocks.FindAllStringSubmatchIndex(doc, -1)
	for i := 0; i+1 < len(found); i++ {
		first, second := found[i], found[i+1]
		if doc[first[2]:first[3]] != "go" || doc[second[2]:second[3]] != "text" || second[0] != first[1]+1 {
			continue
		}
		pairs = append(pairs, [2]string{doc[first[4]:first[5]], doc[second[4]:second[5]]})
	}
	return pairs
}

// runReadmeProgram builds a temporary module that uses this package and runs it.
func runReadmeProgram(t *testing.T, source string) string {
	t.Helper()
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := fmt.Sprintf("module docsrun\n\ngo 1.24\n\nrequire %s v0.0.0\n\nreplace %s => %s\n", readmeModule, readmeModule, root)
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off", "CGO_ENABLED=0")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return string(out)
}

// TestReadmeExamplesRun runs each Go example of go/README.md and compares its
// output with the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	data, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	blocks := readmeBlocks.FindAllStringSubmatch(string(data), -1)
	var bodies, wants []string
	for _, block := range blocks {
		code, want := block[1], block[2]
		if strings.HasPrefix(code, "package main\n") {
			if got := runReadmeProgram(t, code); got != want {
				t.Errorf("program output differs:\ngot:\n%swant:\n%s", got, want)
			}
			continue
		}
		bodies = append(bodies, code)
		wants = append(wants, want)
	}
	if len(bodies) < 27 {
		t.Fatalf("expected at least 27 function examples, found %d", len(bodies))
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tgraphinvariants \"" + readmeModule + "\"\n)\n\nvar _ = errors.Is\n\n")
	for i, body := range bodies {
		fmt.Fprintf(&src, "func ex%d() {\n", i)
		for line := range strings.SplitSeq(strings.TrimRight(body, "\n"), "\n") {
			src.WriteString("\t" + line + "\n")
		}
		src.WriteString("}\n\n")
	}
	src.WriteString("func main() {\n")
	for i := range bodies {
		fmt.Fprintf(&src, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(runReadmeProgram(t, src.String()), -1)[1:]
	if len(parts) != len(wants) {
		t.Fatalf("got %d outputs, want %d", len(parts), len(wants))
	}
	for i, want := range wants {
		if parts[i] != want {
			t.Errorf("example %d output differs:\ngot:\n%swant:\n%s\ncode:\n%s", i, parts[i], want, bodies[i])
		}
	}
}
