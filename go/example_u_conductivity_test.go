package steam_test

import (
	"fmt"

	"ricemath.com/steam"
)

// Example_uncertaintyThermalConductivity shows a plain call and a call with an uncertainty.
func Example_uncertaintyThermalConductivity() {
	k, err := steam.ThermalConductivity(10.0, 600.0)
	if err != nil {
		panic(err)
	}
	p, err := steam.NewMeasured(10.0, 0.1)
	if err != nil {
		panic(err)
	}
	t, err := steam.NewMeasured(600.0, 1.0)
	if err != nil {
		panic(err)
	}
	u, err := steam.ThermalConductivityU(p, t)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.6g\n", k)
	fmt.Printf("uncertain: %.6g, std_dev %.3g\n", u.Value, u.StdDev)
	// Output:
	// plain: 0.0722471
	// uncertain: 0.0722471, std_dev 0.000594
}
