package main

import (
	"errors"
	"fmt"
	"math"

	steam "ricemath.com/steam"
)

func main() {
	_, err := steam.SaturationPressure(math.NaN())
	fmt.Printf("Invalid input: %t\n", errors.Is(err, steam.ErrInvalidInput))
	var detail *steam.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
}
