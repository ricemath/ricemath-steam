with Ada.Numerics;
with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Transport_Texts;
package body Ricemath_Steam.Generic_Viscosity is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   type Coefficients is array (Natural range <>) of Long_Float;
   H0 : constant Coefficients := [1.677_52, 2.204_62, 0.636_656_4, -0.241_605];
   subtype Row is Coefficients (0 .. 6);
   H1 : constant array (0 .. 5) of Row :=
     [[5.200_94e-1, 2.225_31e-1, -2.813_78e-1, 1.619_13e-1,
       -3.253_72e-2, 0.0, 0.0],
      [8.508_95e-2, 9.991_15e-1, -9.068_51e-1, 2.573_99e-1, 0.0, 0.0, 0.0],
      [-1.083_74, 1.887_97, -7.724_79e-1, 0.0, 0.0, 0.0, 0.0],
      [-2.895_55e-1, 1.266_13, -4.898_37e-1, 0.0, 6.984_52e-2,
       0.0, -4.356_73e-3],
      [0.0, 0.0, -2.570_40e-1, 0.0, 0.0, 8.721_02e-3, 0.0],
      [0.0, 1.205_73e-1, 0.0, 0.0, 0.0, 0.0, -5.932_64e-4]];
   function Horner (C : Coefficients; X : Long_Float) return Long_Float;
   function Horner (C : Coefficients; X : Long_Float) return Long_Float is
      Acc : Long_Float := 0.0;
   begin
      for K in reverse C'Range loop
         Acc := Acc * X + C (K);
      end loop;
      return Acc;
   end Horner;
   function Evaluate (Rho, T : Long_Float) return Long_Float;
   function Evaluate (Rho, T : Long_Float) return Long_Float is
      Tb : constant Long_Float := T / 647.096;
      Rinv : constant Long_Float := 647.096 / T;
      Dt : constant Long_Float := (647.096 - T) / T;
      D : constant Long_Float := Rho / 322.0;
      Dm : constant Long_Float := D - 1.0;
      Den : constant Long_Float := Horner (H0, Rinv);
      Zero : constant Long_Float := Floats.Sqrt (Tb) / Den;
      S : Long_Float := 0.0;
   begin
      for I in reverse H1'Range loop
         S := S * Dt + Horner (H1 (I), Dm);
      end loop;
      return 1.0e-4 * Zero * Floats.Exp (D * S);
   end Evaluate;
   function Viscosity (Rho, T : Real) return Values.Real_Result is
      Rc : constant Values.Real_Result :=
        Check (Core_Texts.Rho_Name'Access, Core_Texts.Zero_Ok_Reason'Access,
               Transport_Texts.Rho_Range'Access, Rho, 0.0,
               Long_Float (Real'Last), True);
      Tc : Values.Real_Result;
   begin
      if not Rc.Ok then
         return Rc;
      end if;
      Tc := Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
                   Core_Texts.Cond_T_Range'Access, T, 273.15, 1173.15, False);
      if not Tc.Ok then
         return Tc;
      end if;
      return Value (Evaluate (Long_Float (Rho), Long_Float (T)));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return (Ok => False, Failure =>
           Errors.No_Value_Error (Core_Texts.No_Value_Reason'Access));
   end Viscosity;

   Limits : constant Uncertain.Limit_Array :=
     [(Name => Core_Texts.Rho_Name'Access, Lo => 0.0,
       Hi => Long_Float (Real'Last)),
      (Name => Core_Texts.T_Name'Access, Lo => 273.15, Hi => 1173.15)];

   function Viscosity (Rho, T : Uncertain.Measured) return Uncertain.Result is
      Plain : constant Values.Real_Result :=
        Viscosity (Uncertain.To_Real (Rho.Value), Uncertain.To_Real (T.Value));
      function By_Rho (X : Long_Float) return Long_Float is
        (Evaluate (X, T.Value));
      function By_T (X : Long_Float) return Long_Float is
        (Evaluate (Rho.Value, X));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([Rho, T], Limits, Plain.Value,
         [1 => Uncertain.Derivative (By_Rho'Access, Rho.Value),
          2 => Uncertain.Derivative (By_T'Access, T.Value),
          others => 0.0]);
   end Viscosity;
end Ricemath_Steam.Generic_Viscosity;
