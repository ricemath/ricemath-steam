with Ricemath_Steam.Errors;
with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Saturation_Texts;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_B23;
package body Ricemath_Steam.Generic_Region3 is
   use Core;
   use Ricemath_Steam.Core_Texts;
   use Ricemath_Steam.Saturation_Texts;
   package Floats is new Generic_Float (Real);
   package Wide is new Generic_Core (Long_Float);
   package R4 is new Generic_Region4 (Long_Float);
   package Boundary is new Generic_B23 (Long_Float);
   N1 : constant Long_Float := 0.106_580_700_285_13e1;
   Gas_R : constant Long_Float := 0.461_526;
   Table : constant Term_Table :=
     [
     (0, 0, -0.157_328_452_902_39e2),
     (0, 1, 0.209_443_969_743_07e2),
     (0, 2, -0.768_677_078_787_16e1),
     (0, 7, 0.261_859_477_879_54e1),
     (0, 10, -0.280_807_811_486_20e1),
     (0, 12, 0.120_533_696_965_17e1),
     (0, 23, -0.845_668_128_125_02e-2),
     (1, 2, -0.126_543_154_777_14e1),
     (1, 6, -0.115_244_078_066_81e1),
     (1, 15, 0.885_210_439_843_18),
     (1, 17, -0.642_077_651_816_07),
     (2, 0, 0.384_934_601_866_71),
     (2, 2, -0.852_147_088_242_06),
     (2, 6, 0.489_722_815_418_77e1),
     (2, 7, -0.305_026_172_569_65e1),
     (2, 22, 0.394_205_368_791_54e-1),
     (2, 26, 0.125_584_084_243_08),
     (3, 0, -0.279_993_296_987_10),
     (3, 2, 0.138_997_995_694_60e1),
     (3, 4, -0.201_899_150_235_70e1),
     (3, 16, -0.821_476_371_739_63e-2),
     (3, 26, -0.475_960_357_349_23),
     (4, 0, 0.439_840_744_735_00e-1),
     (4, 2, -0.444_764_354_287_39),
     (4, 4, 0.905_720_707_197_33),
     (4, 26, 0.705_224_500_879_67),
     (5, 1, 0.107_705_126_263_32),
     (5, 3, -0.329_136_232_589_54),
     (5, 26, -0.508_710_620_411_58),
     (6, 0, -0.221_754_008_730_96e-1),
     (6, 2, 0.942_607_516_650_92e-1),
     (6, 26, 0.164_362_784_479_61),
     (7, 2, -0.135_033_722_413_48e-1),
     (8, 26, -0.148_343_453_524_72e-1),
     (9, 2, 0.579_229_536_280_84e-3),
     (9, 26, 0.323_089_047_037_11e-2),
     (10, 0, 0.809_648_029_962_15e-4),
     (10, 1, -0.165_576_797_950_37e-3),
     (11, 26, -0.449_238_990_618_15e-4)
     ];
   function Failure (Reason : Errors.Text) return Values.State_Result;
   function Failure (Reason : Errors.Text) return Values.State_Result is
     (Ok => False, Failure => Errors.No_Value_Error (Reason));
   function Eval (Rho, T : Long_Float) return Wide.Values.State_Result;
   function Eval (Rho, T : Long_Float) return Wide.Values.State_Result is
      Dlt : constant Long_Float := Rho / 322.0;
      Tau : constant Long_Float := 647.096 / T;
      D : constant Derivs := Series (Table, Dlt, Tau);
      F : constant Long_Float := N1 * Floats.Log (Dlt) + D.F;
      Fd : constant Long_Float := N1 / Dlt + D.Fx;
      Fdd : constant Long_Float := D.Fxx - N1 / (Dlt * Dlt);
      Rt : constant Long_Float := Gas_R * T;
      Tt : constant Long_Float := Tau * Tau;
      B : constant Long_Float := Dlt * Fd - Dlt * Tau * D.Fxy;
      C : constant Long_Float := 2.0 * Dlt * Fd + Dlt * Dlt * Fdd;
      Arg : constant Long_Float := 1000.0 * Rt *
        (C - B * B / (Tt * D.Fyy));
   begin
      if not (Arg >= 0.0) then
         return (Ok => False, Failure =>
           Errors.No_Value_Error (No_Value_Reason'Access));
      end if;
      return (Ok => True, Value =>
        (P => Rho * Rt * (Dlt * Fd) / 1000.0, T => T, Rho => Rho,
         V => 1.0 / Rho, U => Rt * (Tau * D.Fy),
         H => Rt * (Tau * D.Fy + Dlt * Fd),
         S => Gas_R * (Tau * D.Fy - F),
         Cp => Gas_R * (B * B / C - Tt * D.Fyy),
         Cv => -(Gas_R * (Tt * D.Fyy)), W => Floats.Sqrt (Arg)));
   exception
      when Constraint_Error =>
         return (Ok => False, Failure =>
           Errors.No_Value_Error (No_Value_Reason'Access));
   end Eval;
   function Rounded (S : Wide.Values.State_Result) return Values.State_Result;
   function Rounded (S : Wide.Values.State_Result)
      return Values.State_Result
   is
      type Fields is array (1 .. 10) of Values.Real_Result;
      A : Fields;
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      A := [Value (S.Value.P), Value (S.Value.T), Value (S.Value.Rho),
            Value (S.Value.V), Value (S.Value.U), Value (S.Value.H),
            Value (S.Value.S), Value (S.Value.Cp), Value (S.Value.Cv),
            Value (S.Value.W)];
      for V of A loop
         if not V.Ok then
            return (Ok => False, Failure => V.Failure);
         end if;
      end loop;
      return (Ok => True, Value =>
        (A (1).Value, A (2).Value, A (3).Value, A (4).Value, A (5).Value,
         A (6).Value, A (7).Value, A (8).Value, A (9).Value, A (10).Value));
   end Rounded;
   function Region3 (Rho, T : Real) return Values.State_Result is
      Rc : constant Values.Real_Result := Check (Rho_Name'Access,
        Positive_Reason'Access, Saturation_Texts.Rho'Access,
        Rho, 0.0, Long_Float (Real'Last), False);
      Tc : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, T3'Access, T, 623.15, 863.15, False);
   begin
      if not Rc.Ok then
         return (Ok => False, Failure => Rc.Failure);
      elsif not Tc.Ok then
         return (Ok => False, Failure => Tc.Failure);
      end if;
      return Rounded (Eval (Long_Float (Rho), Long_Float (T)));
   end Region3;
   function Bisect (Low, High, T, P : Long_Float; Saturated : Boolean)
      return Values.State_Result;
   function Bisect (Low, High, T, P : Long_Float; Saturated : Boolean)
      return Values.State_Result
   is
      Lo : Long_Float := Low;
      Hi : Long_Float := High;
      Mid : Long_Float;
      S : Wide.Values.State_Result;
   begin
      for I in 1 .. 200 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         if Mid <= Lo or Mid >= Hi then
            return Rounded (Eval (Lo, T));
         end if;
         S := Eval (Mid, T);
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         if (if Saturated then S.Value.P - P < 0.0 else S.Value.P < P) then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Failure
        (if Saturated then Root'Access else Saturation_Texts.Bisect'Access);
   end Bisect;
   function Region3_Pt (P, T : Real) return Values.State_Result is
      Pc : constant Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P3'Access, P, 0.0, 100.0, False);
      Tc : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, Tp'Access, T, 647.096, 863.15, False);
      Pv : constant Long_Float := Long_Float (P);
      Tv : constant Long_Float := Long_Float (T);
      Lo, Hi : Long_Float := 322.0;
      Up : Boolean;
      S : Wide.Values.State_Result;
   begin
      if not Pc.Ok then
         return (Ok => False, Failure => Pc.Failure);
      elsif not Tc.Ok then
         return (Ok => False, Failure => Tc.Failure);
      end if;
      if Pv < Boundary.Pressure (Tv) then
         return (Ok => False, Failure => Errors.Out_Of_Range_Error
           (P_Name'Access, B23'Access));
      end if;
      S := Eval (Lo, Tv);
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      Up := S.Value.P < Pv;
      for I in 1 .. 40 loop
         if Up then
            Hi := Hi * 1.25;
         else
            Lo := Lo / 1.25;
         end if;
         S := Eval ((if Up then Hi else Lo), Tv);
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         if (if Up then S.Value.P >= Pv else S.Value.P < Pv) then
            return Bisect (Lo, Hi, Tv, Pv, False);
         end if;
         if Up then
            Lo := Hi;
         else
            Hi := Lo;
         end if;
      end loop;
      return Failure (Bracket'Access);
   end Region3_Pt;
   function Saturated (T : Real; Liquid : Boolean) return Values.State_Result;
   function Saturated (T : Real; Liquid : Boolean)
      return Values.State_Result
   is
      Tc : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, Ts'Access, T, 623.15, 647.0, False);
      Tv : constant Long_Float := Long_Float (T);
      P, Lo, Hi : Long_Float;
      S : Wide.Values.State_Result;
   begin
      if not Tc.Ok then
         return (Ok => False, Failure => Tc.Failure);
      end if;
      P := R4.Pressure (Tv);
      Hi := 765.0; Lo := 40.0;
      loop
         if Liquid then
            Lo := Hi - 2.0;
            exit when Lo < 322.0;
         else
            exit when Lo >= 322.0;
            Hi := Lo + 1.0;
         end if;
         S := Eval ((if Liquid then Lo else Hi), Tv);
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         if (if Liquid then S.Value.P - P < 0.0 else S.Value.P - P >= 0.0)
         then
            return Bisect (Lo, Hi, Tv, P, True);
         end if;
         if Liquid then
            Hi := Lo;
         else
            Lo := Hi;
         end if;
      end loop;
      return Failure (Root'Access);
   end Saturated;
   function Saturated_Liquid_Region3 (T : Real) return Values.State_Result is
     (Saturated (T, True));
   function Saturated_Vapor_Region3 (T : Real) return Values.State_Result is
     (Saturated (T, False));
end Ricemath_Steam.Generic_Region3;
