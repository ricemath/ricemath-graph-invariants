package graphinvariants

import (
	"math"
	"sort"
	"testing"
)

// Given both precision fixtures, when all four spectra run, then every row meets its original bound.
func TestAdjacencySpectrumLaplacianSpectrumReplay(t *testing.T) {
	spectrumReplay[float64](t)
	spectrumReplay[float32](t)
}

func spectrumReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name string
		f    func(*Graph, []T) (int, error)
	}{
		{"adjacency_spectrum", AdjacencySpectrum[T]},
		{"laplacian_spectrum", LaplacianSpectrum[T]},
		{"signless_laplacian_spectrum", SignlessLaplacianSpectrum[T]},
		{"normalized_laplacian_spectrum", NormalizedLaplacianSpectrum[T]},
	} {
		r := replayFloat(t, tc.name, func(g *Graph, i []int) ([]T, error) { return spectrum(g, i, tc.f) })
		t.Logf("%s f32=%v: %+v", tc.name, is32[T](), r)
		requirePort(t, r.Rows == 53 && r.ErrorRows == 2, tc.name, r)
	}
}

// petersen returns the Petersen graph by pointer for spectrumValues.
func petersen() *Graph { g := GraphPetersen(); return &g }

func spectrumValues(t *testing.T, g *Graph, f func(*Graph, []float64) (int, error)) []float64 {
	t.Helper()
	out := make([]float64, g.Order())
	n, e := f(g, out)
	requirePort(t, e == nil && n == len(out), e)
	return out
}

// Given standard families, when adjacency eigenvalues are computed, then trace, norm and closed forms hold.
func TestAdjacencySpectrumProperties(t *testing.T) {
	h := graphValue(GraphHypercube(4))
	grid := graphValue(GraphGrid(3, 5))
	w := graphValue(GraphWheel(9))
	for _, g := range []Graph{GraphPetersen(), h, grid, w} {
		ev := spectrumValues(t, &g, AdjacencySpectrum[float64])
		sum, sq := 0.0, 0.0
		for _, x := range ev {
			sum += x
			sq += x * x
		}
		requirePort(t, math.Abs(sum) < 1e-12 && closeValue(sq, float64(2*g.Size()), 256), sum, sq)
	}
	p := spectrumValues(t, petersen(), AdjacencySpectrum[float64])
	for i, v := range []float64{-2, -2, -2, -2, 1, 1, 1, 1, 1, 3} {
		requirePort(t, closeValue(p[i], v, 64), p)
	}
	b := graphValue(GraphGrid(4, 4))
	ev := spectrumValues(t, &b, AdjacencySpectrum[float64])
	for i, x := range ev {
		requirePort(t, math.Abs(x+ev[len(ev)-1-i]) < 1e-13, ev)
	}
	c := graphValue(GraphCycle(9))
	ev = spectrumValues(t, &c, AdjacencySpectrum[float64])
	want := make([]float64, 9)
	for i := range want {
		want[i] = 2 * math.Cos(2*math.Pi*float64(i)/9)
	}
	sort.Float64s(want)
	for i, x := range ev {
		requirePort(t, math.Abs(x-want[i]) < 1e-14, ev)
	}
}

// Given disconnected and bipartite graphs, when Laplacians run, then zero counts and spectral identities hold.
func TestLaplacianSpectrumProperties(t *testing.T) {
	g := graph("7:0-1,1-2,3-4,4-5,3-5")
	l := spectrumValues(t, &g, LaplacianSpectrum[float64])
	zeros := 0
	for _, x := range l {
		if math.Abs(x) < 1e-12 {
			zeros++
		}
	}
	requirePort(t, zeros == 3, l)
	q := graphValue(GraphHypercube(3))
	l = spectrumValues(t, &q, LaplacianSpectrum[float64])
	s := spectrumValues(t, &q, SignlessLaplacianSpectrum[float64])
	requirePort(t, maxDiff(l, s) < 1e-13, l, s)
	star := graphValue(GraphStar(7))
	c := graphValue(GraphCycle(5))
	for _, g := range []Graph{GraphPetersen(), star, c, g} {
		for _, x := range spectrumValues(t, &g, NormalizedLaplacianSpectrum[float64]) {
			requirePort(t, x > -1e-14 && x < 2+1e-14, x)
		}
	}
	p := spectrumValues(t, petersen(), LaplacianSpectrum[float64])
	product := 1.0
	for _, x := range p[1:] {
		product *= x
	}
	requirePort(t, math.Abs(product/10-2000) < 1e-9, product)
	k := graphValue(GraphComplete(5))
	for _, x := range spectrumValues(t, &k, LaplacianSpectrum[float64])[1:] {
		requirePort(t, math.Abs(x-5) < 1e-14, x)
	}
}

// Given float widths and caller slices, when spectra run, then checks and untouched tails match Rust.
func TestAdjacencySpectrumTypesAndSlices(t *testing.T) {
	g := GraphPetersen()
	a := make([]float32, 10)
	b := make([]float64, 10)
	_, e := LaplacianSpectrum(&g, a)
	_, f := LaplacianSpectrum(&g, b)
	requirePort(t, e == nil && f == nil && maxDiff(floatValues(a), b) < 1e-5, a, b)
	_, e = AdjacencySpectrum(&g, b[:9])
	requirePort(t, errorOK("InvalidInput:out", e), e)
	long := []float64{0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 7}
	n, e := AdjacencySpectrum(&g, long)
	requirePort(t, e == nil && n == 10 && closeValue(long[10], 7, 0) && closeValue(long[11], 7, 0), long)
}

func TestSpectrumMatrices(t *testing.T) {
	g := graph("3:0-1,1-2")
	a := matrixOf[float64](&g, adjacency)
	l := matrixOf[float64](&g, laplacian)
	q := matrixOf[float32](&g, signlessLaplacian)
	nl := matrixOf[float64](&g, normalizedLaplacian)
	requirePort(t, a[0][1] > 0.5 && math.Abs(a[0][2]) < 0.5, a)
	requirePort(t, closeValue(l[1][1], 2, 4) && closeValue(l[0][1], -1, 4), l)
	requirePort(t, closeValue(q[1][1], 2, 1) && closeValue(q[1][2], 1, 1), q)
	requirePort(t, math.Abs(nl[0][1]+math.Sqrt(0.5)) < 1e-15, nl)
	iso := matrixOf[float64](&Graph{n: 2}, normalizedLaplacian)
	requirePort(t, math.Abs(iso[0][0]) < 0.5, iso)
}
