with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Select_Texts;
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
   package R1 is new Generic_Region1 (Real);
   package R2 is new Generic_Region2 (Real);
   package R5 is new Generic_Region5 (Real);
   package Sat is new Generic_Region4 (Long_Float);
   package B23 is new Generic_B23 (Long_Float);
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
end Ricemath_Steam.Generic_Select;
