package main

import (
	"errors"
	"fmt"

	graphinvariants "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

func main() {
	g, err := graphinvariants.GraphComplete(32)
	if err != nil {
		fmt.Println(err)
		return
	}
	_, err = graphinvariants.SpanningTreeCount(&g)
	fmt.Println("error:", err)
	fmt.Println("no value:", errors.Is(err, graphinvariants.ErrNoValue))
	var detail *graphinvariants.NoValueError
	if errors.As(err, &detail) {
		fmt.Println("reason:", detail.Reason)
	}
}
