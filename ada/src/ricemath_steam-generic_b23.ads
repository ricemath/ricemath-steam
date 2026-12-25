with Ricemath_Steam.Generic_Measured;
with Ricemath_Steam.Generic_State;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_B23
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Values is new Ricemath_Steam.Generic_State (Real);
   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);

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

   function B23_Pressure (T : Uncertain.Measured) return Uncertain.Result;
   --  The same function for a Measured T. Value equals the plain result;
   --  Std_Dev = |d p/dT| * T.Std_Dev. Errors are those of the plain call
   --  and an invalid Std_Dev (Invalid_Input naming std_dev).

   function B23_Temperature (P : Uncertain.Measured) return Uncertain.Result;
   --  The same function for a Measured P; the gradient is
   --  1 / (2 * n3 * sqrt ((P - n5) / n3)) in K/MPa.

   function Pressure (T : Long_Float) return Long_Float;
   --  Unchecked quadratic (MPa) at T (K), for region selection.
   --  Formula: (n3 * T + n2) * T + n1. No input checks or error values.
end Ricemath_Steam.Generic_B23;
