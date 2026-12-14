package main

import (
	"errors"
	"fmt"

	graphinvariants "github.com/ricemath/ricemath-graph-invariants-rust/go"
)

var _ = errors.Is

func ex0() {
	g, err := graphinvariants.GraphComplete(3)
	if err != nil {
		fmt.Println(err)
		return
	}
	out := make([]float64, g.Order())
	count, err := graphinvariants.AdjacencySpectrum(&g, out)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%d values: %.4f\n", count, out)
}

func ex1() {
	g, err := graphinvariants.GraphComplete(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	out := make([]float64, g.Order())
	count, err := graphinvariants.LaplacianSpectrum(&g, out)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%d values, the largest is %.4f\n", count, out[count-1])
}

func ex2() {
	g, err := graphinvariants.GraphComplete(3)
	if err != nil {
		fmt.Println(err)
		return
	}
	out := make([]float64, g.Order())
	count, err := graphinvariants.SignlessLaplacianSpectrum(&g, out)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%d values: %.4f\n", count, out)
}

func ex3() {
	g, err := graphinvariants.GraphComplete(3)
	if err != nil {
		fmt.Println(err)
		return
	}
	out := make([]float64, g.Order())
	count, err := graphinvariants.NormalizedLaplacianSpectrum(&g, out)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%d values, the largest is %.4f\n", count, out[count-1])
}

func ex4() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	n, err := graphinvariants.SpanningTreeCount(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex5() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	p, err := graphinvariants.CharacteristicPolynomial(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(p.Coefficients())
}

func ex6() {
	g, err := graphinvariants.GraphComplete(3)
	if err != nil {
		fmt.Println(err)
		return
	}
	p, err := graphinvariants.LaplacianCharacteristicPolynomial(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(p.Coefficients())
}

func ex7() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	p := graphinvariants.ChromaticPolynomial(&g)
	fmt.Println(p.Coefficients())
}

func ex8() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(graphinvariants.ChromaticNumber(&g))
}

func ex9() {
	g, err := graphinvariants.GraphComplete(3)
	if err != nil {
		fmt.Println(err)
		return
	}
	p, err := graphinvariants.TuttePolynomial(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i := 0; i <= p.XDegree(); i++ {
		for j := 0; j <= p.YDegree(); j++ {
			if c := p.Coefficient(i, j); c != 0 {
				fmt.Printf("%d * x^%d * y^%d\n", c, i, j)
			}
		}
	}
}

func ex10() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	p := graphinvariants.MatchingPolynomial(&g)
	fmt.Println(p.Coefficients())
}

func ex11() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(graphinvariants.PerfectMatchingCount(&g))
}

func ex12() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	p := graphinvariants.IndependencePolynomial(&g)
	fmt.Println(p.Coefficients())
}

func ex13() {
	g, err := graphinvariants.GraphComplete(3)
	if err != nil {
		fmt.Println(err)
		return
	}
	p := graphinvariants.CliquePolynomial(&g)
	fmt.Println(p.Coefficients())
}

func ex14() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(graphinvariants.IndependenceNumber(&g))
}

func ex15() {
	g, err := graphinvariants.GraphComplete(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(graphinvariants.CliqueNumber(&g))
}

func ex16() {
	n, err := graphinvariants.LabeledGraphCount(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex17() {
	n, err := graphinvariants.ConnectedLabeledGraphCount(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex18() {
	n, err := graphinvariants.LabeledTreeCount(5)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex19() {
	n, err := graphinvariants.UnlabeledGraphCount(5)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex20() {
	n, err := graphinvariants.UnlabeledTreeCount(10)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex21() {
	g, err := graphinvariants.GraphFromEdges(4, [][2]int{{0, 1}, {2, 3}})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(graphinvariants.ComponentCount(&g))
}

func ex22() {
	g, err := graphinvariants.GraphPath(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	n, err := graphinvariants.Diameter(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex23() {
	g, err := graphinvariants.GraphPath(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	n, err := graphinvariants.Radius(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex24() {
	g, err := graphinvariants.GraphPath(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	n, err := graphinvariants.WienerIndex(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex25() {
	g, err := graphinvariants.GraphCycle(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	n, err := graphinvariants.Girth(&g)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(n)
}

func ex26() {
	g, err := graphinvariants.GraphComplete(4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(graphinvariants.TriangleCount(&g))
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
}
