// Package fresh checks bindings against independently generated reference rows.
package fresh

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"os"
	"path/filepath"
	"reflect"
	"sort"
	"strconv"
	"strings"
	"testing"

	pure "ricemath.com/graph-invariants"
)

// Run replays all rows and rejects missing dispatch entries or untested callables.
func Run(t *testing.T, path string, calls map[string]any) {
	t.Helper()
	body, err := os.ReadFile(filepath.Clean(path))
	if errors.Is(err, os.ErrNotExist) && os.Getenv("RICEMATH_REPO_TESTS") != "1" {
		t.Skip("fresh rows absent from standalone package")
	}
	if err != nil {
		t.Fatal(err)
	}
	seen := map[string]bool{}
	count := 0
	for _, line := range strings.Split(string(body), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		col := strings.Split(line, "\t")
		if len(col) != 10 {
			t.Fatalf("bad fresh row: %s", line)
		}
		name := col[0]
		variants := []string{name}
		if strings.HasSuffix(name, "_spectrum") {
			variants = append(variants, name+"_f32")
		}
		for _, variant := range variants {
			f, ok := calls[variant]
			if !ok {
				t.Fatalf("%s: no dispatch", variant)
			}
			got, callErr := call(f, col)
			where := variant + " " + col[1]
			checkValue(t, where, name, got, callErr, col, variant)
			seen[variant] = true
		}
		count++
	}
	for name := range calls {
		if !seen[name] {
			t.Errorf("%s: no fresh row", name)
		}
	}
	if count == 0 {
		t.Fatal("no fresh rows")
	}
	t.Logf("%d fresh rows; %d callable forms", count, len(seen))
}

func checkValue(t *testing.T, where, name string, got any, callErr error, col []string, variant string) {
	t.Helper()
	if col[4] != "-" && col[4] != "Exhausted" {
		var invalid *pure.InvalidInputError
		var none *pure.NoValueError
		valid := col[4] == "NoValue" && errors.As(callErr, &none)
		if field, yes := strings.CutPrefix(col[4], "InvalidInput:"); yes {
			valid = errors.As(callErr, &invalid) && invalid.Name == field
		}
		if !valid {
			t.Errorf("%s: want %s, got %v", where, col[4], callErr)
		}
	} else if callErr != nil {
		t.Errorf("%s: unexpected %v", where, callErr)
	} else if strings.HasSuffix(name, "_spectrum") {
		checkSpectrum(t, where, got, col, strings.HasSuffix(variant, "_f32"))
	} else if text := exactText(got); text != strings.ReplaceAll(col[5], ",", ";") {
		t.Errorf("%s: got %s want %s", where, text, col[5])
	}
}

func call(f any, col []string) (any, error) {
	typ := reflect.TypeOf(f)
	if (strings.HasSuffix(col[0], "_spectrum") || col[0] == "maximum_matching") && col[3] == "-" && typ.NumIn() > 1 {
		g, err := graph(col[2])
		if err != nil {
			return nil, err
		}
		col = append([]string(nil), col...)
		col[3] = strconv.Itoa(g.Order())
		if col[0] == "maximum_matching" {
			col[3] = "16"
		}
	}
	args := []reflect.Value{}
	position := 0
	var integers []int
	if col[3] != "-" {
		for _, s := range strings.Split(col[3], ";") {
			n, err := strconv.Atoi(s)
			if err != nil {
				return nil, err
			}
			integers = append(integers, n)
		}
	}
	if typ.In(0).Kind() == reflect.Pointer {
		g, err := graph(col[2])
		if err != nil {
			return nil, err
		}
		args = append(args, reflect.ValueOf(&g))
		position++
	}
	for position < typ.NumIn() {
		target := typ.In(position)
		if target.Kind() == reflect.Slice {
			args = append(args, reflect.MakeSlice(target, integers[0], integers[0]))
		} else {
			args = append(args, reflect.ValueOf(integers[0]).Convert(target))
		}
		position++
	}
	out := reflect.ValueOf(f).Call(args)
	if len(out) > 1 && !out[1].IsNil() {
		return nil, out[1].Interface().(error)
	}
	if len(args) > 1 && args[1].Kind() == reflect.Slice && col[0] != "maximum_matching" {
		return args[1].Slice(0, int(out[0].Int())).Interface(), nil
	}
	return out[0].Interface(), nil
}

func graph(text string) (pure.Graph, error) {
	if text == "-" {
		return pure.Graph{}, nil
	}
	head, list, _ := strings.Cut(text, ":")
	n, err := strconv.Atoi(head)
	if err != nil {
		return pure.Graph{}, err
	}
	var edges [][2]int
	for _, pair := range strings.Split(list, ",") {
		if pair == "" || pair == "-" {
			continue
		}
		a, b, _ := strings.Cut(pair, "-")
		u, e := strconv.Atoi(a)
		if e != nil {
			return pure.Graph{}, e
		}
		v, e := strconv.Atoi(b)
		if e != nil {
			return pure.Graph{}, e
		}
		edges = append(edges, [2]int{u, v})
	}
	return pure.GraphFromEdges(n, edges)
}

func exactText(value any) string {
	switch v := value.(type) {
	case pure.IntPoly:
		parts := make([]string, 0, len(v.Coefficients()))
		for _, c := range v.Coefficients() {
			parts = append(parts, c.String())
		}
		return strings.Join(parts, ";")
	case pure.TuttePoly:
		parts := []string{strconv.Itoa(v.XDegree()), strconv.Itoa(v.YDegree())}
		for i := 0; i <= v.XDegree(); i++ {
			for j := 0; j <= v.YDegree(); j++ {
				parts = append(parts, strconv.FormatUint(v.Coefficient(i, j), 10))
			}
		}
		return strings.Join(parts, ";")
	case *big.Int:
		return v.String()
	case bool:
		if v {
			return "1"
		}
		return "0"
	case pure.Graph:
		degrees := make([]int, v.Order())
		for a := range degrees {
			degrees[a] = v.Degree(a)
		}
		sort.Ints(degrees)
		parts := []string{strconv.Itoa(v.Order()), strconv.Itoa(v.Size())}
		for _, d := range degrees {
			parts = append(parts, strconv.Itoa(d))
		}
		return strings.Join(parts, ";")
	case [][2]int:
		return strconv.Itoa(len(v))
	}
	return fmt.Sprint(value)
}

func checkSpectrum(t *testing.T, where string, value any, col []string, narrow bool) {
	t.Helper()
	actual := reflect.ValueOf(value)
	expected := strings.Split(col[5], ";")
	if actual.Len() != len(expected) {
		t.Errorf("%s: spectrum length", where)
		return
	}
	epsilon := math.Ldexp(1, -52)
	kcol := 7
	if narrow {
		epsilon = math.Ldexp(1, -23)
		kcol = 8
	}
	k, err := strconv.ParseFloat(col[kcol], 64)
	if err != nil {
		t.Fatal(err)
	}
	scale := 1.0
	want := make([]float64, len(expected))
	for i, s := range expected {
		v, e := strconv.ParseFloat(s, 64)
		if e != nil {
			t.Fatal(e)
		}
		want[i] = v
		scale = math.Max(scale, math.Abs(v))
	}
	for i, v := range want {
		if delta := math.Abs(actual.Index(i).Float() - v); !(delta <= k*epsilon*scale) {
			t.Errorf("%s: eigenvalue %d error %g bound %g", where, i, delta, k*epsilon*scale)
		}
	}
}
