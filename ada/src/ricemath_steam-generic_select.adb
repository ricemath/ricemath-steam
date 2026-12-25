with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Select_Texts;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Region5;
with Ricemath_Steam.Generic_B23;
with Ricemath_Steam.Generic_Float;
package body Ricemath_Steam.Generic_Select is
   use Core;
   use Errors;
   use Core_Texts;
   use Select_Texts;
   package R1 is new Generic_Region1 (Real);
   package R2 is new Generic_Region2 (Real);
   package R5 is new Generic_Region5 (Real);
   package Sat is new Generic_Region4 (Long_Float);
   package B23 is new Generic_B23 (Long_Float);
   package Floats is new Generic_Float (Real);
   package Wide is new Generic_Core (Long_Float);
   function Point_At (P, T : Long_Float; R : Region) return Point is
     (case R is when One => R1.Gibbs_At (P, T),
      when Two => R2.Gibbs_At (P, T),
      when Three | Five => R5.Gibbs_At (P, T));
   function Eval (P, T : Long_Float; R : Region)
     return Values.State_Result is (From_Gibbs (P, T, Point_At (P, T, R)));
   function Region_Of (P, T : Real) return Region_Result is
      C : Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P_Range'Access, P, 0.0, 100.0, False);
      Pr : constant Long_Float := Long_Float (P);
      K : constant Long_Float := Long_Float (T);
      R : Region;
   begin
      if not C.Ok then return (False, C.Failure); end if;
      C := Check (T_Name'Access, Positive_Reason'Access, Pt_Range'Access,
                  T, 273.15, 2273.15, False);
      if not C.Ok then return (False, C.Failure); end if;
      if K > 1073.15 and Pr > 50.0 then
         return (False, Out_Of_Range_Error (P_Name'Access, Hot_P'Access));
      end if;
      R := (if K <= 623.15 then
              (if Pr >= Sat.Pressure (K) then One else Two)
            elsif K <= 863.15 and then Pr >= B23.Pressure (K) then Three
            elsif K < 1073.15 then Two else Five);
      return (True, R);
   end Region_Of;
   function State_Pt (P, T : Real) return Values.State_Result is
      R : constant Region_Result := Region_Of (P, T);
   begin
      if not R.Ok then
         return (False, R.Failure);
      elsif R.Value = Three then
         return (False, Out_Of_Range_Error (P_Name'Access, Density'Access));
      end if;
      return Eval (Long_Float (P), Long_Float (T), R.Value);
   end State_Pt;
   function Inverse (P, X : Real; Entropy : Boolean)
     return Values.State_Result;
   function Inverse (P, X : Real; Entropy : Boolean)
     return Values.State_Result
   is
      C : constant Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P_Range'Access, P, 0.0, 100.0, False);
      Name : constant Errors.Text :=
        (if Entropy then S_Name'Access else H_Name'Access);
      Pr : constant Long_Float := Long_Float (P);
      Xv : constant Long_Float := Long_Float (X);
      Low : constant Boolean := Pr <= Sat.Pressure (623.15);
      Liquid_End, Vapor_Start : Long_Float;
      function Prop (T : Long_Float; R : Region) return Long_Float;
      function Prop (T : Long_Float; R : Region) return Long_Float is
         --  A nonfinite Long_Float state cannot occur inside the window;
         --  the final Eval reports No_Value for the rounded result.
         W : constant Wide.Values.State_Result :=
           Wide.From_Gibbs (Pr, T, Point_At (Pr, T, R));
      begin
         return (if not W.Ok then 0.0
                 elsif Entropy then W.Value.S else W.Value.H);
      end Prop;
   begin
      if not C.Ok then return (False, C.Failure); end if;
      if not Floats.Is_Finite (X) then
         return (False, Errors.Invalid_Input_Error
           (Name, Finite_Reason'Access));
      end if;
      if Low then
         if Pr < Sat.Pressure (273.15) then
            Liquid_End := 0.0;
            Vapor_Start := 273.15;
         else
            declare
               S : constant Sat.Core.Values.Real_Result :=
                 Sat.Saturation_Temperature (Pr);
            begin
               if not S.Ok then return (False, S.Failure); end if;
               Liquid_End := S.Value;
               Vapor_Start := S.Value;
            end;
         end if;
      else
         declare
            B : constant B23.Core.Values.Real_Result :=
              B23.B23_Temperature (Pr);
         begin
            if not B.Ok then return (False, B.Failure); end if;
            Liquid_End := 623.15;
            Vapor_Start := B.Value;
         end;
      end if;
      declare
         Lo, Hi : Long_Float;
         Reg : Region;
      begin
         if Liquid_End >= 273.15 and then Xv <= Prop (Liquid_End, One) then
            Lo := 273.15; Hi := Liquid_End; Reg := One;
         elsif Xv >= Prop (Vapor_Start, Two) then
            Lo := Vapor_Start; Hi := 1073.15; Reg := Two;
         else
            return (False, Errors.Out_Of_Range_Error (Name,
              (if Low then Two_Phase'Access else Region_Three'Access)));
         end if;
         if Xv < Prop (Lo, Reg) or else Xv > Prop (Hi, Reg) then
            return (False, Errors.Out_Of_Range_Error (Name,
              Inverse_T_Range'Access));
         end if;
         for K in 1 .. 200 loop
            declare
               Mid : constant Long_Float := Lo + (Hi - Lo) * 0.5;
            begin
               exit when Mid <= Lo or else Mid >= Hi;
               if Prop (Mid, Reg) <= Xv then Lo := Mid; else Hi := Mid; end if;
            end;
         end loop;
         return Eval (Pr, Lo, Reg);
      end;
   end Inverse;
   function State_Ph (P, H : Real) return Values.State_Result is
     (Inverse (P, H, False));
   function State_Ps (P, S : Real) return Values.State_Result is
     (Inverse (P, S, True));
   function Thermal_Coefficients_Pt (P, T : Real) return Thermal_Result is
      R : constant Region_Result := Region_Of (P, T);
   begin
      if not R.Ok then return (False, R.Failure); end if;
      if R.Value = Three then
         return (False, Errors.Out_Of_Range_Error
           (P_Name'Access, Density'Access));
      elsif R.Value = Five then
         return (False, Errors.Out_Of_Range_Error
           (T_Name'Access, Thermal_Reason'Access));
      end if;
      declare
         Pr : constant Long_Float := Long_Float (P);
         K : constant Long_Float := Long_Float (T);
         Pt : constant Point := Point_At (Pr, K, R.Value);
         D : constant Gibbs := Pt.D;
         Alpha : constant Long_Float :=
           (1.0 - Pt.Tau * D.Gpt / D.Gp) / K;
         Kappa : constant Long_Float := -(Pt.Pi * D.Gpp / D.Gp) / Pr;
         V : constant Long_Float :=
           (0.461526 * K) * (Pt.Pi * D.Gp) / (Pr * 1000.0);
         Cp : constant Long_Float :=
           -(0.461526 * ((Pt.Tau * Pt.Tau) * D.Gtt));
         Mu : constant Long_Float := 1000.0 * V * (K * Alpha - 1.0) / Cp;
         Out_Values : Thermal_Values := [others => 0.0];
         Got : constant array (1 .. 3) of Values.Real_Result :=
           [Value (Alpha), Value (Kappa), Value (Mu)];
      begin
         for I in Got'Range loop
            if not Got (I).Ok then return (False, Got (I).Failure); end if;
            Out_Values (I) := Got (I).Value;
         end loop;
         return (True, Out_Values);
      end;
   end Thermal_Coefficients_Pt;
   function Saturated (T : Real; R : Region) return Values.State_Result;
   function Saturated (T : Real; R : Region) return Values.State_Result is
      C : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, R1_T_Range'Access, T, 273.15, 623.15, False);
   begin
      return (if C.Ok then Eval (Sat.Pressure (Long_Float (T)),
        Long_Float (T), R) else (False, C.Failure));
   end Saturated;
   function Saturated_Liquid (T : Real) return Values.State_Result is
     (Saturated (T, One));
   function Saturated_Vapor (T : Real) return Values.State_Result is
     (Saturated (T, Two));
   type Phases (Ok : Boolean := False) is record
      case Ok is
         when True => Liquid, Vapor : Wide.Values.State;
         when False => Failure : Errors.Error;
      end case;
   end record;
   function Wet_Phases (P : Long_Float) return Phases;
   function Wet_Phases (P : Long_Float) return Phases is
      T : Long_Float;
      L, V : Wide.Values.State_Result;
   begin
      if P < 0.000_611_213 then
         declare
            Lo : Long_Float := 273.0;
            Hi : Long_Float := 274.0;
            Mid : Long_Float;
         begin
            for K in 1 .. 50 loop
               Mid := Lo + (Hi - Lo) * 0.5;
               if Sat.Pressure (Mid) < P then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end loop;
            T := Lo + (Hi - Lo) * 0.5;
         end;
      else
         declare
            S : constant Sat.Core.Values.Real_Result :=
              Sat.Saturation_Temperature (P);
         begin
            if not S.Ok then return (False, S.Failure); end if;
            T := S.Value;
         end;
      end if;
      L := Wide.From_Gibbs (P, T, Point_At (P, T, One));
      V := Wide.From_Gibbs (P, T, Point_At (P, T, Two));
      if not L.Ok then return (False, L.Failure); end if;
      if not V.Ok then return (False, V.Failure); end if;
      return (True, L.Value, V.Value);
   end Wet_Phases;
   function Wet_Pressure (P : Real) return Values.Real_Result is
     (Check (P_Name'Access, Positive_Reason'Access, Wet_P_Range'Access, P,
             Sat.Pressure (273.15), Sat.Pressure (623.15), False));
   function Quality (P, Y : Real; Entropy : Boolean)
     return Values.Real_Result;
   function Quality (P, Y : Real; Entropy : Boolean)
     return Values.Real_Result
   is
      C : constant Values.Real_Result := Wet_Pressure (P);
      Name : constant Errors.Text :=
        (if Entropy then S_Name'Access else H_Name'Access);
   begin
      if not C.Ok then return C; end if;
      if not Floats.Is_Finite (Y) then
         return (False, Errors.Invalid_Input_Error
           (Name, Finite_Reason'Access));
      end if;
      declare
         W : constant Phases := Wet_Phases (Long_Float (P));
         Yv : constant Long_Float := Long_Float (Y);
      begin
         if not W.Ok then return (False, W.Failure); end if;
         declare
            Lo : constant Long_Float :=
              (if Entropy then W.Liquid.S else W.Liquid.H);
            Hi : constant Long_Float :=
              (if Entropy then W.Vapor.S else W.Vapor.H);
            Tol : constant Long_Float :=
              64.0 * Floats.Epsilon * Long_Float'Max (abs Lo, abs Hi);
            Q : Long_Float;
         begin
            if Yv < Long_Float (Real (Lo)) - Tol
              or else Yv > Long_Float (Real (Hi)) + Tol
            then
               return (False, Errors.Out_Of_Range_Error
                 (Name, Dome'Access));
            end if;
            Q := (Yv - Lo) / (Hi - Lo);
            return Value (Long_Float'Min (1.0, Long_Float'Max (0.0, Q)));
         end;
      end;
   end Quality;
   function Quality_Ph (P, H : Real) return Values.Real_Result is
     (Quality (P, H, False));
   function Quality_Ps (P, S : Real) return Values.Real_Result is
     (Quality (P, S, True));
   function Wet_Properties_Px (P, X : Real) return Wet_Result is
      C : constant Values.Real_Result := Wet_Pressure (P);
   begin
      if not C.Ok then return (False, C.Failure); end if;
      if not Floats.Is_Finite (X) then
         return (False, Errors.Invalid_Input_Error
           (X_Name'Access, Finite_Reason'Access));
      end if;
      if X < 0.0 or else X > 1.0 then
         return (False, Errors.Out_Of_Range_Error
           (X_Name'Access, X_Range'Access));
      end if;
      declare
         W : constant Phases := Wet_Phases (Long_Float (P));
         Xv : constant Long_Float := Long_Float (X);
         Out_Values : Wet_Values := [others => 0.0];
         function Mix (Lo, Hi : Long_Float) return Values.Real_Result is
           (Value (if Xv >= 1.0 then Hi else Lo + Xv * (Hi - Lo)));
         R : array (1 .. 4) of Values.Real_Result;
      begin
         if not W.Ok then return (False, W.Failure); end if;
         R := [Mix (W.Liquid.V, W.Vapor.V), Mix (W.Liquid.U, W.Vapor.U),
               Mix (W.Liquid.H, W.Vapor.H), Mix (W.Liquid.S, W.Vapor.S)];
         for K in R'Range loop
            if not R (K).Ok then return (False, R (K).Failure); end if;
            Out_Values (K) := R (K).Value;
         end loop;
         return (True, Out_Values);
      end;
   end Wet_Properties_Px;
end Ricemath_Steam.Generic_Select;
