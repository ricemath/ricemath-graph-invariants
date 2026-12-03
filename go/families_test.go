package graphinvariants

import (
	"math/big"
	"testing"
)

type familyCount func(int) (*big.Int, error)

var familyFunctions = []struct {
	name  string
	f     familyCount
	limit int
}{
	{"labeled_graph_count", LabeledGraphCount, 16},
	{"connected_labeled_graph_count", ConnectedLabeledGraphCount, 16},
	{"labeled_tree_count", LabeledTreeCount, 28},
	{"unlabeled_graph_count", UnlabeledGraphCount, 16},
	{"unlabeled_tree_count", UnlabeledTreeCount, 84},
	{"labeled_rooted_tree_count", LabeledRootedTreeCount, 27},
	{"labeled_forest_count", LabeledForestCount, 28},
	{"unlabeled_rooted_tree_count", UnlabeledRootedTreeCount, 84},
	{"unlabeled_connected_graph_count", UnlabeledConnectedGraphCount, 16},
	{"unlabeled_forest_count", UnlabeledForestCount, 84},
	{"labeled_even_graph_count", LabeledEvenGraphCount, 17},
	{"labeled_bicoloured_graph_count", LabeledBicolouredGraphCount, 20},
}

// Given generated fixtures, every family count matches O/X and error kind/input name.
func TestConnectedLabeledGraphCountLabeledForestCountReplay(t *testing.T) {
	totals := [3]int{}
	for j, tc := range familyFunctions {
		file := "../tests/fixtures/exact.tsv"
		group := 0
		if j >= 8 {
			file = "../tests/data/families_euler.tsv"
			group = 1
		} else if j >= 5 {
			file = "../tests/data/families_more.tsv"
			group = 2
		}
		r := replayExactFile(t, file, tc.name, func(_ *Graph, i []int) ([]*big.Int, error) { v, e := tc.f(i[0]); return one(v), e })
		t.Logf("%s: %+v", tc.name, r)
		requirePort(t, !(r.Rows == 0), tc.name)
		totals[group] += r.Rows
	}
	requirePort(t, !(totals != [3]int{111, 62, 145}), totals)
}

func familyValue(t *testing.T, f familyCount, n int) *big.Int {
	t.Helper()
	v, e := f(n)
	requirePort(t, !(e != nil), n, e)
	return v
}

// Given boundary and negative inputs, then limits succeed and invalid inputs name n.
func TestLabeledGraphCountLimits(t *testing.T) {
	for _, tc := range familyFunctions {
		familyValue(t, tc.f, tc.limit)
		for _, n := range []int{-1, tc.limit + 1, int(^uint(0) >> 1)} {
			_, e := tc.f(n)
			requirePort(t, !(!errorOK("InvalidInput:n", e)), tc.name, n, e)
		}
		want := int64(1)
		if tc.name == "labeled_rooted_tree_count" || tc.name == "unlabeled_rooted_tree_count" {
			want = 0
		}
		requirePort(t, !(familyValue(t, tc.f, 0).Cmp(big.NewInt(want)) != 0), tc.name)
	}
}

// Given all labeled graphs, decomposing the component of vertex 0 recovers their count.
func TestConnectedLabeledGraphCountSumIdentity(t *testing.T) {
	for n := 1; n <= 16; n++ {
		sum := new(big.Int)
		for k := 1; k <= n; k++ {
			term := new(big.Int).Binomial(int64(n-1), int64(k-1))
			term.Mul(term, familyValue(t, ConnectedLabeledGraphCount, k))
			term.Mul(term, familyValue(t, LabeledGraphCount, n-k))
			sum.Add(sum, term)
		}
		requirePort(t, !(sum.Cmp(familyValue(t, LabeledGraphCount, n)) != 0), n, sum)
	}
}

// Given labeled and unlabeled counts, then orbit-size bounds and Euler bounds hold.
func TestLabeledEvenGraphCountLabeledBicolouredGraphCountBounds(t *testing.T) {
	fact := big.NewInt(1)
	for n := 1; n <= 12; n++ {
		fact.Mul(fact, big.NewInt(int64(n)))
		for _, pair := range [][2]familyCount{{LabeledGraphCount, UnlabeledGraphCount}, {LabeledTreeCount, UnlabeledTreeCount}} {
			l, u := familyValue(t, pair[0], n), familyValue(t, pair[1], n)
			requirePort(t, !(l.Cmp(u) < 0 || l.Cmp(new(big.Int).Mul(fact, u)) > 0), n, l, u)
		}
	}
	for n := 0; n <= 16; n++ {
		requirePort(t, !(familyValue(t, UnlabeledConnectedGraphCount, n).Cmp(familyValue(t, UnlabeledGraphCount, n)) > 0), n)
	}
	for n := 0; n <= 84; n++ {
		trees := familyValue(t, UnlabeledTreeCount, n)
		requirePort(t, !(familyValue(t, UnlabeledForestCount, n).Cmp(trees) < 0), n)
		requirePort(t, !(n > 0 && familyValue(t, UnlabeledRootedTreeCount, n).Cmp(trees) < 0), n)
	}
	for n := 1; n <= 17; n++ {
		requirePort(t, !(familyValue(t, LabeledEvenGraphCount, n).Cmp(familyValue(t, LabeledGraphCount, n-1)) != 0), n)
	}
	for n := 0; n <= 20; n++ {
		requirePort(t, !(familyValue(t, LabeledBicolouredGraphCount, n).Cmp(new(big.Int).Lsh(big.NewInt(1), uint(n))) < 0), n)
	}
	for n := 1; n <= 27; n++ {
		want := new(big.Int).Mul(big.NewInt(int64(n)), familyValue(t, LabeledTreeCount, n))
		requirePort(t, !(familyValue(t, LabeledRootedTreeCount, n).Cmp(want) != 0), n)
	}
}

func requirePort(t *testing.T, condition bool, details ...any) {
	t.Helper()
	if !condition {
		t.Fatal(details...)
	}
}
