// Licence tests check that the module folder holds the licence files.
package graphinvariants

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if len(data) == 0 {
			t.Fatalf("%s is empty", name)
		}
	}
}

func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		local, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !bytes.Equal(root, local) {
			t.Fatalf("go/%s differs from the root file", name)
		}
	}
}
