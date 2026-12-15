with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Conductivity is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);

   type Coefficients is array (Natural range <>) of Long_Float;

   L0 : constant Coefficients (0 .. 4) :=
     [2.443_221e-3, 1.323_095e-2, 6.770_357e-3, -3.454_586e-3,
      4.096_266e-4];

   subtype Row is Coefficients (0 .. 5);
   L1 : constant array (0 .. 4) of Row :=
     [[1.603_973_57, -0.646_013_523, 0.111_443_906, 0.102_997_357,
       -0.050_412_363_4, 0.006_098_592_58],
      [2.337_718_42, -2.788_437_78, 1.536_161_67, -0.463_045_512,
       0.083_282_701_9, -0.007_192_012_45],
      [2.196_505_29, -4.545_807_85, 3.557_772_44, -1.409_449_78,
       0.275_418_278, -0.020_593_881_6],
      [-1.210_513_78, 1.608_129_89, -0.621_178_141, 0.071_637_322_4,
       0.0, 0.0],
      [-2.720_337_0, 4.575_863_31, -3.183_692_45, 1.116_834_8,
       -0.192_683_05, 0.012_913_842]];

   function Horner (C : Coefficients; X : Long_Float) return Long_Float;
   function Horner (C : Coefficients; X : Long_Float) return Long_Float is
      Acc : Long_Float := 0.0;
   begin
      for K in reverse C'Range loop
         Acc := Acc * X + C (K);
      end loop;
      return Acc;
   end Horner;

   function Background (Rho, T : Long_Float) return Long_Float;
   function Background (Rho, T : Long_Float) return Long_Float is
      Tb   : constant Long_Float := T / 647.096;
      Rinv : constant Long_Float := 647.096 / T;
      Dt   : constant Long_Float := (647.096 - T) / T;
      D    : constant Long_Float := Rho / 322.0;
      Dm   : constant Long_Float := D - 1.0;
      Den  : constant Long_Float := Horner (L0, Rinv);
      Zero : constant Long_Float := Floats.Sqrt (Tb) / Den;
      S    : Long_Float := 0.0;
   begin
      for I in reverse L1'Range loop
         S := S * Dt + Horner (L1 (I), Dm);
      end loop;
      return 1.0e-3 * Zero * Floats.Exp (D * S);
   end Background;

   function Thermal_Conductivity_Background
     (Rho, T : Real) return Values.Real_Result
   is
      Rc : constant Values.Real_Result :=
        Check (Core_Texts.Rho_Name'Access, Core_Texts.Zero_Ok_Reason'Access,
               Core_Texts.Rho_Range'Access, Rho, 0.0, Long_Float'Last, True);
      Tc : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Core_Texts.Cond_T_Range'Access, T, 273.15, 1173.15, False);
   begin
      if not Rc.Ok then
         return Rc;
      end if;
      if not Tc.Ok then
         return Tc;
      end if;
      return Value (Background (Long_Float (Rc.Value), Long_Float (Tc.Value)));
   end Thermal_Conductivity_Background;
end Ricemath_Steam.Generic_Conductivity;
