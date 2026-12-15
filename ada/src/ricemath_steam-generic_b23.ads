with Ricemath_Steam.Generic_State;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_B23
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Values is new Ricemath_Steam.Generic_State (Real);

   function B23_Pressure (T : Real) return Values.Real_Result;
   --  Pressure (MPa) at T (K): (n3 * T + n2) * T + n1, in Long_Float.
   --  Invalid_Input names t for nonfinite or nonpositive input.
   --  Out_Of_Range names t outside 623.15 .. 863.15 K (bounds in Real).
   --  No_Value means that the rounded result is not finite.

   function B23_Temperature (P : Real) return Values.Real_Result;
   --  Temperature (K) at P (MPa): n4 + sqrt ((P - n5) / n3).
   --  Compute in Long_Float, then round once to Real.
   --  Invalid_Input names p for nonfinite or nonpositive input.
   --  Out_Of_Range names p outside 16.5291643 .. 100 MPa (bounds in Real).
   --  No_Value means that the rounded result is not finite.

   function Pressure (T : Long_Float) return Long_Float;
   --  Unchecked quadratic (MPa) at T (K), for region selection.
   --  Formula: (n3 * T + n2) * T + n1. No input checks or error values.
end Ricemath_Steam.Generic_B23;
