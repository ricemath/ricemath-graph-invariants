// Package graphinvariantscgo calls the Rust graph invariants through the C library.
// It requires cgo and target/release/libricemath_graph_invariants_capi.a; build it
// with cargo build --release -p ricemath-graph-invariants-capi before building Go.
// The pure Go package graphinvariants is the default and needs no native library.
// This package accepts its Graph and returns its IntPoly, TuttePoly, and big.Int
// types. Spectra use float64 or the F32-suffixed float32 functions.
// The following invariants have no C export and remain in the pure Go package:
// DominationPolynomial, DominationNumber, IndependentDominationNumber, VertexCoverNumber, Eccentricity, Center,
// Periphery, IsBipartite, OddGirth, HyperWienerIndex, DegreeDistance, GutmanIndex, LineGraph, ChromaticIndex,
// AcyclicOrientationCount, ProperColouringCount, FlowPolynomial, ReliabilityPolynomial,
// SignlessLaplacianCharacteristicPolynomial, DistanceCharacteristicPolynomial, SeidelCharacteristicPolynomial,
// WalkCount, ClosedWalkCount, MatchingNumber, MaximumMatching, HosoyaIndex, EdgeCoverNumber,
// LabeledRootedTreeCount, LabeledForestCount, UnlabeledRootedTreeCount, UnlabeledConnectedGraphCount,
// UnlabeledForestCount, LabeledEvenGraphCount, LabeledBicolouredGraphCount.
//
// This package is for tests in a clone of this repository. First build the C
// library with cargo build --release -p ricemath-graph-invariants-capi, as
// tools/gate.sh does. Then run go test -tags ricemath_capi ./cgo/... in go/.
// The package requires cgo and the ricemath_capi build tag. It does not work
// from the module cache.
package graphinvariantscgo
