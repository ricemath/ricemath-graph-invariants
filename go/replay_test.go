package graphinvariants

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-graph-invariants-rust/go/internal/fixture"
)

// report has the same counts and epsilon-scaled worst error as the Rust replay.
type (
	report struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
	replayTesting interface {
		Helper()
		Errorf(string, ...any)
		Fatalf(string, ...any)
	}
)

// num parses a shortest round-trip decimal; nums parses semicolon-separated values, '-' meaning none.
func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func nums(s string) []float64 {
	if s == "-" {
		return nil
	}
	var out []float64
	for _, p := range strings.Split(s, ";") {
		out = append(out, num(p))
	}
	return out
}

// exact parses signed i128 integers, separated by semicolons; '-' means none.
func exact(s string) []*big.Int {
	if s == "-" {
		return nil
	}
	var out []*big.Int
	for _, part := range strings.Split(s, ";") {
		v, ok := new(big.Int).SetString(part, 10)
		if !ok || !fitsSigned(v) {
			panic("bad exact integer: " + part)
		}
		out = append(out, v)
	}
	return out
}

// ints parses nonnegative integer arguments, rejecting values outside the Go index range.
func ints(s string) []int {
	values := exact(s)
	out := make([]int, 0, len(values))
	for _, v := range values {
		if v.Sign() < 0 || v.BitLen() > strconv.IntSize-1 {
			panic("bad integer argument")
		}
		out = append(out, int(v.Int64()))
	}
	return out
}

// graph parses n:u-v,...; '-' means the graph with no vertices.
func graph(s string) Graph {
	if s == "-" {
		return Graph{}
	}
	n, pairs, ok := strings.Cut(s, ":")
	if !ok {
		panic("bad graph")
	}
	order, err := strconv.Atoi(n)
	if err != nil {
		panic(err)
	}
	var edges [][2]int
	for _, pair := range strings.Split(pairs, ",") {
		if pair == "" || pair == "-" {
			continue
		}
		u, v, ok := strings.Cut(pair, "-")
		if !ok {
			panic("bad edge")
		}
		a, ea := strconv.Atoi(u)
		b, eb := strconv.Atoi(v)
		if ea != nil || eb != nil {
			panic("bad vertex")
		}
		edges = append(edges, [2]int{a, b})
	}
	g, err := GraphFromEdges(order, edges)
	if err != nil {
		panic(err)
	}
	return g
}

// within is err <= bound, false for NaN. eps is the machine epsilon of T as f64.
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// poly returns ascending coefficients; tutte returns dx;dy followed by row-major coefficients.
func poly(p IntPoly) []*big.Int { return p.Coefficients() }

func tutte(p TuttePoly) []*big.Int {
	out := []*big.Int{big.NewInt(int64(p.XDegree())), big.NewInt(int64(p.YDegree()))}
	for i := 0; i <= p.XDegree(); i++ {
		for j := 0; j <= p.YDegree(); j++ {
			out = append(out, new(big.Int).SetUint64(p.Coefficient(i, j)))
		}
	}
	return out
}

// one converts a count to a vector, rejecting counts above i128 just like Rust's helper.
func one(v *big.Int) []*big.Int {
	if v == nil {
		return nil
	}
	if !fitsSigned(v) {
		panic("a count above i128")
	}
	return []*big.Int{new(big.Int).Set(v)}
}

// spectrum allocates ints[0] outputs (zero when absent), then truncates to the reported length.
func spectrum[T Float](g *Graph, i []int, f func(*Graph, []T) (int, error)) ([]T, error) {
	n := 0
	if len(i) > 0 {
		n = i[0]
	}
	out := make([]T, n)
	written, err := f(g, out)
	if err != nil {
		return nil, err
	}
	return out[:written], nil
}

// finish collects all failures into one message beginning with 'failed rows'.
func finish(t replayTesting, file string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

// errorOK matches error variant and, for InvalidInput, the input name.
func errorOK(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

func sameExact(a, b []*big.Int) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] == nil || b[i] == nil || a[i].Cmp(b[i]) != 0 {
			return false
		}
	}
	return true
}

func readReplayTable(t replayTesting, file string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read(file)
	if err != nil {
		t.Fatalf("%s: %v", file, err)
		return nil
	}
	// Supplemental tables carry a commented header; restore their first data row.
	if table.Col("function") < 0 {
		table.Rows = append([][]string{table.Columns}, table.Rows...)
		table.Columns = []string{"function", "case", "graph", "ints", "error", "o", "x"}
	}
	return table
}

// replayExact compares every O and present X value exactly; errors match kind and input name.
func replayExact(t replayTesting, name string, f func(*Graph, []int) ([]*big.Int, error)) report {
	return replayExactFile(t, "../tests/fixtures/exact.tsv", name, f)
}

func replayExactFile(t replayTesting, file, name string, f func(*Graph, []int) ([]*big.Int, error)) report {
	t.Helper()
	table := readReplayTable(t, file)
	var r report
	var failures []string
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("function") != name {
			continue
		}
		r.Rows++
		at := replayLocation(file, name, field("case"), field("ints"))
		g := graph(field("graph"))
		got, err := f(&g, ints(field("ints")))
		if field("error") != "-" {
			r.ErrorRows++
			if !errorOK(field("error"), err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, field("error"), err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected a value, got %v", at, err))
			continue
		}
		for _, route := range []string{"o", "x"} {
			value := field(route)
			if route == "x" {
				if value == "-" {
					continue
				}
				r.XRows++
			}
			if !sameExact(got, exact(strings.ReplaceAll(value, ",", ";"))) {
				failures = append(failures, fmt.Sprintf("%s: route %s got %v, want %s", at, route, got, value))
			}
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, file, failures)
	return r
}

// Adapters cover graph, graph-plus-length, scalar-argument and two-argument exact functions.
func replayPolynomial(t replayTesting, name string, f func(*Graph) (IntPoly, error)) report {
	return replayExact(t, name, func(g *Graph, _ []int) ([]*big.Int, error) { p, err := f(g); return poly(p), err })
}

func replayTutte(t replayTesting, name string, f func(*Graph) (TuttePoly, error)) report {
	return replayExact(t, name, func(g *Graph, _ []int) ([]*big.Int, error) { p, err := f(g); return tutte(p), err })
}

func replayCount(t replayTesting, name string, f func(*Graph) (*big.Int, error)) report {
	return replayExact(t, name, func(g *Graph, _ []int) ([]*big.Int, error) { v, err := f(g); return one(v), err })
}

func replayWalk(t replayTesting, name string, f func(*Graph, int) (*big.Int, error)) report {
	return replayExact(t, name, func(g *Graph, i []int) ([]*big.Int, error) { v, err := f(g, i[0]); return one(v), err })
}

func replayInteger(t replayTesting, name string, f func(int) (*big.Int, error)) report {
	return replayExact(t, name, func(_ *Graph, i []int) ([]*big.Int, error) { v, err := f(i[0]); return one(v), err })
}

func replayPair(t replayTesting, name string, f func(int, int) (*big.Int, error)) report {
	return replayExact(t, name, func(_ *Graph, i []int) ([]*big.Int, error) { v, err := f(i[0], i[1]); return one(v), err })
}

// maxDiff is max |a_i-b_i|, infinity on length mismatch; NaN is ignored as by Rust f64::max.
func maxDiff(a, b []float64) float64 {
	if len(a) != len(b) {
		return math.Inf(1)
	}
	m := 0.0
	for i := range a {
		d := math.Abs(a[i] - b[i])
		if !math.IsNaN(d) {
			m = math.Max(m, d)
		}
	}
	return m
}

// replayFloat preserves O: error <= k*eps*scale; X adds max|X-O| to that bound.
// Worst is max O error/(eps*scale); no fixture tolerance is widened.
func replayFloat[T Float](t replayTesting, name string, f func(*Graph, []int) ([]T, error)) report {
	file := "../tests/fixtures/values.tsv"
	if is32[T]() {
		file = "../tests/fixtures/values_f32.tsv"
	}
	table := readReplayTable(t, file)
	var r report
	var failures []string
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("function") != name {
			continue
		}
		r.Rows++
		at := replayLocation(file, name, field("case"), field("ints"))
		g := graph(field("graph"))
		got, err := f(&g, ints(field("ints")))
		if field("error") != "-" {
			r.ErrorRows++
			if !errorOK(field("error"), err) {
				failures = append(failures, at+": wrong error")
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
			continue
		}
		y := floatValues(got)
		o := nums(field("o"))
		unit := eps[T]() * num(field("scale"))
		bound := num(field("k")) * unit
		delta := maxDiff(y, o)
		r.Worst = math.Max(r.Worst, delta/unit)
		if !within(delta, bound) {
			failures = append(failures, fmt.Sprintf("%s: route O error %g bound %g", at, delta, bound))
		}
		if field("x") != "-" {
			r.XRows++
			x := nums(field("x"))
			if !within(maxDiff(y, x), bound+maxDiff(x, o)) {
				failures = append(failures, at+": route X")
			}
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, file, failures)
	return r
}

// close implements |a-b| <= k*eps*max(1,|b|), in f64 after converting T.
func closeValue[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Max(1, math.Abs(float64(b))))
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}
func (*replayCapture) Fatalf(f string, a ...any) { panic(fmt.Sprintf(f, a...)) }

// Given wrong exact/float values or missing rows, replay reports one aggregated failed-rows message.
func TestReplayGuards(t *testing.T) {
	c := new(replayCapture)
	r := replayPolynomial(c, "characteristic_polynomial", func(g *Graph) (IntPoly, error) {
		p, err := CharacteristicPolynomial(g)
		p.coeffs[0].Add(&p.coeffs[0], big.NewInt(1))
		return p, err
	})
	if r.Rows != 51 || len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
		t.Fatal(r, c.messages)
	}
	c = new(replayCapture)
	replayPolynomial(c, "missing_function", CharacteristicPolynomial)
	if len(c.messages) != 1 || !strings.Contains(c.messages[0], "no rows") {
		t.Fatal(c.messages)
	}
	table := readReplayTable(t, "../tests/fixtures/values.tsv")
	next := 0
	c = new(replayCapture)
	r = replayFloat[float64](c, "adjacency_spectrum", func(_ *Graph, _ []int) ([]float64, error) {
		for next < len(table.Rows) {
			row := table.Rows[next]
			next++
			if row[table.Col("function")] != "adjacency_spectrum" {
				continue
			}
			if row[table.Col("error")] != "-" {
				return nil, &InvalidInputError{Name: "out"}
			}
			v := nums(row[table.Col("o")])
			for i := range v {
				v[i] *= 1 + 1e-6
			}
			return v, nil
		}
		panic("no row")
	})
	if r.Rows == 0 || len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
		t.Fatal(r, c.messages)
	}
	if within(math.NaN(), 1) || !math.IsInf(maxDiff([]float64{1}, nil), 1) || !closeValue(float64(1), 1, 0) || eps[float32]() <= eps[float64]() {
		t.Fatal("float helper rules")
	}
}

func replayLocation(file, name, c, i string) string {
	return fmt.Sprintf("%s %s case=%s ints=%s", file, name, c, i)
}

func floatValues[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

// Given unused argument shapes, each adapter still rejects a function with no rows.
func TestReplayHelperShapes(t *testing.T) {
	c := new(replayCapture)
	replayTutte(c, "missing", func(*Graph) (TuttePoly, error) { return TuttePoly{}, nil })
	replayCount(c, "missing", func(*Graph) (*big.Int, error) { return big.NewInt(0), nil })
	replayWalk(c, "missing", WalkCount)
	replayInteger(c, "missing", func(int) (*big.Int, error) { return big.NewInt(0), nil })
	replayPair(c, "missing", func(int, int) (*big.Int, error) { return big.NewInt(0), nil })
	if len(c.messages) != 5 {
		t.Fatal(c.messages)
	}
	g := graph("3:0-1,1-2")
	values, err := spectrum(&g, []int{4}, func(_ *Graph, out []float64) (int, error) { out[0] = 7; return 1, nil })
	if err != nil || len(values) != 1 || values[0] != 7 {
		t.Fatal(values, err)
	}
	requireInts(t, tutte(TuttePoly{}), bigs(0, 0, 0))
}
