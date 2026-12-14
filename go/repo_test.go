// Repository helpers keep clone-only checks separate from module fixture replay.
package graphinvariants

import (
	"errors"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"testing/fstest"

	"ricemath.com/graph-invariants/internal/fixture"
)

// repoRoot finds the module directory without depending on compiler source paths.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		} else if !errors.Is(err, fs.ErrNotExist) {
			t.Fatal(err)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("cannot find go.mod")
		}
		dir = parent
	}
}

func repoMissing(t *testing.T, rel string, err error) {
	t.Helper()
	if errors.Is(err, fs.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	t.Fatalf("%s: %v", rel, err)
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := fs.ReadFile(repoDir(t, "."), rel)
	if err != nil {
		repoMissing(t, rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	dir := os.DirFS(repoRoot(t))
	info, err := fs.Stat(dir, rel)
	if err != nil {
		repoMissing(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	sub, err := fs.Sub(dir, rel)
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return sub
}

// Given missing clone data, when each helper runs, then optional checks skip and required checks fail.
func TestRepositoryMissingPaths(t *testing.T) {
	exe, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	for _, kind := range []string{"file", "dir", "table"} {
		for _, required := range []string{"0", "1"} {
			t.Run(kind+required, func(t *testing.T) {
				cmd := exec.Command(exe, "-test.run=^TestRepositoryMissingPathChild$", "-test.v")
				cmd.Env = append(os.Environ(), "RICEMATH_REPO_TESTS="+required, "RICEMATH_REPO_HELPER_CASE="+kind)
				out, err := cmd.CombinedOutput()
				text := string(out)
				if (err != nil) != (required == "1") || !strings.Contains(text, "tests/__missing_repository_path__") {
					t.Fatalf("required=%s: %v\n%s", required, err, text)
				}
				if required == "0" && (!strings.Contains(text, "--- SKIP:") || !strings.Contains(text, ": not in a clone of the repository")) {
					t.Fatalf("expected clone-only skip: %s", text)
				}
			})
		}
	}
}

func TestRepositoryMissingPathChild(t *testing.T) {
	switch os.Getenv("RICEMATH_REPO_HELPER_CASE") {
	case "file":
		repoFile(t, "tests/__missing_repository_path__")
	case "dir":
		repoDir(t, "tests/__missing_repository_path__")
	case "table":
		if _, err := readRepoTable(t, "tests/__missing_repository_path__"); err != nil {
			t.Fatal(err)
		}
	}
}

// readRepoTable checks each file, so an absent file can skip even if its directory exists.
func readRepoTable(t *testing.T, rel string) (*fixture.Table, error) {
	t.Helper()
	files := fstest.MapFS{"table.tsv": &fstest.MapFile{Data: repoFile(t, rel)}}
	return fixture.ReadFS(files, "table.tsv")
}
