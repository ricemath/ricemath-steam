package steam

var region1Table = []term{
	{0, -2, 0.14632971213167},
	{0, -1, -0.84548187169114},
	{0, 0, -0.37563603672040e1},
	{0, 1, 0.33855169168385e1},
	{0, 2, -0.95791963387872},
	{0, 3, 0.15772038513228},
	{0, 4, -0.16616417199501e-1},
	{0, 5, 0.81214629983568e-3},
	{1, -9, 0.28319080123804e-3},
	{1, -7, -0.60706301565874e-3},
	{1, -1, -0.18990068218419e-1},
	{1, 0, -0.32529748770505e-1},
	{1, 1, -0.21841717175414e-1},
	{1, 3, -0.52838357969930e-4},
	{2, -3, -0.47184321073267e-3},
	{2, 0, -0.30001780793026e-3},
	{2, 1, 0.47661393906987e-4},
	{2, 3, -0.44141845330846e-5},
	{2, 17, -0.72694996297594e-15},
	{3, -4, -0.31679644845054e-4},
	{3, 0, -0.28270797985312e-5},
	{3, 6, -0.85205128120103e-9},
	{4, -5, -0.22425281908000e-5},
	{4, -2, -0.65171222895601e-6},
	{4, 10, -0.14341729937924e-12},
	{5, -8, -0.40516996860117e-6},
	{8, -11, -0.12734301741641e-8},
	{8, -6, -0.17424871230634e-9},
	{21, -29, -0.68762131295531e-18},
	{23, -31, 0.14478307828521e-19},
	{29, -38, 0.26335781662795e-22},
	{30, -39, -0.11947622640071e-22},
	{31, -40, 0.18228094581404e-23},
	{32, -41, -0.93537087292458e-25},
}

// Region1 evaluates the IF97 liquid Gibbs sum n*(7.1-p/16.53)^I*(1386/t-1.222)^J.
// Inputs are p in MPa and t in K; State documents output units. Saturation side is unchecked.
// InvalidInputError names nonfinite/nonpositive inputs, checked p then t;
// OutOfRangeError names p above 100 or t outside 273.15..623.15 K.
// NoValueError denotes a nonfinite rounded field. Bounds and results round to T.
func Region1[T Float](p, t T) (State[T], error) {
	pressure, err := check("p", p, 0, 100, false, "p <= 100 MPa")
	if err != nil {
		return State[T]{}, err
	}
	temp, err := check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")
	if err != nil {
		return State[T]{}, err
	}
	return region1Eval[T](pressure, temp)
}

func region1Eval[T Float](p, t float64) (State[T], error) {
	pi, tau, g := region1Gibbs(p, t)
	return fromGibbs[T](p, t, pi, tau, g)
}

func region1Gibbs(p, t float64) (piOut, tauOut float64, gOut gibbs) {
	pi, tau := p/16.53, 1386./t
	d := series(region1Table, 7.1-pi, tau-1.222)
	return pi, tau, gibbs{d.f, -d.fx, d.fxx, d.fy, d.fyy, -d.fxy}
}
