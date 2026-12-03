package graphinvariants_test

import (
	"errors"
	"fmt"

	graphinvariants "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

func ExampleCharacteristicPolynomial() {
	// docs:start
	// The first characteristic_polynomial fixture is the graph with no vertices.
	g := graphinvariants.Graph{}
	p, err := graphinvariants.CharacteristicPolynomial(&g)
	if err != nil {
		fmt.Printf("characteristic_polynomial: %v\n", err)
		return
	}
	fmt.Printf("characteristic_polynomial: %.10g\n", float64(p.Coefficient(0).Int64()))
	// docs:end

	// Output:
	// characteristic_polynomial: 1
}

func ExampleChromaticPolynomial() {
	g := graphinvariants.Graph{}
	p := graphinvariants.ChromaticPolynomial(&g)
	fmt.Printf("chromatic_polynomial: %.10g\n", float64(p.Coefficient(0).Int64()))
	// Output:
	// chromatic_polynomial: 1
}

func ExampleIndependencePolynomial() {
	g := graphinvariants.Graph{}
	p := graphinvariants.IndependencePolynomial(&g)
	fmt.Printf("independence_polynomial: %.10g\n", float64(p.Coefficient(0).Int64()))
	// Output:
	// independence_polynomial: 1
}

func ExampleComponentCount() {
	g := graphinvariants.Graph{}
	fmt.Printf("component_count: %.10g\n", float64(graphinvariants.ComponentCount(&g)))
	// Output:
	// component_count: 0
}

func Example_errors() {
	// docs:start
	// The first spanning_tree_count error fixture is the complete graph on 32 vertices.
	g, err := graphinvariants.GraphComplete(32)
	if err != nil {
		fmt.Printf("graph: %v\n", err)
		return
	}
	_, err = graphinvariants.SpanningTreeCount(&g)
	fmt.Printf("spanning_tree_count: %v\n", err)
	fmt.Printf("errors.Is(ErrNoValue): %t\n", errors.Is(err, graphinvariants.ErrNoValue))
	var detail *graphinvariants.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("errors.As(*NoValueError): %s\n", detail.Reason)
	}
	// docs:end

	// Output:
	// spanning_tree_count: no value: integer arithmetic overflow
	// errors.Is(ErrNoValue): true
	// errors.As(*NoValueError): integer arithmetic overflow
}
