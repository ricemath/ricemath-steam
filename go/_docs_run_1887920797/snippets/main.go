package main

import (
	"errors"
	"fmt"
	"math"

	steam "ricemath.com/steam"
)

var (
	_ = errors.Is
	_ = math.Pi
)

func example2() {
p, err := steam.B23Pressure(700.0)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa\n", p)
}

func example3() {
t, err := steam.B23Temperature(25.0)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.6f K\n", t)
}

func example4() {
s, err := steam.Region1(3.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("h = %.6f kJ/kg, rho = %.6f kg/m3\n", s.H, s.Rho)
}

func example5() {
s, err := steam.Region2(1.0, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("h = %.6f kJ/kg, rho = %.6f kg/m3\n", s.H, s.Rho)
}

func example6() {
s, err := steam.Region3(500.0, 650.0)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa, h = %.6f kJ/kg\n", s.P, s.H)
}

func example7() {
s, err := steam.Region3Pt(25.0, 650.0)
if err != nil {
	panic(err)
}
fmt.Printf("rho = %.6f kg/m3, h = %.6f kJ/kg\n", s.Rho, s.H)
}

func example8() {
s, err := steam.Region5(1.0, 1500.0)
if err != nil {
	panic(err)
}
fmt.Printf("h = %.6f kJ/kg, rho = %.6f kg/m3\n", s.H, s.Rho)
}

func example9() {
s, err := steam.Region5Ph(1.0, 5000.0)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.6f K\n", s.T)
}

func example10() {
s, err := steam.Region5Ps(1, 9.5)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.6f K\n", s.T)
}

func example11() {
c, err := steam.Region5ThermalCoefficients(1.0, 1500.0)
if err != nil {
	panic(err)
}
fmt.Printf("alpha = %.6g 1/K, kappa = %.6g 1/MPa, mu = %.6g K/MPa\n", c[0], c[1], c[2])
}

func example12() {
s, err := steam.SaturatedLiquidRegion3(630.0)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa, rho = %.6f kg/m3\n", s.P, s.Rho)
}

func example13() {
s, err := steam.SaturatedVaporRegion3(630.0)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa, rho = %.6f kg/m3\n", s.P, s.Rho)
}

func example14() {
p, err := steam.SaturationPressure(373.15)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa\n", p)
}

func example15() {
t, err := steam.SaturationTemperature(1.0)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.6f K\n", t)
}

func example16() {
d, err := steam.SaturationPressureSlope(373.15)
if err != nil {
	panic(err)
}
fmt.Printf("dp/dt = %.6f MPa/K\n", d)
}

func example17() {
d, err := steam.SaturationTemperatureSlope(1.0)
if err != nil {
	panic(err)
}
fmt.Printf("dt/dp = %.6f K/MPa\n", d)
}

func example18() {
h, err := steam.VaporizationEnthalpy(373.15)
if err != nil {
	panic(err)
}
fmt.Printf("h_fg = %.6f kJ/kg\n", h)
}

func example19() {
r, err := steam.RegionOf(3.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("region = %d\n", int(r))
}

func example20() {
s, err := steam.StatePt(3.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("h = %.6f kJ/kg\n", s.H)
}

func example21() {
s, err := steam.StatePh(3.0, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.6f K\n", s.T)
}

func example22() {
s, err := steam.StatePs(3, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("t = %.6f K\n", s.T)
}

func example23() {
s, err := steam.SaturatedLiquid(373.15)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa, h = %.6f kJ/kg\n", s.P, s.H)
}

func example24() {
s, err := steam.SaturatedVapor(373.15)
if err != nil {
	panic(err)
}
fmt.Printf("p = %.6f MPa, h = %.6f kJ/kg\n", s.P, s.H)
}

func example25() {
c, err := steam.ThermalCoefficientsPt(3.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("alpha = %.6g 1/K, kappa = %.6g 1/MPa, mu = %.6g K/MPa\n", c[0], c[1], c[2])
}

func example26() {
x, err := steam.QualityPh(1.0, 1500.0)
if err != nil {
	panic(err)
}
fmt.Printf("x = %.6f\n", x)
}

func example27() {
x, err := steam.QualityPs(1.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("x = %.6f\n", x)
}

func example28() {
w, err := steam.WetPropertiesPx(1, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("v = %.6g m3/kg, h = %.6f kJ/kg\n", w[0], w[2])
}

func example29() {
sigma, err := steam.SurfaceTension(300.0)
if err != nil {
	panic(err)
}
fmt.Printf("sigma = %.6f N/m\n", sigma)
}

func example30() {
mu, err := steam.Viscosity(1000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("mu = %.9f Pa s\n", mu)
}

func example31() {
k, err := steam.ThermalConductivityBackground(1000.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("k = %.6f W/(m K)\n", k)
}

func main() {
	fmt.Println("=== 2")
	example2()
	fmt.Println("=== 3")
	example3()
	fmt.Println("=== 4")
	example4()
	fmt.Println("=== 5")
	example5()
	fmt.Println("=== 6")
	example6()
	fmt.Println("=== 7")
	example7()
	fmt.Println("=== 8")
	example8()
	fmt.Println("=== 9")
	example9()
	fmt.Println("=== 10")
	example10()
	fmt.Println("=== 11")
	example11()
	fmt.Println("=== 12")
	example12()
	fmt.Println("=== 13")
	example13()
	fmt.Println("=== 14")
	example14()
	fmt.Println("=== 15")
	example15()
	fmt.Println("=== 16")
	example16()
	fmt.Println("=== 17")
	example17()
	fmt.Println("=== 18")
	example18()
	fmt.Println("=== 19")
	example19()
	fmt.Println("=== 20")
	example20()
	fmt.Println("=== 21")
	example21()
	fmt.Println("=== 22")
	example22()
	fmt.Println("=== 23")
	example23()
	fmt.Println("=== 24")
	example24()
	fmt.Println("=== 25")
	example25()
	fmt.Println("=== 26")
	example26()
	fmt.Println("=== 27")
	example27()
	fmt.Println("=== 28")
	example28()
	fmt.Println("=== 29")
	example29()
	fmt.Println("=== 30")
	example30()
	fmt.Println("=== 31")
	example31()
}
