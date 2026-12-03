package graphinvariants

import (
	"math/big"
	"testing"
)

// Given generated tables, when colouring APIs run, then O/X values and named errors match.
func TestChromaticPolynomialReplay(t *testing.T) {
	total := 0
	for _, name := range []string{"chromatic_polynomial", "chromatic_number"} {
		r := replayExact(t, name, func(g *Graph, _ []int) ([]*big.Int, error) {
			if name == "chromatic_polynomial" {
				return poly(ChromaticPolynomial(g)), nil
			}
			return one(big.NewInt(int64(ChromaticNumber(g)))), nil
		})
		t.Logf("%s: %+v", name, r)
		total += r.Rows
	}
	requirePort(t, !(total != 64), total)
}

func TestChromaticIndexAcyclicOrientationCountReplay(t *testing.T) {
	total := 0
	for _, name := range []string{"line_graph", "chromatic_index", "acyclic_orientation_count", "proper_colouring_count"} {
		if name == "line_graph" {
			continue
		}
		r := replayExactFile(t, "../tests/data/chromatic_more.tsv", name, func(g *Graph, i []int) ([]*big.Int, error) {
			if name == "chromatic_index" {
				v, err := ChromaticIndex(g)
				return one(big.NewInt(int64(v))), err
			}
			var v *big.Int
			var err error
			if name == "acyclic_orientation_count" {
				v, err = AcyclicOrientationCount(g)
			} else {
				v, err = ProperColouringCount(g, uint32(i[0]))
			}
			return one(v), err
		})
		total += r.Rows
		t.Logf("%s: %+v", name, r)
	}
	table := readReplayTable(t, "../tests/data/chromatic_more.tsv")
	r := report{}
	for _, row := range table.Rows {
		if row[0] != "line_graph" {
			continue
		}
		r.Rows++
		g := graph(row[2])
		got, err := LineGraph(&g)
		if row[4] != "-" {
			r.ErrorRows++
			requirePort(t, !(!errorOK(row[4], err)), "%s: %v", row[1], err)
			continue
		}
		requirePort(t, !(err != nil), err)
		for _, want := range []string{row[5], row[6]} {
			if want == "-" {
				continue
			}
			requirePort(t, !(got != graph(want)), "line graph %s", row[1])
		}
	}
	t.Logf("line_graph: %+v", r)
	requirePort(t, !(total+r.Rows != 173), total, r)
}

// Given complete graphs, cycles and paths, evaluation agrees with independent closed forms.
func TestChromaticPolynomialClosedForms(t *testing.T) {
	for _, family := range []string{"complete", "cycle", "path"} {
		for n := 1; n <= 10; n++ {
			var g Graph
			switch family {
			case "complete":
				if n > 7 {
					continue
				}
				g, _ = GraphComplete(n)
			case "cycle":
				if n < 3 || n > 9 {
					continue
				}
				g, _ = GraphCycle(n)
			default:
				g, _ = GraphPath(n)
			}
			p := ChromaticPolynomial(&g)
			requirePort(t, !(p.Degree() != n || p.Coefficient(n).Cmp(big.NewInt(1)) != 0), family, n)
			for k := 0; k <= n; k++ {
				want := big.NewInt(1)
				switch family {
				case "complete":
					for j := 0; j < n; j++ {
						want.Mul(want, big.NewInt(int64(k-j)))
					}
				case "cycle":
					want.Exp(big.NewInt(int64(k-1)), big.NewInt(int64(n)), nil)
					sign := int64(1)
					if n%2 != 0 {
						sign = -1
					}
					want.Add(want, big.NewInt(sign*int64(k-1)))
				default:
					want.Exp(big.NewInt(int64(k-1)), big.NewInt(int64(n-1)), nil)
					want.Mul(want, big.NewInt(int64(k)))
				}
				got, err := p.Evaluate(big.NewInt(int64(k)))
				requirePort(t, !(err != nil || got.Cmp(want) != 0), "%s n=%d k=%d: %v %v", family, n, k, got, err)
			}
		}
	}
}

func bruteColourings(g Graph, k int) int64 {
	var colours [MaxVertices]int
	var visit func(int) int64
	visit = func(v int) int64 {
		if v == g.n {
			return 1
		}
		var count int64
		for c := 0; c < k; c++ {
			valid := true
			for u := 0; u < v; u++ {
				if g.HasEdge(u, v) && colours[u] == c {
					valid = false
				}
			}
			if valid {
				colours[v] = c
				count += visit(v + 1)
			}
		}
		return count
	}
	return visit(0)
}

// Given small graphs, exhaustive assignments prove the polynomial and proper-colouring count.
func TestChromaticPolynomialMatchesColouringCount(t *testing.T) {
	p, _ := GraphPath(4)
	c, _ := GraphCycle(5)
	for _, g := range []Graph{p, c, p.WithEdge(0, 2)} {
		poly := ChromaticPolynomial(&g)
		for k := 0; k <= 4; k++ {
			want := big.NewInt(bruteColourings(g, k))
			v, err := poly.Evaluate(big.NewInt(int64(k)))
			count, countErr := ProperColouringCount(&g, uint32(k))
			requirePort(t, !(err != nil || countErr != nil || v.Cmp(want) != 0 || count.Cmp(want) != 0), g, k, v, count, err, countErr)
		}
	}
}

func TestChromaticNumberNamedGraphs(t *testing.T) {
	wheel, _ := GraphWheel(6)
	bipartite, _ := GraphCompleteBipartite(3, 4)
	empty, _ := GraphEmpty(5)
	for _, tc := range []struct {
		g    Graph
		want int
	}{{GraphPetersen(), 3}, {wheel, 4}, {bipartite, 2}, {empty, 1}, {Graph{}, 0}} {
		requirePort(t, !(got := ChromaticNumber(&tc.g); got != tc.want), got, tc.want)
	}
}

// Given graph families, when edge colouring and orientations run, then family identities hold.
func TestChromaticIndexFamilyIdentities(t *testing.T) {
	for n := 1; n <= 6; n++ {
		g, _ := GraphComplete(n)
		want := n
		if n == 1 {
			want = 0
		} else if n%2 == 0 {
			want--
		}
		index, err := ChromaticIndex(&g)
		v, e := AcyclicOrientationCount(&g)
		fact := new(big.Int).MulRange(1, int64(n))
		requirePort(t, !(err != nil || e != nil || index != want || v.Cmp(fact) != 0), n, index, v, err, e)
		for k := 0; k < n; k++ {
			v, e := ProperColouringCount(&g, uint32(k))
			requirePort(t, !(e != nil || v.Sign() != 0), n, k, v, e)
		}
	}
	p := GraphPetersen()
	index, err := ChromaticIndex(&p)
	requirePort(t, !(err != nil || index != 4), index, err)
	for n := 3; n <= 8; n++ {
		cycle, _ := GraphCycle(n)
		path, _ := GraphPath(n)
		line, err := LineGraph(&cycle)
		requirePort(t, !(err != nil || line.n != n), line, err)
		for v := 0; v < n; v++ {
			requirePort(t, !(line.Degree(v) != 2), n, v)
		}
		for _, tc := range []struct {
			g    Graph
			want int64
		}{{cycle, (1 << n) - 2}, {path, 1 << (n - 1)}} {
			v, e := AcyclicOrientationCount(&tc.g)
			requirePort(t, !(e != nil || v.Cmp(big.NewInt(tc.want)) != 0), v, e)
		}
	}
}

// Given capacity, empty and overflow inputs, then limits and edge labels remain exact.
func TestChromaticIndexCapacityAndLimits(t *testing.T) {
	g, _ := GraphCycle(32)
	line, err := LineGraph(&g)
	requirePort(t, !(err != nil || line.n != 32), line, err)
	var edges [][2]int
	it := g.Edges()
	for e, ok := it.Next(); ok; e, ok = it.Next() {
		edges = append(edges, e)
	}
	for i, e := range edges {
		for j, f := range edges {
			want := i != j && (e[0] == f[0] || e[0] == f[1] || e[1] == f[0] || e[1] == f[1])
			requirePort(t, !(line.HasEdge(i, j) != want), i, j)
		}
	}
	index, err := ChromaticIndex(&g)
	requirePort(t, !(err != nil || index != 2), index, err)
	g, _ = GraphComplete(9)
	_, err = LineGraph(&g)
	requirePort(t, !(!errorOK("InvalidInput:g", err)), err)
	_, err = ChromaticIndex(&g)
	requirePort(t, !(!errorOK("InvalidInput:g", err)), err)
	g, _ = GraphEmpty(32)
	_, err = ProperColouringCount(&g, ^uint32(0))
	requirePort(t, !(!errorOK("NoValue", err)), err)
	g = Graph{}
	line, err = LineGraph(&g)
	requirePort(t, !(err != nil || line != g), line, err)
	index, err = ChromaticIndex(&g)
	requirePort(t, !(err != nil || index != 0), index, err)
	v, err := ProperColouringCount(&g, 0)
	requirePort(t, !(err != nil || v.Cmp(big.NewInt(1)) != 0), v, err)
	v, err = AcyclicOrientationCount(&g)
	requirePort(t, !(err != nil || v.Cmp(big.NewInt(1)) != 0), v, err)
	path, _ := GraphPath(5)
	cycle, _ := GraphCycle(5)
	for _, g := range []Graph{path, cycle, GraphPetersen()} {
		for k := 0; k < ChromaticNumber(&g); k++ {
			v, e := ProperColouringCount(&g, uint32(k))
			requirePort(t, !(e != nil || v.Sign() != 0), k, v, e)
		}
	}
}
