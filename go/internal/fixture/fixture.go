// Package fixture reads the shared tab-separated reference tables.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds the header and rows as unparsed fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows whose width differs from the header.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Callers select local fixture paths intentionally.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture line %d: empty header", i+1)
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the index of name, or -1 if it is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number, including nan and signed inf; a dash means absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash means no list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, part := range fields {
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list field %d: %w", i, err)
		}
		values[i] = v
	}
	return values, nil
}
