with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Surface
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function Surface_Tension (T : Real) return Core.Values.Real_Result;
   --  Water-vapor surface tension in N/m, with T in K (IAPWS R1-76).
   --  sigma = 0.2358 * tau**1.256 * (1 - 0.625 * tau),
   --  tau = (647.096 - T) / 647.096. Return positive zero if tau <= 0.
   --  Invalid_Input names t for nonfinite or nonpositive T.
   --  Out_Of_Range names t outside 273.15 .. 647.096 K, rounded to Real.
   --  No_Value means the result is not finite in Real.
   --  Compute in Long_Float and round the result once to Real.
end Ricemath_Steam.Generic_Surface;
