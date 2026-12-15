with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Conductivity
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function Thermal_Conductivity_Background
     (Rho, T : Real) return Core.Values.Real_Result;
   --  Thermal conductivity of water without the critical enhancement,
   --  in W/(m K): 1e-3 * lambda0 * exp (d * s) (IAPWS 2011 background).
   --  lambda0 = sqrt (T / 647.096) / polynomial in 647.096 / T.
   --  d = Rho / 322; s is a polynomial in (647.096 - T) / T and d - 1.
   --  Units: Rho in kg/m^3, T in K.
   --  Invalid_Input names rho (finite, at least 0), then t (finite, > 0).
   --  Out_Of_Range names t outside 273.15 .. 1173.15 K.
   --  No_Value means that the result is not finite in Real.
end Ricemath_Steam.Generic_Conductivity;
