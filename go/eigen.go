package graphinvariants

const maxSweeps = 64

type square[T Float] [MaxVertices][MaxVertices]T

func at[T Float](a *square[T], i, j int) T {
	if i < 0 || j < 0 || i >= MaxVertices || j >= MaxVertices {
		return 0
	}
	return a[i][j]
}

func put[T Float](a *square[T], i, j int, v T) {
	if i >= 0 && j >= 0 && i < MaxVertices && j < MaxVertices {
		a[i][j] = v
	}
}

func rotate[T Float](a *square[T], n, p, q int) {
	apq := at(a, p, q)
	if abs(apq) <= 0 {
		return
	}
	app, aqq := at(a, p, p), at(a, q, q)
	theta := (aqq - app) / (apq + apq)
	var t T
	if abs(theta) > 1/epsilon[T]() {
		t = T(0.5) / theta
	} else {
		sign := T(1)
		if theta < 0 {
			sign = -1
		}
		t = sign / (abs(theta) + sqrt(T(theta*theta)+1))
	}
	c := 1 / sqrt(T(t*t)+1)
	s := t * c
	tap := T(t * apq)
	put(a, p, p, app-tap)
	put(a, q, q, aqq+tap)
	put(a, p, q, 0)
	put(a, q, p, 0)
	for r := 0; r < n; r++ {
		if r == p || r == q {
			continue
		}
		arp, arq := at(a, r, p), at(a, r, q)
		x := T(c*arp) - T(s*arq)
		y := T(s*arp) + T(c*arq)
		put(a, r, p, x)
		put(a, p, r, x)
		put(a, r, q, y)
		put(a, q, r, y)
	}
}

func symmetricEigenvalues[T Float](a *square[T], n int, out []T) (int, error) {
	if e := checkOut(out, n); e != nil {
		return 0, e
	}
	var norm2 T
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			v := at(a, i, j)
			norm2 = norm2 + T(v*v)
		}
	}
	tol := T(epsilon[T]()*epsilon[T]()) * norm2
	for sweep := 0; sweep < maxSweeps; sweep++ {
		var off T
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				v := at(a, p, q)
				off = off + T(v*v)
			}
		}
		if off <= tol {
			for i := 0; i < n; i++ {
				out[i] = at(a, i, i)
			}
			sortEigenvalues(out[:n])
			return n, nil
		}
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				rotate(a, n, p, q)
			}
		}
	}
	return 0, &NoValueError{"the Jacobi method did not converge"}
}

func sortEigenvalues[T Float](v []T) {
	for i := 1; i < len(v); i++ {
		for j := i; j > 0 && v[j-1] > v[j]; j-- {
			v[j-1], v[j] = v[j], v[j-1]
		}
	}
}
