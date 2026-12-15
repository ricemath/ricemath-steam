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
      Low_P : Boolean;
      Le, Vs, Lo, Hi, Mid : Long_Float;
      R : Region;
      Limit : Sat.Core.Values.Real_Result;
      Boundary : B23.Values.Real_Result;
      V : Wide.Values.Real_Result;
      function Property (T : Long_Float; Phase : Region)
        return Wide.Values.Real_Result;
      function Property (T : Long_Float; Phase : Region)
        return Wide.Values.Real_Result
      is
         S : constant Wide.Values.State_Result := Wide_Eval (Pr, T, Phase);
      begin
         return (if S.Ok then (Ok => True,
           Value => (if Entropy then S.Value.S else S.Value.H))
           else (Ok => False, Failure => S.Failure));
      end Property;
   begin
      if not C.Ok then
         return (Ok => False, Failure => C.Failure);
      elsif not Floats.Is_Finite (X) then
         return (Ok => False, Failure =>
           Invalid_Input_Error (Name, Finite_Reason'Access));
      end if;
      Low_P := Pr <= Sat.Pressure (623.15);
      if Low_P then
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
      R := Two;
      if Le >= 273.15 then
         V := Property (Le, One);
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
         V := Property (Vs, Two);
         if not V.Ok then
            return (Ok => False, Failure => V.Failure);
         elsif Y < V.Value then
            return (Ok => False, Failure => Out_Of_Range_Error
              (Name, (if Low_P then Two_Phase'Access else Dense'Access)));
         end if;
         Lo := Vs;
         Hi := 1073.15;
      end if;
      for I in 1 .. 2 loop
         V := Property ((if I = 1 then Lo else Hi), R);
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
         V := Property (Mid, R);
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
   function Rounded (Raw : Wide_Array) return Array_Result;
