with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Pairs_Texts;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Float;
package body Ricemath_Steam.Generic_Ionization is
   use Core_Texts;
   use Pairs_Texts;
   package Fl is new Ricemath_Steam.Generic_Float (Real);

   Mw : constant Long_Float := 18.015_268;
   N_Ion : constant Long_Float := 6.0;
   A0 : constant Long_Float := -0.702_132;
   A1 : constant Long_Float := 8681.05;
   A2 : constant Long_Float := -24145.1;
   B0 : constant Long_Float := 0.813_876;
   B1 : constant Long_Float := -51.4471;
   B2 : constant Long_Float := -0.469_920;

   function Check (Name, Range_Text : Errors.Text; X : Real;
                   Lo, Hi : Long_Float) return Real_Result;
   function Check (Name, Range_Text : Errors.Text; X : Real;
                   Lo, Hi : Long_Float) return Real_Result is
   begin
      if not Fl.Is_Finite (X) or else X /= X then
         return (False, Errors.Invalid_Input_Error
           (Name, Not_Finite'Access));
      elsif Long_Float (X) < Lo or else Long_Float (X) > Hi then
         return (False, Errors.Out_Of_Range_Error (Name, Range_Text));
      end if;
      return (True, X);
   end Check;

   function Value_Of (T, Rho : Long_Float) return Real_Result;
   --  Rho in g/cm^3.
   function Value_Of (T, Rho : Long_Float) return Real_Result is
      Z : constant Long_Float := Rho * Fl.Exp
        (A0 + A1 / T + A2 / (T * T) * Fl.Pow (Rho, 2.0 / 3.0));
      Log10 : constant Long_Float := 2.302_585_092_994_045_7;
      Bracket : constant Long_Float := Fl.Log (1.0 + Z) / Log10
        - Z / (Z + 1.0) * Rho * (B0 + B1 / T + B2 * Rho);
      Pkg : constant Long_Float := 0.61415 + 48251.33 / T
        - 67707.93 / (T * T) + 10_102_100.0 / (T * T * T);
      V : constant Long_Float := -2.0 * N_Ion * Bracket + Pkg
        + 2.0 * Fl.Log (Mw / 1000.0) / Log10;
   begin
      if V /= V or else abs V > Long_Float'Last then
         return (False, Errors.No_Value_Error (Ion_No_Value'Access));
      end if;
      return (True, Real (V));
   end Value_Of;

   function Pkw (T, Rho : Real) return Real_Result is
      Ct : constant Real_Result := Check
        (T_Name'Access, Ion_T_Range'Access, T, 273.15, 1273.15);
      Cr : constant Real_Result := Check
        (Rho_Name'Access, Ion_Rho_Range'Access, Rho, 0.0, 1690.0);
   begin
      if not Ct.Ok then
         return Ct;
      elsif not Cr.Ok then
         return Cr;
      end if;
      return Value_Of (Long_Float (T), Long_Float (Rho) / 1000.0);
   end Pkw;

   function Pkw_Pt (P, T : Real) return Real_Result is
      Cp : constant Real_Result := Check
        (P_Name'Access, Ion_P_Range'Access, P,
         Long_Float'Model_Small, 1000.0);
      Ct : constant Real_Result := Check
        (T_Name'Access, Ion_T_Range'Access, T, 273.15, 1273.15);
      S : Sel.Core.Values.State_Result;
   begin
      if not Cp.Ok then
         return Cp;
      elsif not Ct.Ok then
         return Ct;
      end if;
      S := Sel.State_Pt (P, T);
      if not S.Ok then
         return (False, S.Failure);
      end if;
      return Value_Of (Long_Float (T), Long_Float (S.Value.Rho) / 1000.0);
   end Pkw_Pt;

   function Pkw_Saturated_Liquid (T : Real) return Real_Result is
      Ct : constant Real_Result := Check
        (T_Name'Access, Ion_Sat_Range'Access, T, 273.15, 647.096);
      S : Sel.Core.Values.State_Result;
   begin
      if not Ct.Ok then
         return Ct;
      end if;
      S := Sel.Saturated_Liquid (T);
      if not S.Ok then
         return (False, S.Failure);
      end if;
      return Value_Of (Long_Float (T), Long_Float (S.Value.Rho) / 1000.0);
   end Pkw_Saturated_Liquid;

   function Neutral_Ph (P, T : Real) return Real_Result is
      K : constant Real_Result := Pkw_Pt (P, T);
   begin
      if not K.Ok then
         return K;
      end if;
      return (True, Real (Long_Float (K.Value) / 2.0));
   end Neutral_Ph;
end Ricemath_Steam.Generic_Ionization;
