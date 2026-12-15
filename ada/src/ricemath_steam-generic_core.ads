with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_State;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Core
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Values is new Ricemath_Steam.Generic_State (Real);

   type Term is record
      I, J : Integer;
      N    : Long_Float;
   end record;
   --  One term n * x**i * y**j of a Gibbs sum (sorted by i).

   type Term_Table is array (Positive range <>) of Term;

   type Derivs is record
      F, Fx, Fxx, Fy, Fyy, Fxy : Long_Float;
   end record;

   type Gibbs is record
      G, Gp, Gpp, Gt, Gtt, Gpt : Long_Float;
   end record;
   --  g, g_pi, g_pipi, g_tau, g_tautau, g_pitau.

   type Point is record
      Pi, Tau : Long_Float;
      D       : Gibbs;
   end record;

   type Sums_Result is record
      S0, S1, S2 : Long_Float;
   end record;

   function Check
     (Name, Reason, Range_Text : Errors.Text; X : Real;
      Lo, Hi : Long_Float; Zero_Ok : Boolean) return Values.Real_Result;
   --  Invalid_Input for nonfinite or out-of-sign X, then Out_Of_Range
   --  with the bounds rounded to Real, as the Rust check function.

   function Value (X : Long_Float) return Values.Real_Result;
   --  X rounded to Real, or No_Value when the rounded value is not finite.

   function Powi (X : Long_Float; N : Integer) return Long_Float;
   --  Integer power by squaring, as the Rust powi (1 / x**|n| if n < 0).

   function Sums (Terms : Term_Table; Y : Long_Float) return Sums_Result;
   --  Sums of n y**j and its first and second derivatives in y.

   function Series (Table : Term_Table; X, Y : Long_Float) return Derivs;
   --  The sum of n x**i y**j and its partial derivatives.

   function From_Gibbs
     (P, T : Long_Float; Pt : Point) return Values.State_Result;
   --  The state (R = 0.461526 kJ/(kg K)) from the Gibbs derivatives.
   --  No_Value when any field is not finite in Real.
end Ricemath_Steam.Generic_Core;
