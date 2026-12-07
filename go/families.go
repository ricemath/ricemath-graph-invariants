package graphinvariants

import "math/big"

func familyLimit(n, limit int) error {
	if n < 0 || n > limit {
		return &InvalidInputError{Name: "n", Reason: "n is above the largest value of this function"}
	}
	return nil
}
func natural(n int) *big.Int                            { return big.NewInt(int64(n)) }
func (c *checkedArithmetic) sub(a, b *big.Int) *big.Int { return c.check(new(big.Int).Sub(a, b)) }
func (c *checkedArithmetic) power(base, exponent int) *big.Int {
	return c.check(new(big.Int).Exp(natural(base), natural(exponent), nil))
}

func (c *checkedArithmetic) choose(n, k int) *big.Int {
	r := natural(1)
	for i := 0; i < min(k, n-k); i++ {
		r = new(big.Int).Quo(c.mul(r, natural(n-i)), natural(i+1))
	}
	return r
}

// LabeledGraphCount returns 2^(n(n-1)/2), a unitless graph count (1 at n=0).
// InvalidInputError names n outside 0..16; NoValueError reports u128 overflow.
func LabeledGraphCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 16); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	v := c.power(2, n*max(n-1, 0)/2)
	return v, c.err
}

// ConnectedLabeledGraphCount returns g_n-sum C(n-1,k-1)c_k g_(n-k), a unitless count.
// The n=0 convention is 1. InvalidInputError names n outside 0..16; NoValueError reports u128 overflow.
func ConnectedLabeledGraphCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 16); e != nil {
		return nil, e
	}
	counts := make([]*big.Int, n+1)
	counts[0] = natural(1)
	c := checkedArithmetic{unsigned: true}
	for m := 1; m <= n; m++ {
		sum := natural(0)
		for k := 1; k < m; k++ {
			g, e := LabeledGraphCount(m - k)
			if e != nil {
				return nil, e
			}
			sum = c.add(sum, c.mul(c.mul(c.choose(m-1, k-1), counts[k]), g))
		}
		g, e := LabeledGraphCount(m)
		if e != nil {
			return nil, e
		}
		counts[m] = c.sub(g, sum)
	}
	return counts[n], c.err
}

// LabeledTreeCount returns n^(n-2), a unitless tree count, with 1 at n=0,1.
// InvalidInputError names n outside 0..28; NoValueError reports u128 overflow.
func LabeledTreeCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 28); e != nil {
		return nil, e
	}
	if n < 2 {
		return natural(1), nil
	}
	c := checkedArithmetic{unsigned: true}
	v := c.power(n, n-2)
	return v, c.err
}

func familyGCD(a, b int) int {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

// UnlabeledGraphCount returns sum_lambda (n!/z_lambda)2^edgeOrbits / n!, a unitless count.
// InvalidInputError names n outside 0..16; NoValueError reports checked u128 overflow.
func UnlabeledGraphCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 16); e != nil {
		return nil, e
	}
	if n == 0 {
		return natural(1), nil
	}
	c := checkedArithmetic{unsigned: true}
	fact := natural(1)
	for i := 1; i <= n; i++ {
		fact = c.mul(fact, natural(i))
	}
	parts := make([]int, n)
	parts[0] = n
	length, total := 1, natural(0)
	for {
		term := partitionGraphTerm(&c, parts[:length], fact)
		total = c.add(total, term)
		i := length - 1
		for i >= 0 && parts[i] == 1 {
			i--
		}
		if i < 0 {
			break
		}
		rem, v := length-i, parts[i]-1
		parts[i] = v
		length = i + 1
		for rem > 0 {
			p := min(v, rem)
			parts[length] = p
			length++
			rem -= p
		}
	}
	return new(big.Int).Quo(total, fact), c.err
}

func partitionGraphTerm(c *checkedArithmetic, parts []int, fact *big.Int) *big.Int {
	z, run, previous, edges := natural(1), 0, 0, 0
	for i, a := range parts {
		if a == previous {
			run++
		} else {
			run = 1
			previous = a
		}
		z = c.mul(z, c.mul(natural(a), natural(run)))
		edges += a / 2
		for _, b := range parts[i+1:] {
			edges += familyGCD(a, b)
		}
	}
	return c.mul(new(big.Int).Quo(fact, z), c.power(2, edges))
}

func rootedCounts(c *checkedArithmetic, n int) []*big.Int {
	r, s := make([]*big.Int, max(n+1, 2)), make([]*big.Int, n+1)
	r[0], r[1] = natural(0), natural(1)
	for m := 1; m < n; m++ {
		s[m] = natural(0)
		for d := 1; d <= m; d++ {
			if m%d == 0 {
				s[m] = c.add(s[m], c.mul(natural(d), r[d]))
			}
		}
		sum := natural(0)
		for k := 1; k <= m; k++ {
			sum = c.add(sum, c.mul(s[k], r[m-k+1]))
		}
		q, rem := new(big.Int).QuoRem(sum, natural(m), new(big.Int))
		if rem.Sign() != 0 {
			c.err = overflowError()
		}
		r[m+1] = q
	}
	return r
}

// UnlabeledTreeCount returns r_n-(sum r_i*r_(n-i)-[2|n]r_(n/2))/2, unitless free trees.
// The n=0 convention is 1. InvalidInputError names n outside 0..84; NoValueError reports u128 overflow.
func UnlabeledTreeCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 84); e != nil {
		return nil, e
	}
	if n < 3 {
		return natural(1), nil
	}
	c := checkedArithmetic{unsigned: true}
	r := rootedCounts(&c, n)
	pairs := natural(0)
	for i := 1; i < n; i++ {
		pairs = c.add(pairs, c.mul(r[i], r[n-i]))
	}
	if n%2 == 0 {
		pairs = c.sub(pairs, r[n/2])
	}
	v := c.sub(r[n], new(big.Int).Quo(pairs, natural(2)))
	return v, c.err
}

// LabeledRootedTreeCount returns n^(n-1), a unitless rooted-tree count (0 at n=0).
// InvalidInputError names n outside 0..27; NoValueError reports u128 overflow.
func LabeledRootedTreeCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 27); e != nil {
		return nil, e
	}
	if n == 0 {
		return natural(0), nil
	}
	c := checkedArithmetic{unsigned: true}
	v := c.power(n, n-1)
	return v, c.err
}

// LabeledForestCount returns f_n=sum C(n-1,k-1)k^(k-2)f_(n-k), a unitless count (f_0=1).
// InvalidInputError names n outside 0..28; NoValueError reports u128 overflow.
func LabeledForestCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 28); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	f := make([]*big.Int, n+1)
	f[0] = natural(1)
	for m := 1; m <= n; m++ {
		sum := natural(0)
		for k := 1; k <= m; k++ {
			trees, e := LabeledTreeCount(k)
			if e != nil {
				return nil, e
			}
			sum = c.add(sum, c.mul(c.mul(c.choose(m-1, k-1), trees), f[m-k]))
		}
		f[m] = sum
	}
	return f[n], c.err
}

// UnlabeledRootedTreeCount returns r_n with (n-1)r_n=sum_{k=1}^{n-1}(sum_{d|k}d*r_d)r_(n-k).
// Counts are unitless; r_0=0. InvalidInputError names n outside 0..84; NoValueError reports u128 overflow.
func UnlabeledRootedTreeCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 84); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	r := rootedCounts(&c, n)
	return r[n], c.err
}

// UnlabeledConnectedGraphCount returns the inverse Euler transform of unlabeled graph counts, unitless.
// The n=0 convention is 1. InvalidInputError names n outside 0..16; NoValueError reports u128 overflow.
func UnlabeledConnectedGraphCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 16); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	graphs, logarithm, connected := make([]*big.Int, n+1), make([]*big.Int, n+1), make([]*big.Int, n+1)
	graphs[0], connected[0] = natural(1), natural(1)
	for m := 1; m <= n; m++ {
		var err error
		graphs[m], err = UnlabeledGraphCount(m)
		if err != nil {
			return nil, err
		}
		a := c.mul(natural(m), graphs[m])
		for k := 1; k < m; k++ {
			a = c.sub(a, c.mul(logarithm[k], graphs[m-k]))
		}
		logarithm[m] = a
		for d := 1; d < m; d++ {
			if m%d == 0 {
				a = c.sub(a, c.mul(natural(d), connected[d]))
			}
		}
		connected[m] = new(big.Int).Quo(a, natural(m))
	}
	return connected[n], c.err
}

// UnlabeledForestCount returns the Euler transform f_n=sum_{k=1}^n(sum_{d|k}d*t_d)f_(n-k)/n.
// Counts are unitless, f_0=1. InvalidInputError names n outside 0..84; NoValueError reports u128 overflow.
func UnlabeledForestCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 84); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	trees, b, f := make([]*big.Int, n+1), make([]*big.Int, n+1), make([]*big.Int, n+1)
	f[0] = natural(1)
	for m := 1; m <= n; m++ {
		var err error
		trees[m], err = UnlabeledTreeCount(m)
		if err != nil {
			return nil, err
		}
		b[m] = natural(0)
		for d := 1; d <= m; d++ {
			if m%d == 0 {
				b[m] = c.add(b[m], c.mul(natural(d), trees[d]))
			}
		}
		sum := natural(0)
		for k := 1; k <= m; k++ {
			sum = c.add(sum, c.mul(b[k], f[m-k]))
		}
		f[m] = new(big.Int).Quo(sum, natural(m))
	}
	return f[n], c.err
}

// LabeledEvenGraphCount returns 2^((n-1)(n-2)/2), a unitless count, with 1 at n=0,1.
// InvalidInputError names n outside 0..17; NoValueError reports u128 overflow.
func LabeledEvenGraphCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 17); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	v := c.power(2, max(n-1, 0)*max(n-2, 0)/2)
	return v, c.err
}

// LabeledBicolouredGraphCount returns sum C(n,k)2^(k(n-k)), counting graphs with chosen labeled colors.
// Counts are unitless. InvalidInputError names n outside 0..20; NoValueError reports u128 overflow.
func LabeledBicolouredGraphCount(n int) (*big.Int, error) {
	if e := familyLimit(n, 20); e != nil {
		return nil, e
	}
	c := checkedArithmetic{unsigned: true}
	sum := natural(0)
	for k := 0; k <= n; k++ {
		sum = c.add(sum, c.mul(c.choose(n, k), c.power(2, k*(n-k))))
	}
	return sum, c.err
}
