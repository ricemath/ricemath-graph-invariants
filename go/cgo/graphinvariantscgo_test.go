//go:build cgo && ricemath_capi

package graphinvariantscgo

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"math/big"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"
	"testing/fstest"

	pure "ricemath.com/graph-invariants"
	"ricemath.com/graph-invariants/internal/fixture"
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
					args = []any{must(strconv.Atoi(row[3]))}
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
	return must(fixture.Read("../testdata/fixtures/" + name))
}

func parseGraph(t testing.TB, text string) pure.Graph {
	t.Helper()
	if text == "-" {
		return pure.Graph{}
	}
	n, pairs, _ := strings.Cut(text, ":")
	var edges [][2]int
	for _, pair := range strings.Split(pairs, ",") {
		if pair == "" || pair == "-" {
			continue
		}
		var u, v int
		must(fmt.Sscanf(pair, "%d-%d", &u, &v))
		edges = append(edges, [2]int{u, v})
	}
	return must(pure.GraphFromEdges(must(strconv.Atoi(n)), edges))
}

func invoke(f any, args ...any) (any, error) {
	in := make([]reflect.Value, len(args))
	for i, a := range args {
		in[i] = reflect.ValueOf(a)
	}
	out := reflect.ValueOf(f).Call(in)
	var err error
	if len(out) > 1 {
		if e, ok := out[1].Interface().(error); ok {
			err = e
		}
	}
	return out[0].Interface(), err
}

func flatten(v any) []string {
	switch x := v.(type) {
	case pure.IntPoly:
		out := make([]string, x.Degree()+1)
		for i, c := range x.Coefficients() {
			out[i] = c.String()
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
		length := must(strconv.Atoi(row[3]))
		a, b := make([]T, length), make([]T, length)
		na, ea := pair[0](&g, a)
		nb, eb := pair[1](&g, b)
		if !checkErrors(t, row[4], ea, eb) {
			continue
		}
		o := must(fixture.Floats(row[5], ";"))
		x := must(fixture.Floats(row[8], ";"))
		scale := must(strconv.ParseFloat(row[6], 64))
		k := must(strconv.ParseFloat(row[7], 64))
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

// extGraph parses the `n:a-b,c-d` graph column of tests/data/*.tsv.
func extGraph(text string) (pure.Graph, error) {
	head, list, _ := strings.Cut(text, ":")
	n, err := strconv.Atoi(head)
	if err != nil {
		return pure.Graph{}, err
	}
	var edges [][2]int
	for _, e := range strings.Split(list, ",") {
		if e == "" || e == "-" {
			continue
		}
		a, b, _ := strings.Cut(e, "-")
		u, err1 := strconv.Atoi(a)
		v, err2 := strconv.Atoi(b)
		if err1 != nil || err2 != nil {
			return pure.Graph{}, fmt.Errorf("bad edge %q", e)
		}
		edges = append(edges, [2]int{u, v})
	}
	return pure.GraphFromEdges(n, edges)
}

// extText writes a cgo result in the text form of the oracle column `o`.
func extText(v any) string {
	switch x := v.(type) {
	case int:
		return strconv.Itoa(x)
	case uint32:
		return strconv.FormatUint(uint64(x), 10)
	case uint64:
		return strconv.FormatUint(x, 10)
	case bool:
		if x {
			return "1"
		}
		return "0"
	case *big.Int:
		return x.String()
	case pure.IntPoly:
		parts := []string{}
		for _, c := range x.Coefficients() {
			parts = append(parts, c.String())
		}
		return strings.Join(parts, ",")
	case pure.Graph:
		edges := []string{}
		for a := 0; a < x.Order(); a++ {
			for b := a + 1; b < x.Order(); b++ {
				if x.Neighbors(a)&(uint32(1)<<b) != 0 {
					edges = append(edges, fmt.Sprintf("%d-%d", a, b))
				}
			}
		}
		return fmt.Sprintf("%d:%s", x.Order(), strings.Join(edges, ","))
	case [][2]int:
		return strconv.Itoa(len(x))
	}
	return fmt.Sprint(v)
}

func extensionCalls() map[string]func(g *pure.Graph, in []int) (any, error) {
	poly := func(f func(*pure.Graph) (pure.IntPoly, error)) func(*pure.Graph, []int) (any, error) {
		return func(g *pure.Graph, _ []int) (any, error) { return f(g) }
	}
	size := func(f func(*pure.Graph) (int, error)) func(*pure.Graph, []int) (any, error) {
		return func(g *pure.Graph, _ []int) (any, error) { return f(g) }
	}
	big1 := func(f func(*pure.Graph) (*big.Int, error)) func(*pure.Graph, []int) (any, error) {
		return func(g *pure.Graph, _ []int) (any, error) { return f(g) }
	}
	u64 := func(f func(*pure.Graph) (uint64, error)) func(*pure.Graph, []int) (any, error) {
		return func(g *pure.Graph, _ []int) (any, error) { return f(g) }
	}
	set := func(f func(*pure.Graph) (uint32, error)) func(*pure.Graph, []int) (any, error) {
		return func(g *pure.Graph, _ []int) (any, error) { return f(g) }
	}
	order := func(f func(int) (*big.Int, error)) func(*pure.Graph, []int) (any, error) {
		return func(_ *pure.Graph, in []int) (any, error) { return f(in[0]) }
	}
	walk := func(f func(*pure.Graph, int) (*big.Int, error)) func(*pure.Graph, []int) (any, error) {
		return func(g *pure.Graph, in []int) (any, error) { return f(g, in[0]) }
	}
	return map[string]func(*pure.Graph, []int) (any, error){
		"signless_laplacian_characteristic_polynomial": poly(SignlessLaplacianCharacteristicPolynomial),
		"distance_characteristic_polynomial":           poly(DistanceCharacteristicPolynomial),
		"seidel_characteristic_polynomial":             poly(SeidelCharacteristicPolynomial),
		"domination_polynomial":                        poly(DominationPolynomial),
		"flow_polynomial":                              poly(FlowPolynomial),
		"reliability_polynomial":                       poly(ReliabilityPolynomial),
		"line_graph":                                   func(g *pure.Graph, _ []int) (any, error) { return LineGraph(g) },
		"chromatic_index":                              size(ChromaticIndex),
		"domination_number":                            size(DominationNumber),
		"independent_domination_number":                size(IndependentDominationNumber),
		"vertex_cover_number":                          size(VertexCoverNumber),
		"matching_number":                              size(MatchingNumber),
		"edge_cover_number":                            size(EdgeCoverNumber),
		"odd_girth":                                    size(OddGirth),
		"acyclic_orientation_count":                    big1(AcyclicOrientationCount),
		"hosoya_index":                                 big1(HosoyaIndex),
		"center":                                       set(Center),
		"periphery":                                    set(Periphery),
		"is_bipartite":                                 func(g *pure.Graph, _ []int) (any, error) { return IsBipartite(g) },
		"degree_distance":                              u64(DegreeDistance),
		"gutman_index":                                 u64(GutmanIndex),
		"hyper_wiener_index":                           u64(HyperWienerIndex),
		"labeled_rooted_tree_count":                    order(LabeledRootedTreeCount),
		"labeled_forest_count":                         order(LabeledForestCount),
		"unlabeled_rooted_tree_count":                  order(UnlabeledRootedTreeCount),
		"unlabeled_connected_graph_count":              order(UnlabeledConnectedGraphCount),
		"unlabeled_forest_count":                       order(UnlabeledForestCount),
		"labeled_even_graph_count":                     order(LabeledEvenGraphCount),
		"labeled_bicoloured_graph_count":               order(LabeledBicolouredGraphCount),
		"eccentricity":                                 func(g *pure.Graph, in []int) (any, error) { return Eccentricity(g, in[0]) },
		"proper_colouring_count":                       walk(ProperColouringCount),
		"walk_count":                                   walk(WalkCount),
		"closed_walk_count":                            walk(ClosedWalkCount),
		"maximum_matching":                             func(g *pure.Graph, _ []int) (any, error) { return MaximumMatching(g) },
	}
}

// extErrorOK checks a cgo error against the error column (NoValue, InvalidInput:<name>, other).
func extErrorOK(want string, err error) bool {
	var invalid *pure.InvalidInputError
	var none *pure.NoValueError
	switch {
	case err == nil:
		return false
	case want == "NoValue":
		return errors.As(err, &none)
	case strings.HasPrefix(want, "InvalidInput:"):
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return !errors.As(err, &invalid) && !errors.As(err, &none)
}

// extRow replays one data row; it returns the function name, whether the row expects an
// error, and a difference text or "".
func extRow(calls map[string]func(*pure.Graph, []int) (any, error), file, line string) (fn string, wantErr bool, diff string) {
	col := strings.Split(line, "\t")
	if len(col) < 6 {
		return "", false, fmt.Sprintf("%s: short row %q", file, line)
	}
	name, id, gtext, itext, want, o := col[0], col[1], col[2], col[3], col[4], col[5]
	where := fmt.Sprintf("%s %s %s", file, name, id)
	f, ok := calls[name]
	if !ok {
		return name, false, where + ": no cgo extension call"
	}
	var in []int
	if itext != "-" {
		for _, s := range strings.Split(itext, ";") {
			v, err := strconv.Atoi(s)
			if err != nil {
				return name, false, fmt.Sprintf("%s: bad integer %q", where, s)
			}
			in = append(in, v)
		}
	}
	var g pure.Graph
	if gtext != "-" {
		var err error
		if g, err = extGraph(gtext); err != nil {
			return name, false, fmt.Sprintf("%s: bad graph: %v", where, err)
		}
	}
	got, err := f(&g, in)
	if want != "-" {
		if !extErrorOK(want, err) {
			return name, true, fmt.Sprintf("%s: error %v, want %s", where, err, want)
		}
		return name, true, ""
	}
	if err != nil {
		return name, false, fmt.Sprintf("%s: unexpected error %v", where, err)
	}
	expect := o
	if name == "maximum_matching" && strings.Contains(o, "-") {
		expect = strconv.Itoa(len(strings.Split(o, ",")))
	}
	if text := extText(got); text != expect {
		return name, false, fmt.Sprintf("%s: cgo %s, oracle o %s", where, text, expect)
	}
	return name, false, ""
}

// Given the extension fixture rows, when each cgo extension call runs, then the value equals the
// oracle column `o` or the error matches the error column.
func TestExtensionReplay(t *testing.T) {
	calls := extensionCalls()
	if len(calls) != 34 {
		t.Fatalf("extension call table has %d entries, expected 34", len(calls))
	}
	files, err := extensionFiles(repoDir(t, "tests/data"))
	if err != nil || len(files) == 0 {
		t.Fatalf("no extension data files: %v", err)
	}
	seen := map[string]bool{}
	rows, errorRows := 0, 0
	for _, file := range files {
		body := repoFile(t, "tests/data/"+file)
		for _, line := range strings.Split(string(body), "\n") {
			if line == "" || strings.HasPrefix(line, "#") {
				continue
			}
			name, isError, problem := extRow(calls, file, line)
			if problem != "" {
				t.Error(problem)
			}
			if _, ok := calls[name]; ok {
				rows++
				seen[name] = true
			}
			if isError {
				errorRows++
			}
		}
	}
	if len(seen) != 34 {
		t.Errorf("replayed %d extension functions, expected 34", len(seen))
	}
	if errorRows == 0 {
		t.Error("no error rows replayed")
	}
	t.Logf("cgo oracle replay: %d extension rows, %d error rows, %d functions", rows, errorRows, len(seen))
}

// extensionFiles selects oracle tables; Rust call pins use a different row format.
func extensionFiles(files fs.FS) ([]string, error) {
	names, err := fs.Glob(files, "*.tsv")
	if err != nil {
		return nil, err
	}
	oracle := make([]string, 0, len(names))
	for _, name := range names {
		if name != "plain_api.tsv" {
			oracle = append(oracle, name)
		}
	}
	return oracle, nil
}

// Given oracle tables and Rust pins, only oracle tables reach the extension parser.
func TestExtensionReplayFiles(t *testing.T) {
	files := fstest.MapFS{
		"plain_api.tsv":   &fstest.MapFile{},
		"metric_more.tsv": &fstest.MapFile{},
		"malformed.tsv":   &fstest.MapFile{},
		"notes.txt":       &fstest.MapFile{},
	}
	got, err := extensionFiles(files)
	want := []string{"malformed.tsv", "metric_more.tsv"}
	if err != nil || !reflect.DeepEqual(got, want) {
		t.Fatalf("oracle files %v, error %v; want %v", got, err, want)
	}
	if _, _, problem := extRow(extensionCalls(), "malformed.tsv", "short\trow"); problem == "" {
		t.Fatal("malformed oracle row was accepted")
	}
}
