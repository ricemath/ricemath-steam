generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Float
  with SPARK_Mode => Off  --  IEEE arithmetic is outside SPARK proof.
is
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   Epsilon : constant Real := 2.0 ** (1 - Mantissa_Digits);
   function From_F64 (Value : Long_Float) return Real;
   function To_F64 (Value : Real) return Long_Float;
   function Is_Finite (Value : Real) return Boolean;
end Ricemath_Steam.Generic_Float;
