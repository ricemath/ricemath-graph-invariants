//go:build cgo && ricemath_capi

// Repository helpers keep clone-only checks separate from module fixture replay.
package graphinvariantscgo

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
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
