with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Select_Texts;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Region5;
with Ricemath_Steam.Generic_B23;
package body Ricemath_Steam.Generic_Select is
   use Core;
   use Errors;
   use Core_Texts;
   use Select_Texts;
   package Floats is new Generic_Float (Real);
   package R1 is new Generic_Region1 (Real);
   package R2 is new Generic_Region2 (Real);
   package R5 is new Generic_Region5 (Real);
   package Sat is new Generic_Region4 (Long_Float);
   package B23 is new Generic_B23 (Long_Float);
   package Wide is new Generic_Core (Long_Float);
   function Point_At (P, T : Long_Float; R : Region) return Point;
   function Eval (P, T : Long_Float; R : Region)
     return Values.State_Result;
   function Point_At (P, T : Long_Float; R : Region) return Point is
   begin
      case R is
         when One =>
            declare
               X : constant R1.Core.Point := R1.Gibbs_At (P, T);
            begin
               return (X.Pi, X.Tau, (X.D.G, X.D.Gp, X.D.Gpp,
                       X.D.Gt, X.D.Gtt, X.D.Gpt));
            end;
         when Two =>
            declare
               X : constant R2.Core.Point := R2.Gibbs_At (P, T);
            begin
               return (X.Pi, X.Tau, (X.D.G, X.D.Gp, X.D.Gpp,
                       X.D.Gt, X.D.Gtt, X.D.Gpt));
            end;
         when Three | Five =>
            declare
               X : constant R5.Core.Point := R5.Gibbs_At (P, T);
            begin
               return (X.Pi, X.Tau, (X.D.G, X.D.Gp, X.D.Gpp,
                       X.D.Gt, X.D.Gtt, X.D.Gpt));
            end;
      end case;
   end Point_At;
   function Eval (P, T : Long_Float; R : Region)
     return Values.State_Result is (From_Gibbs (P, T, Point_At (P, T, R)));
   function Wide_Eval (P, T : Long_Float; R : Region)
     return Wide.Values.State_Result;
   function Wide_Eval (P, T : Long_Float; R : Region)
     return Wide.Values.State_Result
   is
      X : constant Point := Point_At (P, T, R);
   begin
      return Wide.From_Gibbs (P, T, (X.Pi, X.Tau,
        (X.D.G, X.D.Gp, X.D.Gpp, X.D.Gt, X.D.Gtt, X.D.Gpt)));
   end Wide_Eval;
   function Region_Of (P, T : Real) return Region_Result is
      C : Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P_Range'Access, P, 0.0, 100.0, False);
      Pr : constant Long_Float := Long_Float (P);
      K : constant Long_Float := Long_Float (T);
      R : Region;
   begin
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      C := Check (T_Name'Access, Positive_Reason'Access, Pt_Range'Access,
                  T, 273.15, 2273.15, False);
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      end if;
      if K > 1073.15 and Pr > 50.0 then
         return (Ok => False, Failure =>
           Out_Of_Range_Error (P_Name'Access, Hot_P'Access));
      end if;
      R := (if K <= 623.15 then
              (if Pr >= Sat.Pressure (K) then One else Two)
            elsif K <= 863.15 and then Pr >= B23.Pressure (K) then Three
            elsif K < 1073.15 then Two else Five);
      return (Ok => True, Value => R);
   end Region_Of;
   function State_Pt (P, T : Real) return Values.State_Result is
      R : constant Region_Result := Region_Of (P, T);
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      elsif R.Value = Three then
         return (Ok => False, Failure =>
           Out_Of_Range_Error (P_Name'Access, Density'Access));
      end if;
      return Eval (Long_Float (P), Long_Float (T), R.Value);
   end State_Pt;
   function Saturated (T : Real; R : Region) return Values.State_Result;
   function Saturated (T : Real; R : Region) return Values.State_Result is
      C : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, R1_T_Range'Access, T, 273.15, 623.15, False);
   begin
      return (if C.Ok then Eval (Sat.Pressure (Long_Float (T)),
        Long_Float (T), R) else (Ok => False, Failure => C.Failure));
   end Saturated;
   function Saturated_Liquid (T : Real) return Values.State_Result is
     (Saturated (T, One));
   function Saturated_Vapor (T : Real) return Values.State_Result is
     (Saturated (T, Two));
   function Property (Pr, T : Long_Float; Phase : Region; Entropy : Boolean)
     return Wide.Values.Real_Result;
   function Property (Pr, T : Long_Float; Phase : Region; Entropy : Boolean)
     return Wide.Values.Real_Result
   is
      S : constant Wide.Values.State_Result := Wide_Eval (Pr, T, Phase);
   begin
      return (if S.Ok then (Ok => True,
        Value => (if Entropy then S.Value.S else S.Value.H))
        else (Ok => False, Failure => S.Failure));
   end Property;
   function Limits (Pr : Long_Float; Le, Vs : out Long_Float)
     return Wide.Values.Real_Result;
   function Limits (Pr : Long_Float; Le, Vs : out Long_Float)
     return Wide.Values.Real_Result
   is
      Limit : Sat.Core.Values.Real_Result;
      Boundary : B23.Values.Real_Result;
   begin
      if Pr <= Sat.Pressure (623.15) then
         if Pr < Sat.Pressure (273.15) then
            Le := 0.0;
            Vs := 273.15;
         else
            Limit := Sat.Saturation_Temperature (Pr);
            if not Limit.Ok then
               return (Ok => False, Failure => Limit.Failure);
            end if;
            Le := Limit.Value;
            Vs := Le;
         end if;
      else
         Boundary := B23.B23_Temperature (Pr);
         if not Boundary.Ok then
            return (Ok => False, Failure => Boundary.Failure);
         end if;
         Le := 623.15;
         Vs := Boundary.Value;
      end if;
      return (Ok => True, Value => 0.0);
   end Limits;
   function Inverse (P, X : Real; Entropy : Boolean)
     return Values.State_Result;
   function Inverse (P, X : Real; Entropy : Boolean)
     return Values.State_Result
   is
      C : constant Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P_Range'Access, P, 0.0, 100.0, False);
      Name : constant Text := (if Entropy then S_Name'Access
                               else H_Name'Access);
      Pr : constant Long_Float := Long_Float (P);
      Y : constant Long_Float := Long_Float (X);
      Le, Vs, Lo, Hi, Mid : Long_Float;
      R : Region;
      V : Wide.Values.Real_Result;
   begin
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      elsif not Floats.Is_Finite (X) then
         return (Ok => False, Failure =>
           Invalid_Input_Error (Name, Finite_Reason'Access));
      end if;
      V := Limits (Pr, Le, Vs);
      if not V.Ok then
         return (Ok => False, Failure => V.Failure);
      end if;
      R := Two;
      if Le >= 273.15 then
         V := Property (Pr, Le, One, Entropy);
         if not V.Ok then
            return (Ok => False, Failure => V.Failure);
         end if;
         if Y <= V.Value then
            R := One;
         end if;
      end if;
      if R = One then
         Lo := 273.15;
         Hi := Le;
      else
         V := Property (Pr, Vs, Two, Entropy);
         if not V.Ok then
            return (Ok => False, Failure => V.Failure);
         elsif Y < V.Value then
            return (Ok => False, Failure => Out_Of_Range_Error
              (Name, (if Pr <= Sat.Pressure (623.15)
                      then Two_Phase'Access else Dense'Access)));
         end if;
         Lo := Vs;
         Hi := 1073.15;
      end if;
      for I in 1 .. 2 loop
         V := Property (Pr, (if I = 1 then Lo else Hi), R, Entropy);
         if not V.Ok then
            return (Ok => False, Failure => V.Failure);
         elsif (I = 1 and Y < V.Value) or (I = 2 and Y > V.Value) then
            return (Ok => False, Failure =>
              Out_Of_Range_Error (Name, R2_T_Range'Access));
         end if;
      end loop;
      for I in 1 .. 200 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or Mid >= Hi;
         V := Property (Pr, Mid, R, Entropy);
         if not V.Ok then
            return (Ok => False, Failure => V.Failure);
         elsif V.Value <= Y then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Eval (Pr, Lo, R);
   end Inverse;
   function State_Ph (P, H : Real) return Values.State_Result is
     (Inverse (P, H, False));
   function State_Ps (P, S : Real) return Values.State_Result is
     (Inverse (P, S, True));
   type Wide_Array is array (Positive range <>) of Long_Float;
   function Rounded (Raw : Wide_Array) return Array_Result;
   function Rounded (Raw : Wide_Array) return Array_Result is
      R : Real_Array (Raw'Range);
      V : Values.Real_Result;
   begin
      for I in Raw'Range loop
         V := Value (Raw (I));
         if not V.Ok then
            return (Ok => False, Length => Raw'Length, Failure => V.Failure);
         end if;
         R (I) := V.Value;
      end loop;
      return (Ok => True, Length => R'Length, Value => R);
   end Rounded;
   function Thermal_Coefficients_Pt (P, T : Real) return Array_Result is
      R : constant Region_Result := Region_Of (P, T);
      X : Point;
      Pr : constant Long_Float := Long_Float (P);
      K : constant Long_Float := Long_Float (T);
      Alpha, Kappa, V, Cp, Mu : Long_Float;
   begin
      if not R.Ok then
         return (Ok => False, Length => 3, Failure => R.Failure);
      elsif R.Value = Three or R.Value = Five then
         return (Ok => False, Length => 3, Failure => Out_Of_Range_Error
           ((if R.Value = Three then P_Name'Access else T_Name'Access),
            (if R.Value = Three then Density'Access else Thermal'Access)));
      end if;
      X := Point_At (Pr, K, R.Value);
      Alpha := (1.0 - X.Tau * X.D.Gpt / X.D.Gp) / K;
      Kappa := -(X.Pi * X.D.Gpp / X.D.Gp) / Pr;
      V := (0.461_526 * K) * (X.Pi * X.D.Gp) / (Pr * 1000.0);
      Cp := -(0.461_526 * ((X.Tau * X.Tau) * X.D.Gtt));
      Mu := 1000.0 * V * (K * Alpha - 1.0) / Cp;
      return Rounded ([Alpha, Kappa, Mu]);
   end Thermal_Coefficients_Pt;
   function Wet_Pressure (P : Real) return Values.Real_Result;
   function Wet_Pressure (P : Real) return Values.Real_Result is
     (Check (P_Name'Access, Positive_Reason'Access, Wet_P'Access, P,
       Sat.Pressure (273.15), Sat.Pressure (623.15), False));
   procedure Wet_Phases
     (P : Long_Float; A, B : out Wide.Values.State_Result);
   procedure Wet_Phases
     (P : Long_Float; A, B : out Wide.Values.State_Result)
   is
      Lo : Long_Float := 273.0;
      Hi : Long_Float := 274.0;
      T, Mid : Long_Float;
      C : Sat.Core.Values.Real_Result;
   begin
      if P < 0.000_611_213 then
         for I in 1 .. 50 loop
            Mid := Lo + (Hi - Lo) * 0.5;
            if Sat.Pressure (Mid) < P then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end loop;
         T := Lo + (Hi - Lo) * 0.5;
      else
         C := Sat.Saturation_Temperature (P);
         if not C.Ok then
            A := (Ok => False, Failure => C.Failure);
            B := A;
            return;
         end if;
         T := C.Value;
      end if;
      A := Wide_Eval (P, T, One);
      B := (if A.Ok then Wide_Eval (P, T, Two) else A);
   end Wet_Phases;
   function Quality (P, Y : Real; Entropy : Boolean)
     return Values.Real_Result;
   function Quality (P, Y : Real; Entropy : Boolean)
     return Values.Real_Result
   is
      C : constant Values.Real_Result := Wet_Pressure (P);
      Name : constant Text := (if Entropy then S_Name'Access
                               else H_Name'Access);
      A, B : Wide.Values.State_Result;
      Lo, Hi, Tol : Long_Float;
   begin
      if not C.Ok then
         return C;
      elsif not Floats.Is_Finite (Y) then
         return (Ok => False, Failure =>
           Invalid_Input_Error (Name, Finite_Reason'Access));
      end if;
      Wet_Phases (Long_Float (P), A, B);
      if not A.Ok then
         return (Ok => False, Failure => A.Failure);
      elsif not B.Ok then
         return (Ok => False, Failure => B.Failure);
      end if;
      Lo := (if Entropy then A.Value.S else A.Value.H);
      Hi := (if Entropy then B.Value.S else B.Value.H);
      Tol := 64.0 * 2.0 ** (-52) * Long_Float'Max (abs Lo, abs Hi);
      if Long_Float (Y) < Long_Float (Real (Lo)) - Tol
        or Long_Float (Y) > Long_Float (Real (Hi)) + Tol
      then
         return (Ok => False, Failure => Out_Of_Range_Error
           (Name, Dome'Access));
      end if;
      return Value (Long_Float'Min (1.0, Long_Float'Max
        (0.0, (Long_Float (Y) - Lo) / (Hi - Lo))));
   end Quality;
   function Quality_Ph (P, H : Real) return Values.Real_Result is
     (Quality (P, H, False));
   function Quality_Ps (P, S : Real) return Values.Real_Result is
     (Quality (P, S, True));
   function Wet_Properties_Px (P, X : Real) return Array_Result is
      C : constant Values.Real_Result := Wet_Pressure (P);
      A, B : Wide.Values.State_Result;
      function Mix (Lo, Hi : Long_Float) return Long_Float is
        (if X >= 1.0 then Hi else Lo + Long_Float (X) * (Hi - Lo));
   begin
      if not C.Ok then
         return (Ok => False, Length => 4, Failure => C.Failure);
      elsif not Floats.Is_Finite (X) then
         return (Ok => False, Length => 4, Failure =>
           Invalid_Input_Error (X_Name'Access, Finite_Reason'Access));
      elsif X < 0.0 or X > 1.0 then
         return (Ok => False, Length => 4, Failure =>
           Out_Of_Range_Error (X_Name'Access, X_Range'Access));
      end if;
      Wet_Phases (Long_Float (P), A, B);
      if not A.Ok then
         return (Ok => False, Length => 4, Failure => A.Failure);
      elsif not B.Ok then
         return (Ok => False, Length => 4, Failure => B.Failure);
      end if;
      return Rounded ([Mix (A.Value.V, B.Value.V),
        Mix (A.Value.U, B.Value.U), Mix (A.Value.H, B.Value.H),
        Mix (A.Value.S, B.Value.S)]);
   end Wet_Properties_Px;
end Ricemath_Steam.Generic_Select;
