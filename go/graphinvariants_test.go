package graphinvariants

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-graph-invariants-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-graph-invariants-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "g", Reason: "x"}
	missing := &NoValueError{Reason: "r"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input g: x"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: r"},
	} {
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %s", tc.err)
		}
		for _, err := range []error{tc.err, fmt.Errorf("wrapped: %w", tc.err)} {
			if !errors.Is(err, tc.own) || errors.Is(err, tc.other) || errors.Is(err, errors.New(tc.text)) {
				t.Fatalf("error identity: %v", err)
			}
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || gotInvalid != invalid || gotInvalid.Name != "g" || gotInvalid.Reason != "x" {
		t.Fatal("invalid input fields lost")
	}
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", missing), &gotMissing) || gotMissing != missing || gotMissing.Reason != "r" {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		file   string
		rows   int
		header string
	}{
		{"exact.tsv", 903, "function case graph ints error o x"},
		{"values.tsv", 212, "function case graph ints error o scale k x"},
		{"values_f32.tsv", 212, "function case graph ints error o scale k x"},
	} {
		t.Run(tc.file, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.file)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.header)) {
				t.Fatalf("rows=%d columns=%v", len(table.Rows), table.Columns)
			}
			for i, col := range table.Columns {
				if table.Col(col) != i {
					t.Fatalf("column %s", col)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		content string
		bad     bool
	}{
		{"# comment\na\tb\nx\t\n# trailing comment\n", false},
		{"a\tb\nx\n", true},
		{"a\tb\nx\ty\tz\n", true},
		{"# no header\n", true},
		{"a\nb" + strings.Repeat("x", 70000) + "\n", false},
	} {
		if err := os.WriteFile(path, []byte(tc.content), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err != nil) != tc.bad {
			t.Fatalf("bad=%v: %v", tc.bad, err)
		}
		if err == nil && len(table.Rows) != 1 {
			t.Fatalf("rows: %v", table.Rows)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field   string
		value   float64
		ok, bad bool
	}{
		{"-", 0, false, false},
		{"1.25", 1.25, true, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"broken", 0, false, true},
	} {
		value, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.bad || ok != tc.ok {
			t.Fatalf("%s: %v %v", tc.field, ok, err)
		}
		if ok && !(math.IsNaN(value) && math.IsNaN(tc.value)) && math.Float64bits(value) != math.Float64bits(tc.value) {
			t.Fatalf("%s: %v", tc.field, value)
		}
	}
	for _, sep := range []string{";", ","} {
		values, err := fixture.Floats("1"+sep+"2", sep)
		if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
			t.Fatalf("list: %v %v", values, err)
		}
	}
	if values, err := fixture.Floats("-", ";"); err != nil || len(values) != 0 {
		t.Fatalf("absent: %v %v", values, err)
	}
	for _, field := range []string{"broken", "1;-", "1;"} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("invalid list accepted: %s", field)
		}
	}
}

// Given the module, when its declaration is read, then it uses the owner module path.
func TestStandaloneModulePath(t *testing.T) {
 data, err := os.ReadFile("go.mod")
 if err != nil { t.Fatal(err) }
 if string(data) != "module ricemath.com/graph-invariants\n\ngo 1.24\n" { t.Fatalf("unexpected module: %s", data) }
}
