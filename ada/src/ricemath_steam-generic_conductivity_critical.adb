with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Fluid_Texts;
with Ricemath_Steam.Generic_Conductivity;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Generic_Region3;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_Viscosity;

package body Ricemath_Steam.Generic_Conductivity_Critical is
   use Core;
   package Wide_R3 is new Ricemath_Steam.Generic_Region3 (Long_Float);
   package Wide_Mu is new Ricemath_Steam.Generic_Viscosity (Long_Float);
   package Wide_Bg is new Ricemath_Steam.Generic_Conductivity (Long_Float);
   package Wide_Fl is new Ricemath_Steam.Generic_Float (Long_Float);

   R_Release : constant Long_Float := 0.461_518_05;
   Clamp_Max : constant Long_Float := 1.0e13;
   Pi        : constant Long_Float := 3.141_592_653_589_793_238_5;

   type Row is array (0 .. 5) of Long_Float;
   A : constant array (0 .. 4) of Row :=
     [[6.537_868_071_995_16, -5.611_499_549_233_48, 3.396_241_673_613_25,
       -2.274_926_297_308_78, 10.263_185_466_270_9, 1.978_150_503_315_19],
      [6.527_177_592_817_99, -6.308_169_833_875_75, 8.083_792_854_925_95,
       -9.822_405_101_976_03, 12.135_841_379_139_5, -5.543_496_645_712_95],
      [5.355_005_298_961_24, -3.964_156_899_254_46, 8.919_902_089_187_95,
       -12.033_872_950_579, 9.194_948_651_943_02, -2.168_662_744_797_12],
      [1.552_259_599_066_81, 0.464_621_290_821_181, 8.932_373_748_614_79,
       -11.032_196_006_112_6, 6.167_809_999_333_6, -0.965_458_722_086_812],
      [1.119_999_264_199_94, 0.595_748_562_571_649, 9.889_525_650_789_2,
       -10.325_505_114_704, 4.668_612_944_574_14, -0.503_243_546_373_828]];
   Bounds : constant array (0 .. 3) of Long_Float :=
     [0.310_559_006, 0.776_397_516, 1.242_236_025, 1.863_354_037];

   function Zeta_Ref (D : Long_Float) return Long_Float;
   function Zeta_Ref (D : Long_Float) return Long_Float is
      J   : Natural := 0;
      Sum : Long_Float := 0.0;
   begin
      while J < Bounds'Length and then D > Bounds (J) loop
         J := J + 1;
      end loop;
      for K in reverse Row'Range loop
         Sum := Sum * D + A (J) (K);
      end loop;
      return 1.0 / Sum;
   end Zeta_Ref;

   function Z_Of (Y, Kappa, D : Long_Float) return Long_Float;
   function Z_Of (Y, Kappa, D : Long_Float) return Long_Float is
   begin
      if Y < 1.2e-7 then
         return 0.0;
      end if;
      declare
         Inner : constant Long_Float :=
           (1.0 - 1.0 / Kappa) * Wide_Fl.Math.Arctan (Y) + Y / Kappa;
         Cut   : constant Long_Float :=
           1.0 - Wide_Fl.Exp (-1.0 / (1.0 / Y + Y * Y / (3.0 * D * D)));
      begin
         return 2.0 / (Pi * Y) * (Inner - Cut);
      end;
   end Z_Of;

   function Clamp (V : Long_Float) return Long_Float;
   function Clamp (V : Long_Float) return Long_Float is
   begin
      if V >= 0.0 and then V <= Clamp_Max then
         return V;
      end if;
      return Clamp_Max;
   end Clamp;

   function Total (S : Wide_R3.Core.Values.State)
     return Wide_Mu.Core.Values.Real_Result;
   function Total (S : Wide_R3.Core.Values.State)
     return Wide_Mu.Core.Values.Real_Result
   is
      Bg : constant Wide_Bg.Core.Values.Real_Result :=
        Wide_Bg.Thermal_Conductivity_Background (S.Rho, S.T);
      Mu : constant Wide_Mu.Core.Values.Real_Result :=
        Wide_Mu.Viscosity (S.Rho, S.T);
   begin
      if not Bg.Ok then
         return (Ok => False, Failure => Bg.Failure);
      end if;
      if not Mu.Ok then
         return (Ok => False, Failure => Mu.Failure);
      end if;
      declare
         D     : constant Long_Float := S.Rho / 322.0;
         Tb    : constant Long_Float := S.T / 647.096;
         Zeta  : constant Long_Float :=
           Clamp (1.0e6 * S.Cp / (S.Cv * S.W * S.W));
         Cp    : constant Long_Float := Clamp (S.Cp);
         Ps    : constant Long_Float := 22.064 / 322.0;
         Dchi  : constant Long_Float :=
           Long_Float'Max
             (D * (Ps * Zeta - Zeta_Ref (D) * 1.5 / Tb), 0.0);
         Xi    : constant Long_Float :=
           0.13 * Wide_Fl.Pow (Dchi / 0.06, 0.630 / 1.239);
         Z     : constant Long_Float := Z_Of (Xi / 0.40, S.Cp / S.Cv, D);
         Lam2  : constant Long_Float :=
           1.0e-3 * 177.8514 * D * (Cp / R_Release) * Tb
           / (Mu.Value * 1.0e6) * Z;
      begin
         return (Ok => True, Value => Bg.Value + Lam2);
      end;
   end Total;

   function At_Pt (P, T : Real) return Values.Real_Result is
      package Sel is new Generic_Select (Long_Float);
      use type Sel.Region;
      Reg : constant Sel.Region_Result :=
        Sel.Region_Of (Long_Float (P), Long_Float (T));
      St : Wide_R3.Core.Values.State_Result;
   begin
      if not Reg.Ok then
         return (False, Reg.Failure);
      end if;
      if Reg.Value = Sel.Three then
         St := Wide_R3.Region3_Pt (Long_Float (P), Long_Float (T));
      else
         declare
            R : constant Sel.Core.Values.State_Result :=
              Sel.State_Pt (Long_Float (P), Long_Float (T));
         begin
            if not R.Ok then
               return (False, R.Failure);
            end if;
            St := (True, (R.Value.P, R.Value.T, R.Value.Rho, R.Value.V,
                          R.Value.U, R.Value.H, R.Value.S, R.Value.Cp,
                          R.Value.Cv, R.Value.W));
         end;
      end if;
      if not St.Ok then
         return (False, St.Failure);
      end if;
      if Reg.Value = Sel.Five then
         declare
            R : constant Wide_Bg.Core.Values.Real_Result :=
              Wide_Bg.Thermal_Conductivity_Background
                (St.Value.Rho, St.Value.T);
         begin
            if not R.Ok then
               return (False, R.Failure);
            end if;
            return Value (R.Value);
         end;
      end if;
      declare
         R : constant Wide_Mu.Core.Values.Real_Result := Total (St.Value);
      begin
         if not R.Ok then
            return (False, R.Failure);
         end if;
         return Value (R.Value);
      end;
   end At_Pt;

   function Thermal_Conductivity_Rho_T (Rho, T : Real)
     return Values.Real_Result
   is
      Rc : constant Values.Real_Result :=
        Check (Core_Texts.Rho_Name'Access, Core_Texts.Positive_Reason'Access,
               Fluid_Texts.Rho_Positive_Range'Access, Rho, 0.0,
               Long_Float'Last, False);
      Tc : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Fluid_Texts.Region3_T_Range'Access, T, 623.15, 863.15,
               False);
   begin
      if not Rc.Ok then
         return Rc;
      end if;
      if not Tc.Ok then
         return Tc;
      end if;
      declare
         S : constant Wide_R3.Core.Values.State_Result :=
           Wide_R3.Region3 (Long_Float (Rc.Value), Long_Float (Tc.Value));
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         declare
            R : constant Wide_Mu.Core.Values.Real_Result := Total (S.Value);
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            end if;
            return Value (R.Value);
         end;
      end;
   end Thermal_Conductivity_Rho_T;
end Ricemath_Steam.Generic_Conductivity_Critical;
