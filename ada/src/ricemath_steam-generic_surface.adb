with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Transport_Texts;
package body Ricemath_Steam.Generic_Surface is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   Critical_Temperature : constant Long_Float := 647.096;
   function Surface_Tension (T : Real) return Values.Real_Result is
      Checked : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Transport_Texts.Surface_Range'Access, T, 273.15,
               Critical_Temperature, False);
      Tau, Sigma : Long_Float;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      Tau := (Critical_Temperature - Long_Float (T)) / Critical_Temperature;
      Sigma := 0.0;
      if Tau > 0.0 then
         Sigma := 0.2358 * Floats.Pow (Tau, 1.256) * (1.0 - 0.625 * Tau);
      end if;
      return Value (Sigma);
   end Surface_Tension;
end Ricemath_Steam.Generic_Surface;
