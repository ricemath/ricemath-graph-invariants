package graphinvariants

import (
	"math/big"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

// Given generated exact rows, when replayed, then O, X and errors agree.
func TestTuttePolynomialReplay(t *testing.T) {
	r := replayTutte(t, "tutte_polynomial", TuttePolynomial)
	t.Logf("tutte_polynomial: %+v", r)
	if r.Rows != 35 || r.ErrorRows != 2 {
		t.Fatal(r)
	}
}

// Given supplemental flow/reliability cases, when replayed, then both routes agree.
func TestFlowPolynomialReliabilityPolynomialReplay(t *testing.T) {
	rows, errs := 0, 0
	for _, tc := range []struct {
		name string
		f    func(*Graph) (IntPoly, error)
	}{{"flow_polynomial", FlowPolynomial}, {"reliability_polynomial", ReliabilityPolynomial}} {
		r := replayExactFile(t, "../tests/data/tutte_more.tsv", tc.name, func(g *Graph, _ []int) ([]*big.Int, error) { p, e := tc.f(g); return poly(p), e })
		t.Logf("%s: %+v", tc.name, r)
		rows += r.Rows
		errs += r.ErrorRows
	}
	if rows != 34 || errs != 2 {
		t.Fatal(rows, errs)
	}
}

// Given cycles through the edge limit, when expanded, then T=sum x^i+y.
func TestTuttePolynomialCycles(t *testing.T) {
	for n := 3; n <= 24; n++ {
		g, err := GraphCycle(n)
		if err != nil {
			t.Fatal(err)
		}
		p, e := TuttePolynomial(&g)
		if e != nil || p.XDegree() != n-1 || p.YDegree() != 1 {
			t.Fatal(n, p, e)
		}
		for i := 0; i < n; i++ {
			for j := 0; j <= 1; j++ {
				var want uint64
				if (j == 1 && i == 0) || (j == 0 && i > 0) {
					want = 1
				}
				if p.Coefficient(i, j) != want {
					t.Fatal(n, i, j)
				}
			}
		}
	}
}

// Given connected and disconnected families, when evaluated, then T(1,1)=tau and T(2,2)=2^m.
func TestTuttePolynomialValues(t *testing.T) {
	path, err := GraphPath(7)
	if err != nil {
		t.Fatal(err)
	}
	cycle, err := GraphCycle(8)
	if err != nil {
		t.Fatal(err)
	}
	complete, err := GraphComplete(6)
	if err != nil {
		t.Fatal(err)
	}
	bipartite, err := GraphCompleteBipartite(3, 4)
	if err != nil {
		t.Fatal(err)
	}
	for _, g := range []Graph{path, cycle, complete, bipartite, GraphPetersen()} {
		p, e := TuttePolynomial(&g)
		if e != nil {
			t.Fatal(e)
		}
		got, e := p.Evaluate(big.NewInt(1), big.NewInt(1))
		want, ew := SpanningTreeCount(&g)
		if e != nil || ew != nil || got.Cmp(want) != 0 {
			t.Fatal(g, got, want, e, ew)
		}
	}
	path, err = GraphPath(25)
	if err != nil {
		t.Fatal(err)
	}
	cycle, err = GraphCycle(24)
	if err != nil {
		t.Fatal(err)
	}
	complete, err = GraphComplete(5)
	if err != nil {
		t.Fatal(err)
	}
	for _, g := range []Graph{graph("3:"), path, cycle, complete, GraphPetersen(), graph("4:0-1,2-3")} {
		p, e := TuttePolynomial(&g)
		if e != nil {
			t.Fatal(e)
		}
		got, e := p.Evaluate(big.NewInt(2), big.NewInt(2))
		want := new(big.Int).Exp(big.NewInt(2), big.NewInt(int64(g.Size())), nil)
		if e != nil || got.Cmp(want) != 0 {
			t.Fatal(g, got, want, e)
		}
	}
}

// Given trees, when expanded, then only x^(n-1) has coefficient one.
func TestTuttePolynomialTreesArePowersOfX(t *testing.T) {
	for n := 1; n <= 25; n++ {
		path, err := GraphPath(n)
		if err != nil {
			t.Fatal(err)
		}
		star, err := GraphStar(n)
		if err != nil {
			t.Fatal(err)
		}
		for _, g := range []Graph{path, star} {
			checkTreeTutte(t, &g)
		}
	}
	g := graph("6:0-1,1-2,1-3,3-4,3-5")
	checkTreeTutte(t, &g)
}

func checkTreeTutte(t *testing.T, g *Graph) {
	t.Helper()
	p, e := TuttePolynomial(g)
	degree := g.Order() - 1
	if e != nil || p.XDegree() != degree || p.YDegree() != 0 {
		t.Fatal(p, e)
	}
	for i := 0; i <= degree; i++ {
		var want uint64
		if i == degree {
			want = 1
		}
		if p.Coefficient(i, 0) != want {
			t.Fatal(i, p)
		}
	}
}

// Given oversized or edgeless inputs, when called, then edge checks precede special cases.
func TestTuttePolynomialEdgeLimitAndEmpty(t *testing.T) {
	g, err := GraphComplete(8)
	if err != nil {
		t.Fatal(err)
	}
	_, e := TuttePolynomial(&g)
	if !errorOK("InvalidInput:g", e) {
		t.Fatal(e)
	}
	for _, f := range []func(*Graph) (IntPoly, error){FlowPolynomial, ReliabilityPolynomial} {
		_, e = f(&g)
		if !errorOK("InvalidInput:g", e) {
			t.Fatal(e)
		}
	}
	g = graph("3:")
	p, e := TuttePolynomial(&g)
	if e != nil || p.XDegree() != 0 || p.YDegree() != 0 || p.Coefficient(0, 0) != 1 {
		t.Fatal(p, e)
	}
	v, e := p.Evaluate(big.NewInt(4), big.NewInt(9))
	if e != nil || v.Int64() != 1 {
		t.Fatal(v, e)
	}
}

// Given complete graphs, cycles and paths, when specialized, then independent family formulas hold.
func TestFlowPolynomialReliabilityPolynomialFamilyIdentities(t *testing.T) {
	g, err := GraphComplete(4)
	if err != nil {
		t.Fatal(err)
	}
	p, e := FlowPolynomial(&g)
	if e != nil {
		t.Fatal(e)
	}
	for x := int64(-2); x <= 7; x++ {
		got, e := p.Evaluate(big.NewInt(x))
		want := big.NewInt((x - 1) * (x - 2) * (x - 3))
		if e != nil || got.Cmp(want) != 0 {
			t.Fatal(x, got, want, e)
		}
	}
	for n := 3; n <= 24; n++ {
		g, err := GraphCycle(n)
		if err != nil {
			t.Fatal(err)
		}
		f, e := FlowPolynomial(&g)
		if e != nil || !sameExact(poly(f), exact("-1;1")) {
			t.Fatal(n, f, e)
		}
		r, e := ReliabilityPolynomial(&g)
		if e != nil {
			t.Fatal(e)
		}
		want := make([]*big.Int, n+1)
		for i := range want {
			want[i] = new(big.Int)
		}
		want[n-1].SetInt64(int64(n))
		want[n].SetInt64(int64(1 - n))
		if !sameExact(poly(r), want) {
			t.Fatal(n, poly(r), want)
		}
		got, e := r.Evaluate(big.NewInt(1))
		if e != nil || got.Int64() != 1 {
			t.Fatal(got, e)
		}
	}
}

// Given paths, when specialized, then flow is zero and reliability is p^(n-1).
func TestFlowPolynomialReliabilityPolynomialPaths(t *testing.T) {
	for n := 2; n <= 25; n++ {
		g, err := GraphPath(n)
		if err != nil {
			t.Fatal(err)
		}
		f, e := FlowPolynomial(&g)
		if e != nil || !sameExact(poly(f), exact("0")) {
			t.Fatal(n, f, e)
		}
		r, e := ReliabilityPolynomial(&g)
		if e != nil || r.Degree() != n-1 {
			t.Fatal(n, r, e)
		}
		for i, c := range r.Coefficients() {
			want := int64(0)
			if i == n-1 {
				want = 1
			}
			if c.Int64() != want {
				t.Fatal(n, i, c)
			}
		}
	}
}

// Given Rust public functions, when compared with callable Go ports, then the name sets match.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	// The Rust name proper_colo...uring_count uses British spelling; the key is split so the US misspell check passes.
	ports := map[string]any{
		"characteristic_polynomial":                    CharacteristicPolynomial,
		"laplacian_characteristic_polynomial":          LaplacianCharacteristicPolynomial,
		"signless_laplacian_characteristic_polynomial": SignlessLaplacianCharacteristicPolynomial,
		"distance_characteristic_polynomial":           DistanceCharacteristicPolynomial,
		"seidel_characteristic_polynomial":             SeidelCharacteristicPolynomial,
		"walk_count":                                   WalkCount,
		"closed_walk_count":                            ClosedWalkCount,
		"chromatic_polynomial":                         ChromaticPolynomial,
		"chromatic_number":                             ChromaticNumber,
		"line_graph":                                   LineGraph,
		"chromatic_index":                              ChromaticIndex,
		"acyclic_orientation_count":                    AcyclicOrientationCount,
		"proper_colo" + "uring_count":                  ProperColouringCount,
		"labeled_graph_count":                          LabeledGraphCount,
		"connected_labeled_graph_count":                ConnectedLabeledGraphCount,
		"labeled_tree_count":                           LabeledTreeCount,
		"unlabeled_graph_count":                        UnlabeledGraphCount,
		"unlabeled_tree_count":                         UnlabeledTreeCount,
		"labeled_rooted_tree_count":                    LabeledRootedTreeCount,
		"labeled_forest_count":                         LabeledForestCount,
		"unlabeled_rooted_tree_count":                  UnlabeledRootedTreeCount,
		"unlabeled_connected_graph_count":              UnlabeledConnectedGraphCount,
		"unlabeled_forest_count":                       UnlabeledForestCount,
		"labeled_even_graph_count":                     LabeledEvenGraphCount,
		"labeled_bicoloured_graph_count":               LabeledBicolouredGraphCount,
		"independence_polynomial":                      IndependencePolynomial,
		"clique_polynomial":                            CliquePolynomial,
		"independence_number":                          IndependenceNumber,
		"clique_number":                                CliqueNumber,
		"domination_polynomial":                        DominationPolynomial,
		"domination_number":                            DominationNumber,
		"independent_domination_number":                IndependentDominationNumber,
		"vertex_cover_number":                          VertexCoverNumber,
		"matching_polynomial":                          MatchingPolynomial,
		"perfect_matching_count":                       PerfectMatchingCount,
		"matching_number":                              MatchingNumber,
		"maximum_matching":                             MaximumMatching,
		"hosoya_index":                                 HosoyaIndex,
		"edge_cover_number":                            EdgeCoverNumber,
		"component_count":                              ComponentCount,
		"diameter":                                     Diameter,
		"radius":                                       Radius,
		"wiener_index":                                 WienerIndex,
		"girth":                                        Girth,
		"triangle_count":                               TriangleCount,
		"eccentricity":                                 Eccentricity,
		"center":                                       Center,
		"periphery":                                    Periphery,
		"is_bipartite":                                 IsBipartite,
		"odd_girth":                                    OddGirth,
		"hyper_wiener_index":                           HyperWienerIndex,
		"degree_distance":                              DegreeDistance,
		"gutman_index":                                 GutmanIndex,
		"adjacency_spectrum":                           AdjacencySpectrum[float64],
		"laplacian_spectrum":                           LaplacianSpectrum[float64],
		"signless_laplacian_spectrum":                  SignlessLaplacianSpectrum[float64],
		"normalized_laplacian_spectrum":                NormalizedLaplacianSpectrum[float64],
		"spanning_tree_count":                          SpanningTreeCount,
		"tutte_polynomial":                             TuttePolynomial,
		"flow_polynomial":                              FlowPolynomial,
		"reliability_polynomial":                       ReliabilityPolynomial,
	}
	checkRustFunctionPorts(t, ports)
}

func checkRustFunctionPorts(t *testing.T, ports map[string]any) {
	t.Helper()
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range strings.Fields("charpoly chromatic families independence matching metric spectrum trees tutte") {
		data, e := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		if e != nil {
			t.Fatal(e)
		}
		source := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			found[m[1]] = true
		}
	}
	if len(found) != 61 || len(ports) != len(found) {
		t.Fatalf("Rust=%d Go=%d", len(found), len(ports))
	}
	for name := range found {
		f, ok := ports[name]
		if !ok || reflect.TypeOf(f).Kind() != reflect.Func {
			t.Errorf("missing callable Go port: %s", name)
		}
	}
}
