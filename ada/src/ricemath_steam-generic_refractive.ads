with Ricemath_Steam.Generic_Core;
with Ricemath_Steam.Generic_Measured;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Refractive
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);

   function Refractive_Index (T, Rho, Wavelength : Real)
     return Core.Values.Real_Result;
   --  Refractive index of water and steam (IAPWS R9-97), dimensionless.
   --  T in K, Rho in kg/m^3, Wavelength in micrometres.
   --  Invalid_Input names t, rho, then wavelength. Out_Of_Range names
   --  t outside 261.15 .. 773.15 K, rho outside 0 .. 1060 kg/m^3, or
   --  wavelength outside 0.2 .. 1.1 um.
   --  No_Value means that the result is not finite in Real.

   function Refractive_Index (T, Rho, Wavelength : Uncertain.Measured)
     return Uncertain.Result;
   --  The same function for Measured T, Rho and Wavelength. Value equals
   --  the plain result; the gradient has one slope for each input.
end Ricemath_Steam.Generic_Refractive;
