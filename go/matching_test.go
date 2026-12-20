package graphinvariants

import (
	"math/big"
	"testing"
)

// Given generated tables, when matching APIs run, then O/X values, errors and output edges agree.
func TestMatchingPolynomialPerfectMatchingCountHosoyaIndexEdgeCoverNumberReplay(t *testing.T) {
	total := 0
	for _, tc := range []struct{ name, file string }{
		{"matching_polynomial", "testdata/fixtures/exact.tsv"},
		{"perfect_matching_count", "testdata/fixtures/exact.tsv"},
		{"matching_number", "tests/data/matching_more.tsv"},
		{"maximum_matching", "tests/data/matching_more.tsv"},
		{"hosoya_index", "tests/data/matching_more.tsv"},
		{"edge_cover_number", "tests/data/matching_more.tsv"},
	} {
		r := replayExactFile(t, tc.file, tc.name, func(g *Graph, _ []int) ([]*big.Int, error) {
			switch tc.name {
			case "matching_polynomial":
				p := MatchingPolynomial(g)
				return poly(&p), nil
			case "perfect_matching_count":
				return one(PerfectMatchingCount(g)), nil
			case "hosoya_index":
				return one(HosoyaIndex(g)), nil
			case "matching_number":
				return one(big.NewInt(int64(MatchingNumber(g)))), nil
			case "maximum_matching":
				return one(big.NewInt(int64(checkMaximumMatching(t, g)))), nil
			default:
				v, e := EdgeCoverNumber(g)
				return one(big.NewInt(int64(v))), e
			}
		})
		t.Logf("%s: %+v", tc.name, r)
		total += r.Rows
	}
	requirePort(t, total == 128, total)
}

func checkMaximumMatching(t *testing.T, g *Graph) int {
	t.Helper()
	out := make([][2]int, 17)
	for i := range out {
		out[i] = [2]int{-1, -1}
	}
	k, e := MaximumMatching(g, out)
	requirePort(t, e == nil && k == MatchingNumber(g), g, k, e)
	used := uint32(0)
	for _, p := range out[:k] {
		u, v := p[0], p[1]
		mask := bit(u) | bit(v)
		requirePort(t, u < v && g.HasEdge(u, v) && used&mask == 0, g, p)
		used |= mask
	}
	for _, p := range out[k:] {
		requirePort(t, p == [2]int{-1, -1}, "tail changed", p)
	}
	return k
}

func TestMatchingPolynomialPathCharacteristicRecurrence(t *testing.T) {
	previous, current := []*big.Int{big.NewInt(0)}, []*big.Int{big.NewInt(1)}
	for n := 0; n <= 7; n++ {
		g, err := GraphPath(n)
		if err != nil {
			t.Fatal(err)
		}
		p := MatchingPolynomial(&g)
		requirePort(t, sameExact(poly(&p), current), n)
		next := make([]*big.Int, len(current)+1)
		for k := range next {
			next[k] = new(big.Int)
		}
		for k, v := range current {
			next[k+1].Set(v)
		}
		for k, v := range previous {
			next[k].Sub(next[k], v)
		}
		previous, current = current, next
	}
}

// Fraction-free elimination supplies an independent determinant, including zero pivots.
func matchingCharacteristicValue(t *testing.T, g *Graph, x int64) int64 {
	t.Helper()
	n := g.n
	a := make([][]int64, n)
	for u := range a {
		a[u] = make([]int64, n)
		for v := range a[u] {
			if u == v {
				a[u][v] = x
			} else if g.HasEdge(u, v) {
				a[u][v] = -1
			}
		}
	}
	previous, sign := int64(1), int64(1)
	for k := 0; k < n-1; k++ {
		r := k
		for r < n && a[r][k] == 0 {
			r++
		}
		if r == n {
			return 0
		}
		if r != k {
			a[r], a[k] = a[k], a[r]
			sign = -sign
		}
		pivot := a[k][k]
		for i := k + 1; i < n; i++ {
			below := a[i][k]
			for j := k + 1; j < n; j++ {
				numerator := pivot*a[i][j] - below*a[k][j]
				requirePort(t, numerator%previous == 0, numerator, previous)
				a[i][j] = numerator / previous
			}
			a[i][k] = 0
		}
		previous = pivot
	}
	return sign * a[n-1][n-1]
}

func TestMatchingPolynomialForestCharacteristicDeterminants(t *testing.T) {
	path, err := GraphPath(7)
	if err != nil {
		t.Fatal(err)
	}
	star, err := GraphStar(6)
	if err != nil {
		t.Fatal(err)
	}
	for _, g := range []Graph{path, star, graph("7:0-1,0-2,1-3,1-4,2-5,5-6"), graph("7:0-1,1-2,3-4")} {
		p := MatchingPolynomial(&g)
		for x := int64(0); x <= 4; x++ {
			v, e := p.Evaluate(big.NewInt(x))
			requirePort(t, e == nil && v.Cmp(big.NewInt(matchingCharacteristicValue(t, &g, x))) == 0, g, x, v, e)
		}
	}
}

func TestPerfectMatchingCountCompleteAndEdgeCases(t *testing.T) {
	want := big.NewInt(1)
	for k := 1; k <= 5; k++ {
		want.Mul(want, big.NewInt(int64(2*k-1)))
		g, err := GraphComplete(2 * k)
		if err != nil {
			t.Fatal(err)
		}
		requirePort(t, PerfectMatchingCount(&g).Cmp(want) == 0, k)
	}
	g := GraphPetersen()
	requirePort(t, PerfectMatchingCount(&g).Cmp(big.NewInt(6)) == 0, g)
	g = Graph{}
	requirePort(t, PerfectMatchingCount(&g).Cmp(big.NewInt(1)) == 0, g)
	for n := 1; n <= 31; n += 2 {
		complete, err := GraphComplete(n)
		if err != nil {
			t.Fatal(err)
		}
		requirePort(t, PerfectMatchingCount(&complete).Sign() == 0, n)
	}
	for _, n := range []int{1, 2, 31, 32} {
		empty, err := GraphEmpty(n)
		if err != nil {
			t.Fatal(err)
		}
		p := MatchingPolynomial(&empty)
		requirePort(t, PerfectMatchingCount(&empty).Sign() == 0 && p.Degree() == n && p.Coefficient(n).Cmp(big.NewInt(1)) == 0, n)
		for k := 0; k < n; k++ {
			requirePort(t, p.Coefficient(k).Sign() == 0, n, k)
		}
	}
	var edges [][2]int
	for v := 0; v < 32; v += 2 {
		edges = append(edges, [2]int{v, v + 1})
	}
	g, err := GraphFromEdges(32, edges)
	if err != nil {
		t.Fatal(err)
	}
	requirePort(t, PerfectMatchingCount(&g).Cmp(big.NewInt(1)) == 0, g)
	g, err = GraphStar(6)
	if err != nil {
		t.Fatal(err)
	}
	requirePort(t, PerfectMatchingCount(&g).Sign() == 0, g)
}

func TestMatchingPolynomialEdgeCoefficientAndParity(t *testing.T) {
	complete, err := GraphComplete(8)
	if err != nil {
		t.Fatal(err)
	}
	cycle, err := GraphCycle(7)
	if err != nil {
		t.Fatal(err)
	}
	for _, g := range []Graph{complete, cycle, GraphPetersen(), graph("6:1-4,2-5")} {
		p := MatchingPolynomial(&g)
		requirePort(t, p.Degree() == g.n && p.Coefficient(g.n).Cmp(big.NewInt(1)) == 0, g)
		requirePort(t, p.Coefficient(g.n-2).Cmp(big.NewInt(-int64(g.Size()))) == 0, g)
		for k, v := range p.Coefficients() {
			if k%2 != g.n%2 {
				requirePort(t, v.Sign() == 0, g, k)
			}
		}
	}
}

func TestMaximumMatchingHosoyaIndexEdgeCoverNumberIdentities(t *testing.T) {
	g, err := GraphPath(4)
	if err != nil {
		t.Fatal(err)
	}
	out := [][2]int{{-1, -1}}
	_, e := MaximumMatching(&g, out)
	requirePort(t, errorOK("InvalidInput:out", e) && out[0] == [2]int{-1, -1}, e, out)
	g, err = GraphEmpty(1)
	if err != nil {
		t.Fatal(err)
	}
	n, e := MaximumMatching(&g, nil)
	requirePort(t, e == nil && n == 0, n, e)
	a, b := int64(1), int64(1)
	for n := 1; n <= 16; n++ {
		path, err := GraphPath(n)
		if err != nil {
			t.Fatal(err)
		}
		complete, err := GraphComplete(n)
		if err != nil {
			t.Fatal(err)
		}
		star, err := GraphStar(n)
		if err != nil {
			t.Fatal(err)
		}
		for _, g := range []Graph{path, complete, star} {
			checkMaximumMatching(t, &g)
			perfect := PerfectMatchingCount(&g).Sign() > 0
			requirePort(t, (MatchingNumber(&g) == n/2 && n%2 == 0) == perfect, n, g)
		}
		requirePort(t, MatchingNumber(&path) == n/2, n)
		c, e := EdgeCoverNumber(&path)
		if n == 1 {
			requirePort(t, errorOK("NoValue", e), e)
		} else {
			requirePort(t, e == nil && c+MatchingNumber(&path) == n, n, e)
		}
		if n > 1 {
			a, b = b, a+b
		}
		requirePort(t, HosoyaIndex(&path).Cmp(big.NewInt(b)) == 0, n)
	}
}

// Given complete and empty graphs, Hosoya and edge cover counts satisfy their identities.
func TestHosoyaIndexCompleteAndEmptyGraphIdentities(t *testing.T) {
	a, b := int64(1), int64(1)
	for n := 2; n <= 12; n++ {
		a, b = b, b+int64(n-1)*a
		g, err := GraphComplete(n)
		if err != nil {
			t.Fatal(err)
		}
		requirePort(t, HosoyaIndex(&g).Cmp(big.NewInt(b)) == 0, n)
	}
	g := Graph{}
	requirePort(t, HosoyaIndex(&g).Cmp(big.NewInt(1)) == 0, g)
	c, e := EdgeCoverNumber(&g)
	requirePort(t, e == nil && c == 0, c, e)
}
