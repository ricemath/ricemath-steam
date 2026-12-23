with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Fluid_Texts;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region4;

package body Ricemath_Steam.Generic_Region2_Metastable is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   package Wide_R1 is new Ricemath_Steam.Generic_Region1 (Long_Float);
   package Wide_R2 is new Ricemath_Steam.Generic_Region2 (Long_Float);
   package Wide_R4 is new Ricemath_Steam.Generic_Region4 (Long_Float);

   Gas_R : constant Long_Float := 0.461_526;

   Ideal : constant Term_Table :=
     [
      (0, 0, -0.969_372_683_930_49e1),
      (0, 1, 0.100_872_759_700_06e2),
      (0, -5, -0.560_879_112_830_20e-2),
      (0, -4, 0.714_527_380_814_55e-1),
      (0, -3, -0.407_104_982_239_28),
      (0, -2, 0.142_408_191_714_44e1),
      (0, -1, -0.438_395_113_194_50e1),
      (0, 2, -0.284_086_324_607_72),
      (0, 3, 0.212_684_637_533_07e-1)
     ];

   Residual : constant Term_Table :=
     [
      (1, 0, -0.733_622_601_865_06e-2),
      (1, 2, -0.882_238_319_431_46e-1),
      (1, 5, -0.723_345_552_132_45e-1),
      (1, 11, -0.408_131_785_344_55e-2),
      (2, 1, 0.200_978_033_802_07e-2),
      (2, 7, -0.530_459_218_986_42e-1),
      (2, 16, -0.761_904_090_869_70e-2),
      (3, 4, -0.634_980_376_573_13e-2),
      (3, 16, -0.860_430_930_285_88e-1),
      (4, 7, 0.753_215_815_227_70e-2),
      (4, 10, -0.792_383_754_461_39e-2),
      (5, 9, -0.228_881_607_784_47e-3),
      (5, 10, -0.264_565_014_828_10e-2)
     ];

   function Gibbs_At (P, T : Long_Float) return Point;
   function Gibbs_At (P, T : Long_Float) return Point is
      Pi  : constant Long_Float := P;
      Tau : constant Long_Float := 540.0 / T;
      D   : constant Derivs := Series (Residual, Pi, Tau - 0.5);
      I   : constant Sums_Result := Sums (Ideal, Tau);
   begin
      return (Pi => Pi, Tau => Tau, D =>
        (G => Floats.Log (Pi) + I.S0 + D.F,
         Gp => 1.0 / Pi + D.Fx,
         Gpp => D.Fxx - 1.0 / (Pi * Pi),
         Gt => I.S1 + D.Fy,
         Gtt => I.S2 + D.Fyy,
         Gpt => D.Fxy));
   end Gibbs_At;

   function Lower_Bound (P, Ts : Long_Float; Ok : out Boolean)
     return Long_Float;
   --  Temperature at which the enthalpy is 5 % of the way from steam to
   --  liquid at saturation (bisection, 64 steps).
   function Lower_Bound (P, Ts : Long_Float; Ok : out Boolean)
     return Long_Float
   is
      Liquid : constant Wide_R1.Core.Values.State_Result :=
        Wide_R1.Region1 (P, Ts);
      Vapor  : constant Wide_R2.Core.Values.State_Result :=
        Wide_R2.Region2 (P, Ts);
      Lo     : Long_Float := Ts * 0.5;
      Hi     : Long_Float := Ts;
   begin
      Ok := Liquid.Ok and then Vapor.Ok;
      if not Ok then
         return 0.0;
      end if;
      declare
         Hf     : constant Long_Float := Liquid.Value.H;
         Hg     : constant Long_Float := Vapor.Value.H;
         Target : constant Long_Float := Hg - 0.05 * (Hg - Hf);
      begin
         for Step in 1 .. 64 loop
            declare
               Mid : constant Long_Float := Lo + (Hi - Lo) * 0.5;
               Tau : constant Long_Float := 540.0 / Mid;
               I   : constant Sums_Result := Sums (Ideal, Tau);
               D   : constant Derivs := Series (Residual, P, Tau - 0.5);
               H   : constant Long_Float :=
                 Gas_R * Mid * (Tau * (I.S1 + D.Fy));
            begin
               if H < Target then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
      end;
      return Lo + (Hi - Lo) * 0.5;
   end Lower_Bound;

   function Region2_Metastable (P, T : Real) return Values.State_Result is
      Pc : constant Values.Real_Result :=
        Check (Core_Texts.P_Name'Access, Core_Texts.Positive_Reason'Access,
               Fluid_Texts.Meta_P_Range'Access, P, 0.000_611_657, 10.0,
               False);
      Tp : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Core_Texts.Positive_Reason'Access, T, 0.0, Long_Float'Last,
               False);
   begin
      if not Pc.Ok then
         return (Ok => False, Failure => Pc.Failure);
      end if;
      if not Tp.Ok then
         return (Ok => False, Failure => Tp.Failure);
      end if;
      declare
         Pv : constant Long_Float := Long_Float (Pc.Value);
         Tv : constant Long_Float := Long_Float (Tp.Value);
         Ts : constant Wide_R4.Core.Values.Real_Result :=
           Wide_R4.Saturation_Temperature (Pv);
         Ok : Boolean;
      begin
         if not Ts.Ok then
            return (Ok => False, Failure => Ts.Failure);
         end if;
         declare
            Low : constant Long_Float := Lower_Bound (Pv, Ts.Value, Ok);
            Tc  : constant Values.Real_Result :=
              Check (Core_Texts.T_Name'Access,
                     Core_Texts.Positive_Reason'Access,
                     Fluid_Texts.Meta_T_Range'Access, Tp.Value,
                     Low, Ts.Value, False);
         begin
            if not Ok then
               return (Ok => False, Failure => Errors.No_Value_Error
                 (Core_Texts.No_Value_Reason'Access));
            end if;
            if not Tc.Ok then
               return (Ok => False, Failure => Tc.Failure);
            end if;
            return From_Gibbs (Pv, Tv, Gibbs_At (Pv, Tv));
         end;
      end;
   end Region2_Metastable;
end Ricemath_Steam.Generic_Region2_Metastable;
