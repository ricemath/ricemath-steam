package steam_test

import (
	"fmt"

	"ricemath.com/steam"
)

// Example_uncertainty shows the plain call and the uncertain call side by side.
func Example_uncertainty() {
	p, err := steam.B23Pressure(623.15)
	if err != nil {
		panic(err)
	}
	t, err := steam.NewMeasured(623.15, 0.5)
	if err != nil {
		panic(err)
	}
	u, err := steam.B23PressureU(t)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.10g MPa\n", p)
	fmt.Printf("uncertain: %.10g MPa, std_dev %.4g MPa\n", u.Value, u.StdDev)
	// Output:
	// plain: 16.52916425 MPa
	// uncertain: 16.52916425 MPa, std_dev 0.05158 MPa
}
