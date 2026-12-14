package steam

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenseNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesPresent checks that the module folder holds each license file and that it is not empty.
func TestLicenseFilesPresent(t *testing.T) {
	for _, name := range licenseNames {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenseFilesEqualRoot checks that each copy equals the file at the repository root.
// It skips outside a clone of the repository.
func TestLicenseFilesEqualRoot(t *testing.T) {
	for _, name := range licenseNames {
		want := repoFile(t, name)
		got, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s: differs from the file at the repository root", name)
		}
	}
}
