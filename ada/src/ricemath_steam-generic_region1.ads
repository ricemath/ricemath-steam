with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Region1
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function Region1 (P, T : Real) return Core.Values.State_Result;
   --  State of liquid water in region 1 of IAPWS-IF97.
   --  Formula: g (pi, tau) = sum n (7.1 - pi)**I (tau - 1.222)**J,
   --  pi = P / 16.53, tau = 1386 / T. Units: P in MPa, T in K.
   --  Invalid_Input names p, then t, for nonfinite or nonpositive input.
   --  Out_Of_Range names p above 100 MPa or t outside 273.15 .. 623.15 K.
   --  No_Value means that a result is not finite in Real.

   function Gibbs_At (P, T : Long_Float) return Core.Point;
   --  Reduced variables and Gibbs derivatives, without input checks.
end Ricemath_Steam.Generic_Region1;
