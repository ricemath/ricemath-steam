with Ricemath_Steam.Core_Texts;

package body Ricemath_Steam.Generic_Region1 is
   use Core;

   Table : constant Term_Table :=
     [
--TABLE--
     ];

   function Gibbs_At (P, T : Long_Float) return Point is
      Pi  : constant Long_Float := P / 16.53;
      Tau : constant Long_Float := 1386.0 / T;
      D   : constant Derivs := Series (Table, 7.1 - Pi, Tau - 1.222);
   begin
      return (Pi => Pi, Tau => Tau, D =>
        (G => D.F, Gp => -D.Fx, Gpp => D.Fxx, Gt => D.Fy, Gtt => D.Fyy,
         Gpt => -D.Fxy));
   end Gibbs_At;

   function Region1 (P, T : Real) return Values.State_Result is
      Pc : constant Values.Real_Result :=
        Check (Core_Texts.P_Name'Access, Core_Texts.Positive_Reason'Access,
               Core_Texts.P_Range'Access, P, 0.0, 100.0, False);
      Tc : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Core_Texts.R1_T_Range'Access, T, 273.15, 623.15, False);
   begin
      if not Pc.Ok then
         return (Ok => False, Failure => Pc.Failure);
      end if;
      if not Tc.Ok then
         return (Ok => False, Failure => Tc.Failure);
      end if;
      declare
         Pv : constant Long_Float := Long_Float (Pc.Value);
         Tv : constant Long_Float := Long_Float (Tc.Value);
      begin
         return From_Gibbs (Pv, Tv, Gibbs_At (Pv, Tv));
      end;
   end Region1;
end Ricemath_Steam.Generic_Region1;
