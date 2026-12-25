with Ricemath_Steam.Generic_Core;
with Ricemath_Steam.Generic_Measured;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Viscosity
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);
   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);
   function Viscosity (Rho, T : Real) return Core.Values.Real_Result;
   --  Industrial IAPWS 2008 dynamic viscosity in Pa s, with mu2 = 1.
   --  mu = 1e-4 * sqrt (T / 647.096) / Horner (H0, 647.096 / T)
   --       * exp (d * s), d = Rho / 322. Rho is in kg/m^3; T is in K.
   --  s is the H1 polynomial in (647.096 - T) / T and d - 1.
   --  The caller selects a physically valid density and temperature pair.
   --  Invalid_Input names rho (nonfinite or negative), then t (nonfinite
   --  or nonpositive). Out_Of_Range names t outside 273.15 .. 1173.15 K.
   --  No_Value: nonfinite result. Compute in Long_Float; round once to Real.
   --  Bounds round to Real.
   function Viscosity (Rho, T : Uncertain.Measured) return Uncertain.Result;
   --  The same function for Measured Rho and T. Value equals the plain
   --  result; the gradient is (d mu / d rho, d mu / d T); errors are those
   --  of the plain call.
end Ricemath_Steam.Generic_Viscosity;
