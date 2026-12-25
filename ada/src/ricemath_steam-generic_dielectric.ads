with Ricemath_Steam.Generic_Core;
with Ricemath_Steam.Generic_Measured;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Dielectric
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);

   function Dielectric_Constant (T, Rho : Real)
     return Core.Values.Real_Result;
   --  Static dielectric constant of water and steam (IAPWS R8-97),
   --  dimensionless. T in K, Rho in kg/m^3.
   --  Invalid_Input names t, then rho (t nonfinite or not above 0, rho
   --  nonfinite or below 0). Out_Of_Range names t outside 238 .. 873 K,
   --  then rho outside 0 .. 1300 kg/m^3.
   --  No_Value means that the result is not finite in Real.

   function Dielectric_Constant (T, Rho : Uncertain.Measured)
     return Uncertain.Result;
   --  The same function for Measured T and Rho. Value equals the plain
   --  result; the gradient is (d eps / d T, d eps / d rho).
end Ricemath_Steam.Generic_Dielectric;
