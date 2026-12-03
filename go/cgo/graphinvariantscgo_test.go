//go:build cgo

package graphinvariantscgo

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	pure "github.com/ricemath/ricemath-graph-invariants-rust/go"
	"github.com/ricemath/ricemath-graph-invariants-rust/go/internal/fixture"
)

// Given all generated rows, both implementations must satisfy O and X independently.
func TestAgreement(t *testing.T) {
	pairs := map[string][2]any{
		"characteristic_polynomial":           {CharacteristicPolynomial, pure.CharacteristicPolynomial},
		"laplacian_characteristic_polynomial": {LaplacianCharacteristicPolynomial, pure.LaplacianCharacteristicPolynomial},
		"chromatic_polynomial":                {ChromaticPolynomial, pure.ChromaticPolynomial},
		"matching_polynomial":                 {MatchingPolynomial, pure.MatchingPolynomial},
		"independence_polynomial":             {IndependencePolynomial, pure.IndependencePolynomial},
		"clique_polynomial":                   {CliquePolynomial, pure.CliquePolynomial},
		"tutte_polynomial":                    {TuttePolynomial, pure.TuttePolynomial},
		"chromatic_number":                    {ChromaticNumber, pure.ChromaticNumber},
		"independence_number":                 {IndependenceNumber, pure.IndependenceNumber},
		"clique_number":                       {CliqueNumber, pure.CliqueNumber},
		"component_count":                     {ComponentCount, pure.ComponentCount},
		"diameter":                            {Diameter, pure.Diameter},
		"radius":                              {Radius, pure.Radius},
		"girth":                               {Girth, pure.Girth},
		"triangle_count":                      {TriangleCount, pure.TriangleCount},
		"wiener_index":                        {WienerIndex, pure.WienerIndex},
		"perfect_matching_count":              {PerfectMatchingCount, pure.PerfectMatchingCount},
		"spanning_tree_count":                 {SpanningTreeCount, pure.SpanningTreeCount},
		"labeled_graph_count":                 {LabeledGraphCount, pure.LabeledGraphCount},
		"connected_labeled_graph_count":       {ConnectedLabeledGraphCount, pure.ConnectedLabeledGraphCount},
		"labeled_tree_count":                  {LabeledTreeCount, pure.LabeledTreeCount},
		"unlabeled_graph_count":               {UnlabeledGraphCount, pure.UnlabeledGraphCount},
		"unlabeled_tree_count":                {UnlabeledTreeCount, pure.UnlabeledTreeCount},
	}
	table := readTable(t, "exact.tsv")
	equal := 0
	for name, pair := range pairs {
		t.Run(name, func(t *testing.T) {
			rows := 0
			for _, row := range table.Rows {
				if row[0] != name {
					continue
				}
				rows++
				g := parseGraph(t, row[2])
				args := []any{&g}
				if strings.HasSuffix(name, "count") && row[2] == "-" && row[3] != "-" {
					n, err := strconv.Atoi(row[3])
					if err != nil {
						t.Fatal(err)
					}
					args = []any{n}
				}
				a, ea := invoke(pair[0], args...)
				b, eb := invoke(pair[1], args...)
				if !checkErrors(t, row[4], ea, eb) {
					continue
				}
				va, vb := flatten(a), flatten(b)
				if !reflect.DeepEqual(va, vb) {
					t.Errorf("%s: cgo %v Go %v", row[1], va, vb)
				} else {
					equal++
				}
				for _, want := range row[5:] {
					if want == "-" {
						continue
					}
					expected := strings.FieldsFunc(want, func(r rune) bool { return r == ';' || r == ',' })
					if !reflect.DeepEqual(va, expected) || !reflect.DeepEqual(vb, expected) {
						t.Errorf("%s: got %v / %v want %v", row[1], va, vb, expected)
					}
				}
			}
			if rows == 0 {
				t.Fatal("no fixture rows")
			}
		})
	}
	t.Logf("exact rows with identical integer bits: %d", equal)
}

func readTable(t testing.TB, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func parseGraph(t testing.TB, text string) pure.Graph {
	t.Helper()
	if text == "-" {
		return pure.Graph{}
	}
	n, pairs, _ := strings.Cut(text, ":")
	order, err := strconv.Atoi(n)
	if err != nil {
		t.Fatal(err)
	}
	var edges [][2]int
	for _, pair := range strings.Split(pairs, ",") {
		if pair == "-" || pair == "" {
			continue
		}
		a, b, _ := strings.Cut(pair, "-")
		u, e1 := strconv.Atoi(a)
		v, e2 := strconv.Atoi(b)
		if e1 != nil || e2 != nil {
			t.Fatal("bad fixture edge")
		}
		edges = append(edges, [2]int{u, v})
	}
	g, err := pure.GraphFromEdges(order, edges)
	if err != nil {
		t.Fatal(err)
	}
	return g
}

func invoke(f any, args ...any) (any, error) {
	in := make([]reflect.Value, len(args))
	for i, a := range args {
		in[i] = reflect.ValueOf(a)
	}
	out := reflect.ValueOf(f).Call(in)
	if len(out) > 1 && !out[1].IsNil() {
		err, ok := out[1].Interface().(error)
		if !ok {
			panic("non-error result")
		}
		return nil, err
	}
	return out[0].Interface(), nil
}

func flatten(v any) []string {
	switch x := v.(type) {
	case pure.IntPoly:
		var out []string
		for _, c := range x.Coefficients() {
			out = append(out, c.String())
		}
		return out
	case pure.TuttePoly:
		out := []string{strconv.Itoa(x.XDegree()), strconv.Itoa(x.YDegree())}
		for i := 0; i <= x.XDegree(); i++ {
			for j := 0; j <= x.YDegree(); j++ {
				out = append(out, strconv.FormatUint(x.Coefficient(i, j), 10))
			}
		}
		return out
	case *big.Int:
		return []string{x.String()}
	default:
		return []string{fmt.Sprint(v)}
	}
}

func checkErrors(t *testing.T, want string, a, b error) bool {
	t.Helper()
	if want == "-" {
		if a != nil || b != nil {
			t.Errorf("unexpected errors: %v / %v", a, b)
			return false
		}
		return true
	}
	for _, err := range []error{a, b} {
		if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
			var e *pure.InvalidInputError
			if !errors.As(err, &e) || e.Name != name {
				t.Errorf("want %s got %v", want, err)
			}
		} else {
			var e *pure.NoValueError
			if want != "NoValue" || !errors.As(err, &e) {
				t.Errorf("want %s got %v", want, err)
			}
		}
	}
	return false
}

// Given spectrum fixtures, check both routes and the twice-tolerance agreement bound.
func TestSpectrumAgreement(t *testing.T) {
	spectrumAgreement[float64](t, "values.tsv", map[string][2]func(*pure.Graph, []float64) (int, error){
		"adjacency_spectrum":            {AdjacencySpectrum, pure.AdjacencySpectrum[float64]},
		"laplacian_spectrum":            {LaplacianSpectrum, pure.LaplacianSpectrum[float64]},
		"signless_laplacian_spectrum":   {SignlessLaplacianSpectrum, pure.SignlessLaplacianSpectrum[float64]},
		"normalized_laplacian_spectrum": {NormalizedLaplacianSpectrum, pure.NormalizedLaplacianSpectrum[float64]},
	})
	spectrumAgreement[float32](t, "values_f32.tsv", map[string][2]func(*pure.Graph, []float32) (int, error){
		"adjacency_spectrum":            {AdjacencySpectrumF32, pure.AdjacencySpectrum[float32]},
		"laplacian_spectrum":            {LaplacianSpectrumF32, pure.LaplacianSpectrum[float32]},
		"signless_laplacian_spectrum":   {SignlessLaplacianSpectrumF32, pure.SignlessLaplacianSpectrum[float32]},
		"normalized_laplacian_spectrum": {NormalizedLaplacianSpectrumF32, pure.NormalizedLaplacianSpectrum[float32]},
	})
}

func spectrumAgreement[T pure.Float](t *testing.T, file string, pairs map[string][2]func(*pure.Graph, []T) (int, error)) {
	t.Helper()
	table := readTable(t, file)
	equal, rows := 0, 0
	epsilon := math.Ldexp(1, -52)
	var zero T
	if reflect.TypeOf(zero).Kind() == reflect.Float32 {
		epsilon = math.Ldexp(1, -23)
	}
	for _, row := range table.Rows {
		pair, ok := pairs[row[0]]
		if !ok {
			t.Fatalf("unwrapped spectrum %s", row[0])
		}
		rows++
		g := parseGraph(t, row[2])
		length, err := strconv.Atoi(row[3])
		if err != nil {
			t.Fatal(err)
		}
		a, b := make([]T, length), make([]T, length)
		na, ea := pair[0](&g, a)
		nb, eb := pair[1](&g, b)
		if !checkErrors(t, row[4], ea, eb) {
			continue
		}
		o, err := fixture.Floats(row[5], ";")
		if err != nil {
			t.Fatal(err)
		}
		x, err := fixture.Floats(row[8], ";")
		if err != nil {
			t.Fatal(err)
		}
		scale, _, err := fixture.Float(row[6])
		if err != nil {
			t.Fatal(err)
		}
		k, _, err := fixture.Float(row[7])
		if err != nil {
			t.Fatal(err)
		}
		bound := k * epsilon * scale
		if na != len(o) || nb != len(o) {
			t.Errorf("%s %s wrong counts", row[0], row[1])
			continue
		}
		same := true
		for i, want := range o {
			av, bv := float64(a[i]), float64(b[i])
			same = same && math.Float64bits(av) == math.Float64bits(bv)
			if !(math.Abs(av-want) <= bound && math.Abs(bv-want) <= bound && math.Abs(av-bv) <= 2*bound) {
				t.Errorf("%s %s index %d: %g / %g want %g bound %g", row[0], row[1], i, av, bv, want, bound)
			}
			if len(x) > 0 && !(math.Abs(av-x[i]) <= bound+math.Abs(x[i]-want) && math.Abs(bv-x[i]) <= bound+math.Abs(x[i]-want)) {
				t.Errorf("%s %s route X", row[0], row[1])
			}
		}
		if same {
			equal++
		}
	}
	if rows == 0 {
		t.Fatal("no spectrum rows")
	}
	t.Logf("%s rows with equal bits: %d", file, equal)
}

// Given simultaneous valid and invalid calls, each call retains its own output and error.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(n int) {
			defer wg.Done()
			for j := 0; j < 20; j++ {
				g, err := GraphPath(n)
				if err != nil {
					t.Error(err)
					return
				}
				got, err := SpanningTreeCount(&g)
				want, ew := pure.SpanningTreeCount(&g)
				if err != nil || ew != nil || got.Cmp(want) != 0 {
					t.Errorf("call %d: %v / %v", n, got, err)
				}
				_, a := GraphHypercube(n + 6)
				_, b := pure.GraphHypercube(n + 6)
				checkErrors(t, "InvalidInput:d", a, b)
				_, a = LabeledGraphCount(n + 40)
				_, b = pure.LabeledGraphCount(n + 40)
				checkErrors(t, "InvalidInput:n", a, b)
			}
		}(i)
	}
	wg.Wait()
}

func benchmarkGraph(b *testing.B, name string) pure.Graph {
	b.Helper()
	for _, row := range readTable(b, "exact.tsv").Rows {
		if row[0] == name && row[4] == "-" {
			return parseGraph(b, row[2])
		}
	}
	b.Fatal("no good fixture")
	return pure.Graph{}
}

func benchmark[T any](b *testing.B, name string, f func(*pure.Graph) (T, error)) {
	g := benchmarkGraph(b, name)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(&g); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkSpanningTreeCountGo(b *testing.B) {
	benchmark(b, "spanning_tree_count", pure.SpanningTreeCount)
}

func BenchmarkSpanningTreeCountCgo(b *testing.B) {
	benchmark(b, "spanning_tree_count", SpanningTreeCount)
}

func BenchmarkCharacteristicPolynomialGo(b *testing.B) {
	benchmark(b, "characteristic_polynomial", pure.CharacteristicPolynomial)
}

func BenchmarkCharacteristicPolynomialCgo(b *testing.B) {
	benchmark(b, "characteristic_polynomial", CharacteristicPolynomial)
}

// Given constructor boundaries and malformed edges, C and Go return the same graph or input name.
func TestConstructors(t *testing.T) {
	one := [][2]any{{GraphEmpty, pure.GraphEmpty}, {GraphPath, pure.GraphPath}, {GraphCycle, pure.GraphCycle}, {GraphComplete, pure.GraphComplete}, {GraphStar, pure.GraphStar}, {GraphWheel, pure.GraphWheel}, {GraphHypercube, pure.GraphHypercube}}
	for _, pair := range one {
		for _, n := range []int{-1, 0, 1, 2, 3, 4, 5, 6, 32, 33} {
			compareConstructor(t, pair, n)
		}
	}
	for _, pair := range [][2]any{{GraphCompleteBipartite, pure.GraphCompleteBipartite}, {GraphGrid, pure.GraphGrid}} {
		for _, args := range [][2]int{{-1, 0}, {0, -1}, {0, 0}, {2, 3}, {32, 1}, {33, 1}, {1, 33}, {0, 33}} {
			compareConstructor(t, pair, args[0], args[1])
		}
	}
	compareConstructor(t, [2]any{GraphPetersen, pure.GraphPetersen})
	for _, edges := range [][][2]int{nil, {{0, 1}}, {{0, 0}}, {{-1, 1}}, {{0, 3}}, {{0, 1}, {1, 0}}} {
		compareConstructor(t, [2]any{GraphFromEdges, pure.GraphFromEdges}, 3, edges)
	}
	compareConstructor(t, [2]any{GraphFromEdges, pure.GraphFromEdges}, -1, [][2]int(nil))
}

func compareConstructor(t *testing.T, pair [2]any, args ...any) {
	t.Helper()
	a, ea := invoke(pair[0], args...)
	b, eb := invoke(pair[1], args...)
	if eb != nil {
		var e *pure.InvalidInputError
		if !errors.As(eb, &e) {
			t.Fatal(eb)
		}
		checkErrors(t, "InvalidInput:"+e.Name, ea, eb)
		return
	}
	if ea != nil || !reflect.DeepEqual(a, b) {
		t.Errorf("args %v: %v / %v errors %v / %v", args, a, b, ea, eb)
	}
}
