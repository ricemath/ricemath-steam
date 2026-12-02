package steam_test

import (
	"errors"
	"fmt"
	"math"

	steam "github.com/ricemath/ricemath-steam-rust/go"
)

func ExampleB23Pressure() {
	// docs:start
	p, err := steam.B23Pressure(623.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("B23 pressure: %.10g MPa\n", p)
	// docs:end

	// Output:
	// B23 pressure: 16.52916425 MPa
}

func ExampleThermalConductivityBackground() {
	k, err := steam.ThermalConductivityBackground(0.0, 273.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Background conductivity: %.10g W/(m K)\n", k)
	// Output:
	// Background conductivity: 0.01676394595 W/(m K)
}

func ExampleSaturationPressure() {
	p, err := steam.SaturationPressure(273.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Saturation pressure: %.10g MPa\n", p)
	// Output:
	// Saturation pressure: 0.0006112126774 MPa
}

func ExampleRegion5() {
	s, err := steam.Region5(1e-6, 1073.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Region 5 volume: %.10g m^3/kg\n", s.V)
	// Output:
	// Region 5 volume: 495286.626 m^3/kg
}

func Example_errors() {
	// docs:start
	_, err := steam.SaturationPressure(math.NaN())
	fmt.Printf("Invalid input: %t\n", errors.Is(err, steam.ErrInvalidInput))
	var detail *steam.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
	// docs:end

	// Output:
	// Invalid input: true
	// Argument: t; reason: must be finite and greater than 0
	// Error: invalid input t: must be finite and greater than 0
}
