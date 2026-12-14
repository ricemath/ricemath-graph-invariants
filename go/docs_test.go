package graphinvariants

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "example_test.go")
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		t.Fatal("expected two marked examples")
	}
	var output strings.Builder
	for _, part := range parts[1:] {
		code, _, ok := strings.Cut(part, "// docs:end")
		if !ok {
			t.Fatal("missing docs:end")
		}
		var clean strings.Builder
		for line := range strings.SplitSeq(strings.TrimSpace(code), "\n") {
			clean.WriteString(strings.TrimPrefix(line, "\t"))
			clean.WriteByte('\n')
		}
		if !strings.Contains(doc, "```go\n"+clean.String()+"```") {
			t.Errorf("document is missing Go block:\n%s", clean.String())
		}
		_, comments, ok := strings.Cut(part, "// Output:\n")
		if !ok {
			t.Fatal("missing Output comment")
		}
		for line := range strings.SplitSeq(comments, "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "// ") {
				break
			}
			output.WriteString(strings.TrimPrefix(line, "// "))
			output.WriteByte('\n')
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		t.Fatal("missing marked text block")
	}
	actual, _, ok := strings.Cut(after, "```")
	if !ok {
		t.Fatal("unterminated text block")
	}
	want := strings.Split(output.String(), "\n")
	got := strings.Split(actual, "\n")
	for i := 0; i < max(len(want), len(got)); i++ {
		if i >= len(want) || i >= len(got) {
			t.Fatalf("document output line %d: line count differs", i+1)
		}
		if got[i] != want[i] {
			t.Errorf("document output line %d: got %q, want %q", i+1, got[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "tutte_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			value := entry.Value
			if generic, isIndex := value.(*ast.IndexExpr); isIndex {
				value = generic.X
			}
			name, ok := value.(*ast.Ident)
			if !ok {
				t.Fatalf("unexpected port expression %T", value)
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("document does not name %s", name.Name)
			}
			return false
		})
	}
	if count != 61 {
		t.Fatalf("expected 61 function names, found %d", count)
	}
}
