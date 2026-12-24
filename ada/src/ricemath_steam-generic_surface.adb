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

   T_Limit : constant Uncertain.Limit_Array :=
     [(Name => Core_Texts.T_Name'Access, Lo => 273.15,
        Hi => Critical_Temperature)];

   function Surface_Tension (T : Uncertain.Measured)
      return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Surface_Tension (Uncertain.To_Real (T.Value));
      Tau   : Long_Float;
      Slope : Uncertain.Gradient := [others => 0.0];
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      Tau := (Critical_Temperature - T.Value)
        / Critical_Temperature;
      if Tau > 0.0 then
         Slope (1) := -0.2358 / Critical_Temperature
           * (1.256 * Floats.Pow (Tau, 0.256) * (1.0 - 0.625 * Tau)
              - 0.625 * Floats.Pow (Tau, 1.256));
      end if;
      return Uncertain.Propagate
        ([T], T_Limit, Plain.Value, Slope);
   end Surface_Tension;
end Ricemath_Steam.Generic_Surface;
