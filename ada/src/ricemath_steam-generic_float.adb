with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Steam.Generic_Float is
   use Interfaces;
   function Bits is new Ada.Unchecked_Conversion
     (Long_Float, Unsigned_64);
   function Wide is new Ada.Unchecked_Conversion
     (Unsigned_64, Long_Float);
   function Narrow is new Ada.Unchecked_Conversion (Unsigned_32, Float);

   function From_F64 (Value : Long_Float) return Real is
      B : constant Unsigned_64 := Bits (Value);
      Sign : constant Unsigned_64 := Shift_Right (B, 32) and 16#8000_0000#;
      Exponent : constant Unsigned_64 := Shift_Right (B, 52) and 16#7FF#;
      Fraction : constant Unsigned_64 := B and 16#000F_FFFF_FFFF_FFFF#;
      Magnitude, Retained, Remainder, Halfway : Unsigned_64;
      Discard : Natural;
   begin
      if Mantissa_Digits = 53 then
         return Real (Value);
      end if;
      pragma Assert (Mantissa_Digits = 24);
      if Exponent = 16#7FF# then
         Magnitude := 16#7F80_0000#;
         if Fraction /= 0 then
            Magnitude := Magnitude or Shift_Right (Fraction, 29)
              or 16#0040_0000#;
         end if;
      elsif Exponent >= 1151 then
         Magnitude := 16#7F80_0000#;
      elsif Exponent < 873 then
         Magnitude := 0;
      else
         if Exponent >= 897 then
            Discard := 29;
            Magnitude := Shift_Left (Exponent - 897, 23);
         else
            Discard := Natural (926 - Exponent);
            Magnitude := 0;
         end if;
         Retained := Shift_Right (Shift_Left (1, 52) or Fraction, Discard);
         Remainder := (Shift_Left (1, 52) or Fraction)
           and (Shift_Left (1, Discard) - 1);
         Halfway := Shift_Left (1, Discard - 1);
         if Remainder > Halfway
           or else (Remainder = Halfway and then (Retained and 1) /= 0)
         then
            Retained := Retained + 1;
         end if;
         Magnitude := Magnitude + Retained;
      end if;
      return Real (Narrow (Unsigned_32 (Sign or Magnitude)));
   end From_F64;

   function To_F64 (Value : Real) return Long_Float is
   begin
      return Long_Float (Value);
   end To_F64;

   function Is_Finite (Value : Real) return Boolean is
      B : constant Unsigned_64 := Bits (To_F64 (Value));
   begin
      return (B and 16#7FF0_0000_0000_0000#) /= 16#7FF0_0000_0000_0000#;
   end Is_Finite;
end Ricemath_Steam.Generic_Float;
