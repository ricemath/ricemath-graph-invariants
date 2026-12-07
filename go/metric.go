package graphinvariants

import "math/bits"

// distances uses -1 for unreachable vertices; a finite distance is at most 31.
func distances(g *Graph, source int) [MaxVertices]int {
	var out [MaxVertices]int
	for i := range out {
		out[i] = -1
	}
	frontier := bit(source)
	seen := frontier
	depth := 0
	for frontier != 0 {
		var next uint32
		for frontier != 0 {
			v := lowest(frontier)
			frontier &= frontier - 1
			out[v] = depth
			next |= g.Neighbors(v)
		}
		frontier = next &^ seen
		seen |= frontier
		depth++
	}
	return out
}

// ComponentCount counts connected components, in components; empty gives zero, with no errors.
func ComponentCount(g *Graph) int {
	remaining := g.VertexSet()
	count := 0
	for remaining != 0 {
		ds := distances(g, lowest(remaining))
		for v, d := range ds[:g.Order()] {
			if d >= 0 {
				remaining &^= bit(v)
			}
		}
		count++
	}
	return count
}

func distanceStats(g *Graph) (minimum, maximum int, sum uint64, err error) {
	if g.Order() == 0 {
		return 0, 0, 0, &NoValueError{"the graph has no vertices"}
	}
	minimum, maximum = MaxVertices, 0
	for source := 0; source < g.Order(); source++ {
		ds := distances(g, source)
		ecc := 0
		for v, d := range ds[:g.Order()] {
			if d < 0 {
				return 0, 0, 0, &NoValueError{"the graph is not connected"}
			}
			ecc = max(ecc, d)
			// At most 496 unordered pairs, each distance at most 31: no u64 overflow.
			if v > source {
				sum += uint64(d)
			}
		}
		minimum = min(minimum, ecc)
		maximum = max(maximum, ecc)
	}
	return minimum, maximum, sum, nil
}

// Diameter is max eccentricity, in edges; NoValueError means empty or disconnected.
func Diameter(g *Graph) (int, error) { _, d, _, e := distanceStats(g); return d, e }

// Radius is min eccentricity, in edges; NoValueError means empty or disconnected.
func Radius(g *Graph) (int, error) { r, _, _, e := distanceStats(g); return r, e }

// WienerIndex is sum d(u,v) over unordered pairs, in edges; NoValueError means empty or disconnected.
func WienerIndex(g *Graph) (uint64, error) { _, _, w, e := distanceStats(g); return w, e }

// Girth is the shortest cycle length, in edges; NoValueError means no cycle exists.
func Girth(g *Graph) (int, error) {
	shortest := MaxVertices + 1
	for u := 0; u < g.Order(); u++ {
		for rest := g.Neighbors(u) &^ lowBits(u+1); rest != 0; rest &= rest - 1 {
			v := lowest(rest)
			without := g.WithoutEdge(u, v)
			ds := distances(&without, u)
			if ds[v] >= 0 {
				shortest = min(shortest, ds[v]+1)
			}
		}
	}
	if shortest > MaxVertices {
		return 0, &NoValueError{"the graph has no cycle"}
	}
	return shortest, nil
}

// TriangleCount counts unordered pairwise adjacent triples, in triangles; it cannot fail.
func TriangleCount(g *Graph) uint64 {
	var count uint64
	for u := 0; u < g.Order(); u++ {
		for rest := g.Neighbors(u) &^ lowBits(u+1); rest != 0; rest &= rest - 1 {
			v := lowest(rest)
			common := g.Neighbors(u) & g.Neighbors(v) &^ lowBits(v+1)
			for common != 0 {
				count++
				common &= common - 1
			}
		}
	}
	return count
}

// Eccentricity is max distance from v, in edges; InvalidInputError names v first, then NoValueError means disconnected.
func Eccentricity(g *Graph, v int) (int, error) {
	if v < 0 || v >= g.Order() {
		return 0, &InvalidInputError{"v", "must be less than the graph order"}
	}
	ds := distances(g, v)
	maximum := 0
	for _, d := range ds[:g.Order()] {
		if d < 0 {
			return 0, &NoValueError{"the graph is not connected"}
		}
		maximum = max(maximum, d)
	}
	return maximum, nil
}

func extremalVertices(g *Graph, minimum bool) (uint32, error) {
	var best int
	var e error
	if minimum {
		best, e = Radius(g)
	} else {
		best, e = Diameter(g)
	}
	if e != nil {
		return 0, e
	}
	var vertices uint32
	for v := 0; v < g.Order(); v++ {
		ecc, err := Eccentricity(g, v)
		if err != nil {
			return 0, err
		}
		if ecc == best {
			vertices |= bit(v)
		}
	}
	return vertices, nil
}

// Center selects eccentricity=radius, as vertex bits; NoValueError means empty or disconnected.
func Center(g *Graph) (uint32, error) { return extremalVertices(g, true) }

// Periphery selects eccentricity=diameter, as vertex bits; NoValueError means empty or disconnected.
func Periphery(g *Graph) (uint32, error) { return extremalVertices(g, false) }

// IsBipartite reports absence of odd cycles, as a boolean; all graphs are accepted without errors.
func IsBipartite(g *Graph) bool { _, e := OddGirth(g); return e != nil }

// OddGirth is min(2d+1) over same-layer BFS edges, in edges; NoValueError means no odd cycle.
func OddGirth(g *Graph) (int, error) {
	best := MaxVertices + 1
	for s := 0; s < g.Order(); s++ {
		ds := distances(g, s)
		for u := 0; u < g.Order(); u++ {
			for rest := g.Neighbors(u) &^ lowBits(u+1); rest != 0; rest &= rest - 1 {
				v := lowest(rest)
				if ds[u] >= 0 && ds[u] == ds[v] {
					best = min(best, 2*ds[u]+1)
				}
			}
		}
	}
	if best > MaxVertices {
		return 0, &NoValueError{"the graph has no odd cycle"}
	}
	return best, nil
}

func weightedDistances(g *Graph, kind int) (uint64, error) {
	if g.Order() == 0 {
		return 0, &NoValueError{"the graph has no vertices"}
	}
	var total uint64
	for u := 0; u < g.Order(); u++ {
		ds := distances(g, u)
		for v, distance := range ds[:g.Order()] {
			if distance < 0 {
				return 0, &NoValueError{"the graph is not connected"}
			}
			if v <= u {
				continue
			}
			d := uint64(distance)
			a, b := metricDegree(g, u), metricDegree(g, v)
			// d,a,b <= 31 and at most 496 pairs: every intermediate and total fits u64.
			var value uint64
			switch kind {
			case 0:
				value = (d*d + d) / 2
			case 1:
				value = (a + b) * d
			default:
				value = a * b * d
			}
			total += value
		}
	}
	return total, nil
}

// HyperWienerIndex sums (d²+d)/2 over unordered pairs, in edge-distance units; NoValueError means empty or disconnected.
func HyperWienerIndex(g *Graph) (uint64, error) { return weightedDistances(g, 0) }

// DegreeDistance sums (deg(u)+deg(v))*d, in degree-distance units; NoValueError means empty or disconnected.
func DegreeDistance(g *Graph) (uint64, error) { return weightedDistances(g, 1) }

// GutmanIndex sums deg(u)*deg(v)*d, in degree-product-distance units; NoValueError means empty or disconnected.
func GutmanIndex(g *Graph) (uint64, error) { return weightedDistances(g, 2) }

// metricDegree converts the nonnegative popcount to the distance sum width.
func metricDegree(g *Graph, v int) uint64 {
	d := bits.OnesCount32(g.Neighbors(v))
	if d < 0 {
		return 0
	}
	return uint64(d)
}
