package graphinvariants

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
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

// Given the module page, when its headings are read, then the established order remains.
func TestPackageReadmeSections(t *testing.T) {
	doc := readDocFile(t, "README.md")
	position := 0
	for _, heading := range []string{
		"# graphinvariants, for Go", "## Words to know", "## Install", "## Quick start",
		"## Functions", "## Errors", "## Number types", "## Accuracy",
		"## Release notes", "## Help", "## Technical notes",
	} {
		index := strings.Index(doc[position:], heading+"\n")
		if index < 0 {
			t.Fatalf("missing or out-of-order heading %q", heading)
		}
		position += index + len(heading)
	}
}

func firstDocExample(t *testing.T) (code, rest string) {
	t.Helper()
	_, part, ok := strings.Cut(readDocFile(t, "example_test.go"), "// docs:start\n")
	if !ok {
		t.Fatal("missing docs:start")
	}
	code, rest, ok := strings.Cut(part, "// docs:end")
	if !ok {
		t.Fatal("missing docs:end")
	}
	_, comments, ok := strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatal("missing Output comment")
	}
	var output strings.Builder
	for line := range strings.SplitSeq(comments, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "// ") {
			break
		}
		output.WriteString(strings.TrimPrefix(line, "// ") + "\n")
	}
	return strings.TrimSpace(code), output.String()
}

func docOutputDifference(got, want string) error {
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(actual), len(expected)); i++ {
		if i >= len(actual) || i >= len(expected) {
			return fmt.Errorf("README output line %d: line count differs", i+1)
		}
		if actual[i] != expected[i] {
			return fmt.Errorf("README output line %d: got %q, want %q", i+1, actual[i], expected[i])
		}
	}
	return nil
}

// Given the page, when its technical example is checked, then it matches the marked example.
func TestPackageReadmeExample(t *testing.T) {
	_, section, ok := strings.Cut(readDocFile(t, "README.md"), "## Technical notes\n")
	if !ok {
		t.Fatal("missing Technical notes")
	}
	pairs := readmePairs(section)
	if len(pairs) == 0 {
		t.Fatal("missing Go program and output")
	}
	code, output := firstDocExample(t)
	program := pairs[0][0]
	if !strings.HasPrefix(program, "package main\n") || !strings.Contains(program, "func main() {\n") {
		t.Fatal("first example must be a complete program")
	}
	_, body, _ := strings.Cut(program, "func main() {\n")
	body = strings.TrimSuffix(body, "}\n")
	if strings.TrimSpace(body) != code {
		t.Errorf("README technical program body differs from the first marked example:\n%s", body)
	}
	if err := docOutputDifference(pairs[0][1], output); err != nil {
		t.Fatal(err)
	}
}

// Given changed or missing output, when compared, then the diagnostic names its line.
func TestPackageReadmeOutputDifference(t *testing.T) {
	for _, tc := range []struct {
		got, want, diagnostic string
	}{
		{"one\nwrong\n", "one\ntwo\n", "line 2:"},
		{"one\n", "one\ntwo\n", "line 2:"},
		{"one\ntwo\n", "one\n", "line 2:"},
		{"", "one\n", "line 1:"},
	} {
		err := docOutputDifference(tc.got, tc.want)
		if err == nil || !strings.Contains(err.Error(), tc.diagnostic) {
			t.Errorf("got %v, want %s", err, tc.diagnostic)
		}
	}
	if err := docOutputDifference("one\n", "one\n"); err != nil {
		t.Fatal(err)
	}
}

// Given module documents, when links are checked, then local targets exist or use HTTPS.
func TestPackageDocumentLinks(t *testing.T) {
	links := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		t.Run(name, func(t *testing.T) {
			doc := readmeBlocks.ReplaceAllString(readDocFile(t, name), "")
			doc = regexp.MustCompile("`[^`\n]*`").ReplaceAllString(doc, "")
			for _, match := range links.FindAllStringSubmatch(doc, -1) {
				target := match[1]
				if strings.HasPrefix(target, "https://") {
					continue
				}
				path, _, _ := strings.Cut(target, "#")
				if path == "" {
					path = name
				}
				if filepath.IsAbs(path) || !filepath.IsLocal(path) || strings.Contains(path, ":") {
					t.Errorf("invalid module link %q", target)
					continue
				}
				if _, err := os.Stat(filepath.Clean(path)); err != nil {
					t.Errorf("link %q: %v", target, err)
				}
			}
		})
	}
}

// Given the changelog, when its first version is read, then it equals the port version.
func TestPackageChangelogVersion(t *testing.T) {
	doc := readDocFile(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^]]+)\]`).FindStringSubmatch(doc)
	if len(match) != 2 || match[1] != Version {
		t.Fatalf("top changelog version %v, want %s", match, Version)
	}
	if !strings.Contains(doc, "go/v"+Version) {
		t.Errorf("missing release tag go/v%s", Version)
	}
}

// Given module files, when old install advice is sought, then none remains.
func TestPackageInstallAdvice(t *testing.T) {
	files := os.DirFS(".")
	err := fs.WalkDir(files, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		data, err := fs.ReadFile(files, path)
		if err != nil {
			return err
		}
		for i, line := range strings.Split(string(data), "\n") {
			if strings.Contains(line, "replace "+readmeModule) ||
				strings.Contains(line, "github.com/ricemath/ricemath-graph-invariants"+"-rust/go") {
				t.Errorf("%s:%d: obsolete installation advice", path, i+1)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

// Given source files, when package docs are parsed, then only doc.go owns the comment.
func TestPackageComment(t *testing.T) {
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range files {
		file, err := parser.ParseFile(token.NewFileSet(), name, nil, parser.ParseComments)
		if err != nil {
			t.Fatal(err)
		}
		if name == "doc.go" {
			if file.Doc == nil || !strings.HasPrefix(file.Doc.Text(), "Package graphinvariants ") || len(file.Decls) != 0 {
				t.Fatal("doc.go must contain the package comment and package clause only")
			}
		} else if file.Doc != nil && strings.HasPrefix(file.Doc.Text(), "Package graphinvariants ") {
			t.Errorf("%s still has the package comment", name)
		}
	}
	if _, err := os.Stat("doc.go"); err != nil {
		t.Fatal(err)
	}
}
