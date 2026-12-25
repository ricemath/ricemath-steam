with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Fluid_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Refractive is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);

   type Coefficients is array (0 .. 7) of Long_Float;
   A : constant Coefficients :=
     [0.244_257_733, 9.746_344_76e-3, -3.732_349_96e-3, 2.686_784_72e-4,
      1.589_205_70e-3, 2.459_342_59e-3, 0.900_704_920, -1.666_262_19e-2];
   L_Uv : constant Long_Float := 0.229_202_0;
   L_Ir : constant Long_Float := 5.432_937;

   function Index (T, Rho, Lam : Long_Float) return Long_Float;
   function Index (T, Rho, Lam : Long_Float) return Long_Float is
      Tb  : constant Long_Float := T / 273.15;
      Rb  : constant Long_Float := Rho / 1000.0;
      Lb  : constant Long_Float := Lam / 0.589;
      L2  : constant Long_Float := Lb * Lb;
      Sum : constant Long_Float :=
        A (0) + A (1) * Rb + A (2) * Tb + A (3) * L2 * Tb + A (4) / L2
        + A (5) / (L2 - L_Uv * L_Uv) + A (6) / (L2 - L_Ir * L_Ir)
        + A (7) * Rb * Rb;
      X   : constant Long_Float := Rb * Sum;
   begin
      return Floats.Sqrt ((1.0 + 2.0 * X) / (1.0 - X));
   end Index;

   function Refractive_Index (T, Rho, Wavelength : Real)
     return Values.Real_Result
   is
      Tk : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Fluid_Texts.Refractive_T_Range'Access, T, 261.15, 773.15,
               False);
      Rk : constant Values.Real_Result :=
        Check (Core_Texts.Rho_Name'Access, Core_Texts.Zero_Ok_Reason'Access,
               Fluid_Texts.Refractive_Rho_Range'Access, Rho, 0.0, 1060.0,
               True);
      Wk : constant Values.Real_Result :=
        Check (Fluid_Texts.Wavelength_Name'Access,
               Core_Texts.Positive_Reason'Access,
               Fluid_Texts.Wavelength_Range'Access, Wavelength, 0.2, 1.1,
               False);
   begin
      if not Tk.Ok then
         return Tk;
      end if;
      if not Rk.Ok then
         return Rk;
      end if;
      if not Wk.Ok then
         return Wk;
      end if;
      return Value (Index (Long_Float (Tk.Value), Long_Float (Rk.Value),
                           Long_Float (Wk.Value)));
   end Refractive_Index;

   Limits : constant Uncertain.Limit_Array :=
     [(Name => Core_Texts.T_Name'Access, Lo => 261.15, Hi => 773.15),
      (Name => Core_Texts.Rho_Name'Access, Lo => 0.0, Hi => 1060.0),
      (Name => Fluid_Texts.Wavelength_Name'Access, Lo => 0.2, Hi => 1.1)];

   function Refractive_Index (T, Rho, Wavelength : Uncertain.Measured)
     return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Refractive_Index
          (Uncertain.To_Real (T.Value), Uncertain.To_Real (Rho.Value),
           Uncertain.To_Real (Wavelength.Value));
      function By_T (X : Long_Float) return Long_Float is
        (Index (X, Rho.Value, Wavelength.Value));
      function By_Rho (X : Long_Float) return Long_Float is
        (Index (T.Value, X, Wavelength.Value));
      function By_Lambda (X : Long_Float) return Long_Float is
        (Index (T.Value, Rho.Value, X));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([T, Rho, Wavelength], Limits, Plain.Value,
         [1 => Uncertain.Derivative (By_T'Access, T.Value),
          2 => Uncertain.Derivative (By_Rho'Access, Rho.Value),
          3 => Uncertain.Derivative (By_Lambda'Access, Wavelength.Value)]);
   end Refractive_Index;
end Ricemath_Steam.Generic_Refractive;
