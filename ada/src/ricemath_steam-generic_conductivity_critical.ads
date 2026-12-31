with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Conductivity_Critical
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function At_Pt (P, T : Real) return Core.Values.Real_Result;
   --  Pressure/temperature composition for bulk and whole-state calls.
   --  Uses the selected IF97 state with the same enhancement as Rho_T;
   --  region five uses only the background. Inputs are MPa and K.
   function Thermal_Conductivity_Rho_T (Rho, T : Real)
     return Core.Values.Real_Result;
   --  Thermal conductivity of water in W/(m K) with the critical
   --  enhancement (IAPWS R15-11) at a given density and temperature in
   --  region 3. Rho in kg/m^3, T in K.
   --  The state comes from the region 3 equation; the result is the
   --  background value plus the critical enhancement lambda2.
   --  Invalid_Input names rho (finite, above 0), then t. Out_Of_Range
   --  names t outside 623.15 .. 863.15 K.
   --  No_Value means that the result is not finite in Real.
end Ricemath_Steam.Generic_Conductivity_Critical;
