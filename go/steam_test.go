package steam

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-steam-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err      error
		sentinel error
		text     string
	}{
		{&InvalidInputError{Name: "p", Reason: "r"}, ErrInvalidInput, "invalid input p: r"},
		{&OutOfRangeError{Name: "t", Reason: "r"}, ErrOutOfRange, "out of range t: r"},
		{&NoValueError{Reason: "r"}, ErrNoValue, "no value: r"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			for _, sentinel := range []error{ErrInvalidInput, ErrOutOfRange, ErrNoValue, errors.New("other"), nil} {
				if errors.Is(wrapped, sentinel) != (sentinel == tc.sentinel) {
					t.Fatalf("wrong match for %v", sentinel)
				}
			}
			if tc.err.Error() != tc.text {
				t.Fatal(tc.err)
			}
			switch original := tc.err.(type) {
			case *InvalidInputError:
				var got *InvalidInputError
				if !errors.As(wrapped, &got) || *got != *original {
					t.Fatal("invalid input fields lost")
				}
			case *OutOfRangeError:
				var got *OutOfRangeError
				if !errors.As(wrapped, &got) || *got != *original {
					t.Fatal("out of range fields lost")
				}
			case *NoValueError:
				var got *NoValueError
				if !errors.As(wrapped, &got) || *got != *original {
					t.Fatal("no value fields lost")
				}
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		t.Run(name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + name)
			if err != nil {
				t.Fatal(err)
			}
			columns := strings.Split("function\ta1\ta2\terror\to\tscale\tk\tt\ttp\tmono\tgroup", "\t")
			if len(table.Rows) != 5960 || !reflect.DeepEqual(table.Columns, columns) {
				t.Fatal("fixture shape differs")
			}
			for i, name := range columns {
				if table.Col(name) != i {
					t.Fatal(name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text  string
		valid bool
	}{
		{"# comment\na\tb\n1\n", false},
		{"a\tb\n1\t2\t3\n", false},
		{"# comment\n", false},
		{"# comment\r\na\tb\r\n1\t2\r\n# ignored\r\n3\t\r\n", true},
	} {
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err == nil) != tc.valid {
			t.Fatalf("Read(%q): %v", tc.text, err)
		}
		if tc.valid && (len(table.Rows) != 2 || table.Rows[1][1] != "") {
			t.Fatal("empty field lost")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		text  string
		value float64
		ok    bool
	}{
		{"-", 0, false},
		{"1.25", 1.25, true},
		{"nan", math.NaN(), true},
		{"inf", math.Inf(1), true},
		{"-inf", math.Inf(-1), true},
	} {
		got, ok, err := fixture.Float(tc.text)
		if err != nil || ok != tc.ok || (got != tc.value && !(math.IsNaN(got) && math.IsNaN(tc.value))) {
			t.Fatalf("Float(%q): %v, %v, %v", tc.text, got, ok, err)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid float accepted")
	}
	for _, tc := range []struct {
		text string
		want []float64
	}{{"-", nil}, {"1,2,-3", []float64{1, 2, -3}}} {
		got, err := fixture.Floats(tc.text, ",")
		if err != nil || !reflect.DeepEqual(got, tc.want) {
			t.Fatalf("Floats(%q): %v, %v", tc.text, got, err)
		}
	}
	for _, text := range []string{"bad", "1,-", ""} {
		if _, err := fixture.Floats(text, ","); err == nil {
			t.Fatalf("invalid list %q accepted", text)
		}
	}
}
