with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Region2 is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);

   Ideal : constant Term_Table :=
     [
--IDEAL--
     ];

   Residual : constant Term_Table :=
     [
--RESIDUAL--
     ];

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

   function Region2 (P, T : Real) return Values.State_Result is
      Pc : constant Values.Real_Result :=
        Check (Core_Texts.P_Name'Access, Core_Texts.Positive_Reason'Access,
               Core_Texts.P_Range'Access, P, 0.0, 100.0, False);
      Tc : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Core_Texts.R2_T_Range'Access, T, 273.15, 1073.15, False);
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
   end Region2;
end Ricemath_Steam.Generic_Region2;
