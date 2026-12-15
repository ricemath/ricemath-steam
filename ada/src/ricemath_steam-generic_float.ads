with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Float
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   Epsilon : constant Long_Float := 2.0 ** (1 - Mantissa_Digits);

   function From_F64 (Value : Long_Float) return Real is (Real (Value));
   function To_F64 (Value : Real) return Long_Float is (Long_Float (Value));
   --  Compute in Long_Float. Round to Real only at the result boundary.

   function Is_Finite (Value : Real) return Boolean is
     (Value >= Real'First and then Value <= Real'Last);

   package Math is new Ada.Numerics.Generic_Elementary_Functions
     (Long_Float);
   function Sqrt (Value : Long_Float) return Long_Float renames Math.Sqrt;
   function Log (Value : Long_Float) return Long_Float renames Math.Log;
   function Exp (Value : Long_Float) return Long_Float renames Math.Exp;
   function Pow (Value, Power : Long_Float) return Long_Float
     renames Math."**";
   --  Math helpers require arguments in the elementary function's domain.
end Ricemath_Steam.Generic_Float;
