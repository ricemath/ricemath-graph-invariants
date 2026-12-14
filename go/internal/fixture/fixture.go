// Package fixture reads the shared generated reference tables without changing their bounds.
package fixture

import (
	"bufio"
	"fmt"
	"os"
 "io/fs"
	"path/filepath"
	"strconv"
	"strings"
)

// Table is a tab-separated header and its rows, with comment lines removed.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read loads a table and rejects rows whose field count differs from the header.
func Read(path string) (table *Table, err error) {
	return ReadFS(os.DirFS(filepath.Dir(filepath.Clean(path))), filepath.Base(path))
}

// ReadFS loads a table from a filesystem.
func ReadFS(files fs.FS, path string) (table *Table, err error) {
 file, err := files.Open(path)
	if err != nil {
		return nil, fmt.Errorf("open fixture: %w", err)
	}
	defer func() {
		if closeErr := file.Close(); err == nil && closeErr != nil {
			table = nil
			err = fmt.Errorf("close fixture: %w", closeErr)
		}
	}()
	scanner := bufio.NewScanner(file)
	scanner.Buffer(make([]byte, 4096), 16*1024*1024)
	table = &Table{}
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the position of a named column, or -1 if absent.
func (t *Table) Col(name string) int {
	for i, col := range t.Columns {
		if col == name {
			return i
		}
	}
	return -1
}

// Float parses a numeric field; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated numeric list; a dash denotes no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, 0, len(fields))
	for _, part := range fields {
		value, ok, err := Float(part)
		if err != nil {
			return nil, fmt.Errorf("fixture list: %w", err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list contains an absent value")
		}
		values = append(values, value)
	}
	return values, nil
}
