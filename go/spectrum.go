package graphinvariants

type spectrumKind uint8

const (
	adjacency spectrumKind = iota
	laplacian
	signlessLaplacian
	normalizedLaplacian
)

func matrixOf[T Float](g *Graph, kind spectrumKind) square[T] {
	var a square[T]
	for i := 0; i < g.Order(); i++ {
		di := g.Degree(i)
		for j := 0; j < g.Order(); j++ {
			edge := g.HasEdge(i, j)
			var v T
			switch {
			case (kind == laplacian || kind == signlessLaplacian) && i == j:
				v = T(di)
			case (kind == adjacency || kind == signlessLaplacian) && edge:
				v = 1
			case kind == laplacian && edge:
				v = -1
			case kind == normalizedLaplacian && i == j && di > 0:
				v = 1
			case kind == normalizedLaplacian && edge:
				v = -(1 / sqrt(T(di*g.Degree(j))))
			}
			put(&a, i, j, v)
		}
	}
	return a
}

func spectrumOf[T Float](g *Graph, kind spectrumKind, out []T) (int, error) {
	if e := checkOut(out, g.Order()); e != nil {
		return 0, e
	}
	a := matrixOf[T](g, kind)
	return symmetricEigenvalues(&a, g.Order(), out)
}

// AdjacencySpectrum writes ascending eigenvalues of A (dimensionless), returning n.
// InvalidInputError names out if short; NoValueError means Jacobi did not converge in 64 sweeps.
func AdjacencySpectrum[T Float](g *Graph, out []T) (int, error) { return spectrumOf(g, adjacency, out) }

// LaplacianSpectrum writes ascending eigenvalues of D-A (degree units), returning n.
// InvalidInputError names out if short; NoValueError means Jacobi did not converge in 64 sweeps.
func LaplacianSpectrum[T Float](g *Graph, out []T) (int, error) { return spectrumOf(g, laplacian, out) }

// SignlessLaplacianSpectrum writes ascending eigenvalues of D+A (degree units), returning n.
// InvalidInputError names out if short; NoValueError means Jacobi did not converge in 64 sweeps.
func SignlessLaplacianSpectrum[T Float](g *Graph, out []T) (int, error) {
	return spectrumOf(g, signlessLaplacian, out)
}

// NormalizedLaplacianSpectrum writes eigenvalues of I-D^(-1/2)AD^(-1/2), dimensionless in [0,2].
// Isolated diagonals are zero. It returns n; InvalidInputError names out if short,
// and NoValueError means Jacobi did not converge in 64 sweeps.
func NormalizedLaplacianSpectrum[T Float](g *Graph, out []T) (int, error) {
	return spectrumOf(g, normalizedLaplacian, out)
}
