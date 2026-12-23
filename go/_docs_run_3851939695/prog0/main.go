package main

import (
	"fmt"

	steam "ricemath.com/steam"
)

func main() {
	p, err := steam.B23Pressure(623.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("B23 pressure: %.10g MPa\n", p)
}
