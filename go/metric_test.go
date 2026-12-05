package graphinvariants

import (
	"errors"
	"math/big"
	"testing"

	"github.com/ricemath/ricemath-graph-invariants-rust/go/internal/fixture"
)

// Given exact fixtures, when metrics run, then every O/X value and error kind/name matches.
func TestComponentCountDiameterRadiusWienerGirthTriangleReplay(t *testing.T) {
	for _, tc := range []struct {
		name   string
		f      func(*Graph) (uint64, error)
		errors int
	}{
		{"component_count", func(g *Graph) (uint64, error) { return nonnegativeMetric(ComponentCount(g)), nil }, 0},
		{"diameter", metricInt(Diameter), 6},
		{"radius", metricInt(Radius), 6},
		{"wiener_index", WienerIndex, 6},
		{"girth", metricInt(Girth), 13},
		{"triangle_count", func(g *Graph) (uint64, error) { return TriangleCount(g), nil }, 0},
	} {
		r := replayExact(t, tc.name, func(g *Graph, _ []int) ([]*big.Int, error) { v, e := tc.f(g); return one(new(big.Int).SetUint64(v)), e })
		t.Logf("%s: %+v", tc.name, r)
		requirePort(t, r.Rows == 51 && r.ErrorRows == tc.errors, tc.name, r)
	}
}

func metricInt(f func(*Graph) (int, error)) func(*Graph) (uint64, error) {
	return func(g *Graph) (uint64, error) { v, e := f(g); return nonnegativeMetric(v), e }
}

func moreMetric(name string, g *Graph, i []int) (uint64, error) {
	switch name {
	case "eccentricity":
		v, e := Eccentricity(g, i[0])
		return nonnegativeMetric(v), e
	case "center":
		v, e := Center(g)
		return uint64(v), e
	case "periphery":
		v, e := Periphery(g)
		return uint64(v), e
	case "is_bipartite":
		if IsBipartite(g) {
			return 1, nil
		}
		return 0, nil
	case "odd_girth":
		v, e := OddGirth(g)
		return nonnegativeMetric(v), e
	case "hyper_wiener_index":
		return HyperWienerIndex(g)
	case "degree_distance":
		return DegreeDistance(g)
	case "gutman_index":
		return GutmanIndex(g)
	default:
		panic("unknown metric")
	}
}

// Given the headerless additional fixture, when replayed, then all 461 rows match both routes.
func TestEccentricityCenterPeripheryBipartiteOddGirthDegreeDistanceGutmanReplay(t *testing.T) {
	table, e := fixture.Read("../tests/data/metric_more.tsv")
	if e != nil {
		t.Fatal(e)
	}
	rows := append([][]string{table.Columns}, table.Rows...)
	r := report{}
	for _, row := range rows {
		g := graph(row[2])
		v, err := moreMetric(row[0], &g, ints(row[3]))
		r.Rows++
		if row[4] != "-" {
			r.ErrorRows++
			requirePort(t, errorOK(row[4], err), row, err)
			continue
		}
		requirePort(t, err == nil, row, err)
		for _, want := range row[5:] {
			if want != "-" {
				requirePort(t, new(big.Int).SetUint64(v).Cmp(exact(want)[0]) == 0, row, v)
			}
		}
		if row[6] != "-" {
			r.XRows++
		}
	}
	t.Logf("metric_more: %+v", r)
	requirePort(t, r.Rows == 461, r)
}

// Given graph families through order 32, when measured, then their closed forms hold.
func TestDiameterCenterGirthFamilyIdentities(t *testing.T) {
	for n := 1; n <= 32; n++ {
		p := graphValue(GraphPath(n))
		k := uint64(n)
		d, de := Diameter(&p)
		r, re := Radius(&p)
		w, we := WienerIndex(&p)
		_, ge := Girth(&p)
		c, ce := Center(&p)
		_, oe := OddGirth(&p)
		requirePort(t, de == nil && re == nil && we == nil && ce == nil, n)
		requirePort(t, d == n-1 && r == n/2 && w == (k*k*k-k)/6, n, d, r, w)
		requirePort(t, ComponentCount(&p) == 1 && TriangleCount(&p) == 0 && errors.Is(ge, ErrNoValue), n)
		requirePort(t, c == bit(n/2)|bit((n-1)/2) && IsBipartite(&p) && errors.Is(oe, ErrNoValue), n, c)
		complete := graphValue(GraphComplete(n))
		gut, e := GutmanIndex(&complete)
		requirePort(t, e == nil && gut == (k-1)*(k-1)*k*(k-1)/2, n, gut)
	}
}

func TestGirthCycleCompleteAndPetersen(t *testing.T) {
	for n := 3; n <= 32; n++ {
		k := uint64(n)
		complete := graphValue(GraphComplete(n))
		cycle := graphValue(GraphCycle(n))
		g, e := Girth(&cycle)
		d, de := Diameter(&cycle)
		cg, cge := Girth(&complete)
		requirePort(t, e == nil && de == nil && cge == nil && g == n && d == n/2 && cg == 3, n)
		requirePort(t, TriangleCount(&complete) == k*(k-1)*(k-2)/6, n)
		if n%2 == 1 {
			o, e := OddGirth(&cycle)
			requirePort(t, e == nil && o == n, n, o)
		}
	}
	p := GraphPetersen()
	c, ce := Center(&p)
	v, ve := Periphery(&p)
	g, ge := Girth(&p)
	d, de := Diameter(&p)
	requirePort(t, ce == nil && ve == nil && ge == nil && de == nil && c == p.VertexSet() && v == c && g == 5 && d == 2 && TriangleCount(&p) == 0, p)
}

// Given empty/disconnected graphs and invalid vertices, when checked, then Rust error order is preserved.
func TestDiameterEccentricityErrorsAndBounds(t *testing.T) {
	for _, n := range []int{0, 2, 32} {
		g := graphValue(GraphEmpty(n))
		requirePort(t, ComponentCount(&g) == n && TriangleCount(&g) == 0, n)
		for _, f := range []func(*Graph) (uint64, error){metricInt(Diameter), metricInt(Radius), WienerIndex, metricInt(Girth), HyperWienerIndex, DegreeDistance, GutmanIndex} {
			_, e := f(&g)
			var detail *NoValueError
			requirePort(t, errors.As(e, &detail), n, e)
		}
		_, e := Eccentricity(&g, n)
		var detail *InvalidInputError
		requirePort(t, errors.As(e, &detail) && detail.Name == "v", n, e)
	}
	for _, g := range []Graph{graph("32:0-1"), graph("8:0-1,4-5,5-6,4-6")} {
		_, e := Diameter(&g)
		var detail *NoValueError
		requirePort(t, errors.As(e, &detail) && detail.Reason == "the graph is not connected", e)
	}
	g := graph("8:0-1,4-5,5-6,4-6")
	gir, e := Girth(&g)
	requirePort(t, e == nil && gir == 3 && ComponentCount(&g) == 5 && TriangleCount(&g) == 1, g)
	chord := graph("5:0-1,1-2,2-3,3-4,0-4,0-2")
	gir, e = Girth(&chord)
	requirePort(t, e == nil && gir == 3, gir)
	p := graphValue(GraphPath(32))
	c := graphValue(GraphCycle(9))
	s := graphValue(GraphStar(12))
	k := graphValue(GraphComplete(8))
	for _, g := range []Graph{p, c, s, k, GraphPetersen()} {
		r, e := Radius(&g)
		d, de := Diameter(&g)
		requirePort(t, e == nil && de == nil && r <= d && d <= 2*r, g)
	}
}

func nonnegativeMetric(v int) uint64 {
	if v < 0 {
		panic("negative metric")
	}
	return uint64(v)
}
