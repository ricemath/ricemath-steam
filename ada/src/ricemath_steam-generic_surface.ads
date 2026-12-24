with Ricemath_Steam.Generic_Core;
with Ricemath_Steam.Generic_Measured;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Surface
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);
   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);
   function Surface_Tension (T : Real) return Core.Values.Real_Result;
   --  Water-vapor surface tension in N/m, with T in K (IAPWS R1-76).
   --  sigma = 0.2358 * tau**1.256 * (1 - 0.625 * tau),
   --  tau = (647.096 - T) / 647.096. Return positive zero if tau <= 0.
   --  Invalid_Input names t for nonfinite or nonpositive T.
   --  Out_Of_Range names t outside 273.15 .. 647.096 K, rounded to Real.
   --  No_Value: nonfinite result. Compute in Long_Float; round once to Real.
   function Surface_Tension (T : Uncertain.Measured)
      return Uncertain.Result;
   --  The same function for a Measured T. Value equals the plain result;
   --  Std_Dev = |d sigma/dT| * T.Std_Dev. Errors are those of the plain call
   --  and an invalid Std_Dev (Invalid_Input naming std_dev).
end Ricemath_Steam.Generic_Surface;
