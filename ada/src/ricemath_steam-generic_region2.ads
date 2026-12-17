with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Region2
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function Region2 (P, T : Real) return Core.Values.State_Result;
   --  State of superheated steam in region 2 of IAPWS-IF97.
   --  Formula: g (pi, tau) = ln pi + sum n0 tau**J
   --  + sum n pi**I (tau - 0.5)**J, pi = P, tau = 540 / T.
   --  Units: P in MPa, T in K.
   --  Invalid_Input names p, then t, for nonfinite or nonpositive input.
   --  Out_Of_Range names p above 100 MPa or t outside 273.15 .. 1073.15 K.
   --  No_Value means that a result is not finite in Real.

   function Gibbs_At (P, T : Long_Float) return Core.Point;
   --  Reduced variables and Gibbs derivatives, without input checks.
end Ricemath_Steam.Generic_Region2;
