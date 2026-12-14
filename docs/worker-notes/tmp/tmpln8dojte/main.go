package main

import (
	"fmt"

	graphinvariants "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

func main() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	trees, err := graphinvariants.SpanningTreeCount(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	d, err := graphinvariants.Diameter(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("spanning trees:", trees)
	fmt.Println("diameter:", d)
}
