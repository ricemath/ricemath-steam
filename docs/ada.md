# Ada library

`ada/` ports the public functions to Ada. Each function package is generic over the float type
`Real` (`Float` or `Long_Float`). A call returns a result record: `Ok` is true and `Value` holds
the answer, or `Ok` is false and `Failure` holds the error.

## Plain calls

```ada
with Ricemath_Steam.Generic_Surface;
...
package Surface is new Ricemath_Steam.Generic_Surface (Long_Float);
R : constant Surface.Core.Values.Real_Result := Surface.Surface_Tension (373.15);
```

`R.Ok` is true and `R.Value` is the surface tension in N/m. Run the tests with
`gprbuild -P ada/tests/ricemath_steam_tests.gpr` and `test_runner`.

## Wet steam: `Quality_Ph`, `Quality_Ps`, `Wet_Properties_Px`

`Generic_Select` has three calls for the saturation dome from 273.15 K to 623.15 K. Pressure `P`
is in MPa. `Quality_Ph (P, H)` takes enthalpy in kJ/kg, and `Quality_Ps (P, S)` takes entropy in
kJ/(kg K). Each returns the vapor mass fraction (0 to 1) as a `Real_Result`.
`Wet_Properties_Px (P, X)` takes the vapor fraction `X` and returns a `Wet_Result` whose
`Value` is `[v, u, h, s]` in m^3/kg, kJ/kg, kJ/kg and kJ/(kg K).

Errors: `Invalid_Input` for a nonfinite value or `P <= 0` (checked `p` first, then `h`, `s` or
`x`); `Out_Of_Range` for `p` outside the saturation pressures of 273.15 K and 623.15 K, for
`h` or `s` outside the dome, and for `x` outside 0 to 1; `No_Value` for a result that is not
finite in `Real`. No call raises an exception.

```ada
package Sel is new Ricemath_Steam.Generic_Select (Long_Float);
W : constant Sel.Wet_Result := Sel.Wet_Properties_Px (1.0, 0.5);
Q : constant Sel.Core.Values.Real_Result := Sel.Quality_Ph (1.0, W.Value (3));
```

With `Long_Float`, `W.Value` is 0.0977380590363968, 1672.16313197364, 1769.90119101004 and
4.36170517362565, and `Q.Value` is 0.5. The tests replay `tests/data/wet_steam.tsv` and
`tests/data/wet_steam_f32.tsv` in `ada/tests/select_tests.adb`.

## Inverse states and thermal coefficients: `State_Ph`, `State_Ps`, `Thermal_Coefficients_Pt`

`State_Ph (P, H)` and `State_Ps (P, S)` return the `State_Result` (same fields as `State_Pt`) for
pressure `P` (MPa) and enthalpy `H` (kJ/kg) or entropy `S` (kJ/(kg K)) in regions 1 and 2. They
bisect to adjacent temperatures and return the lower end. Two-phase states and region 3 give
`Out_Of_Range` with the name `h` or `s`. `Thermal_Coefficients_Pt (P, T)` returns a
`Thermal_Result` whose `Value` is `[alpha, kappa, mu]` in 1/K, 1/MPa and K/MPa, for regions 1 and 2.
Errors are `Invalid_Input` (checked `p` first), `Out_Of_Range` and `No_Value`; no call raises an
exception.

```ada
A : constant Sel.Core.Values.State_Result := Sel.State_Pt (3.0, 300.0);
B : constant Sel.Core.Values.State_Result := Sel.State_Ph (3.0, A.Value.H);
C : constant Sel.Thermal_Result := Sel.Thermal_Coefficients_Pt (0.1, 300.0);
```

`B.Value.T` equals 300.0 to 1.0E-9, and `C.Value (1)` is 0.00027437381560123847 (alpha). The tests
replay `tests/data/state_ph.tsv`, `tests/data/state_ph_f32.tsv`, `tests/data/thermal_coefficients.tsv`
and `tests/data/thermal_coefficients_f32.tsv` in `ada/tests/select_tests.adb`.

## Inputs with an uncertainty

Give each input as one `Ricemath_Steam.Measured` (`Value`, `Std_Dev`), in the order of the plain
function. The plain call and the uncertain call side by side:

```ada
R  : constant Surface.Core.Values.Real_Result := Surface.Surface_Tension (373.15);
U  : constant Surface.Uncertain.Result :=
  Surface.Surface_Tension ((Value => 373.15, Std_Dev => 0.5));
```

`U.Item` holds the `Value` (the same bits as `R.Value`), the `Std_Dev` of the result, the
gradient (`Slope (U.Item, 1)`) and a note. A `Std_Dev` of 0 is an exact input. A `Std_Dev` that is
negative, infinite or not a number gives an error that names `std_dev`.

How to read the note: `Image (U.Item)` is empty when all is normal. It is
`near_limit: t` when the nominal value plus or minus two standard deviations of input `t` leaves
the range; the result is still complete and the call raises nothing. It is `unavailable: <reason>`
when the output has no safe `Std_Dev`; reading `Value` of such an output raises `Constraint_Error`.

Plain calls do not change.

Overloads exist today for `Surface_Tension`, `Saturation_Pressure`, `Saturation_Temperature`, `B23_Pressure` and `B23_Temperature`.

## Release notes

The uncertain overloads for the other functions follow in later releases.
