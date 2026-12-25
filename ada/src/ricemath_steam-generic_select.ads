with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Core;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Select
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Generic_Core (Real);
   type Region is (One, Two, Three, Five);
   --  One: liquid; Two: vapor; Three: dense fluid; Five: hot steam.
   type Region_Result (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Region;
         when False => Failure : Errors.Error;
      end case;
   end record;
   function Region_Of (P, T : Real) return Region_Result;
   --  Compare p (MPa) with saturation and B23 at T (K); liquid wins ties.
   --  Below 1073.15 K choose One, Two or Three; otherwise Five.
   --  Invalid_Input checks p then t for nonfinite/nonpositive inputs.
   --  Out_Of_Range: p > 100, T outside 273.15 .. 2273.15, or
   --  p > 50 when T > 1073.15. Bounds round to Real; comparisons use f64.
   function State_Pt (P, T : Real) return Core.Values.State_Result;
   --  Evaluate the selected Gibbs equation at P (MPa), T (K).
   --  State units: Core.Values. Errors: Region_Of errors, Out_Of_Range
   --  on p in region Three, and No_Value for nonfinite rounded output.
   function State_Ph (P, H : Real) return Core.Values.State_Result;
   --  State from P (MPa) and enthalpy H (kJ/kg) in regions 1 and 2.
   --  Bisects in Long_Float to adjacent temperatures (lower end) inside
   --  0 < p <= 100, 273.15 .. 1073.15 K; no region 3, no two-phase state.
   --  Invalid_Input checks p then h (nonfinite). Out_Of_Range names p above
   --  100 or h outside the supported regions. No_Value on a nonfinite field.
   function State_Ps (P, S : Real) return Core.Values.State_Result;
   --  As State_Ph from entropy S (kJ/(kg K)); the input name is s.
   type Thermal_Values is array (1 .. 3) of Real;
   --  Isobaric expansion (1/K), isothermal compressibility (1/MPa) and
   --  Joule-Thomson coefficient (K/MPa), in order.
   type Thermal_Result (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Thermal_Values;
         when False => Failure : Errors.Error;
      end case;
   end record;
   function Thermal_Coefficients_Pt (P, T : Real) return Thermal_Result;
   --  Coefficients at P (MPa), T (K) in region 1 or 2 (Gibbs derivatives).
   --  Errors: Region_Of errors; Out_Of_Range on p in region 3 and on t in
   --  region 5; No_Value for a nonfinite rounded result.
   function Saturated_Liquid (T : Real) return Core.Values.State_Result;
   --  Region One at unrounded p_sat(T), T in K; state units: Core.Values.
   --  Invalid_Input on t, Out_Of_Range outside 273.15 .. 623.15 K,
   --  No_Value for nonfinite output.
   function Saturated_Vapor (T : Real) return Core.Values.State_Result;
   --  Region Two at unrounded p_sat(T); units and errors: Saturated_Liquid.
   function Quality_Ph (P, H : Real) return Core.Values.Real_Result;
   --  Vapor mass fraction (h - h_liquid) / (h_vapor - h_liquid) in 0 .. 1.
   --  P in MPa, H in kJ/kg, inside the dome 273.15 .. 623.15 K.
   --  Invalid_Input checks p then h (nonfinite or p <= 0). Out_Of_Range
   --  names p outside the saturation pressures of 273.15 K and 623.15 K,
   --  or h outside the dome (64 f64 ulp tolerance; result clamped).
   function Quality_Ps (P, S : Real) return Core.Values.Real_Result;
   --  As Quality_Ph from entropy S (kJ/(kg K)); the input name is s.
   type Wet_Values is array (1 .. 4) of Real;
   --  Mixture v (m^3/kg), u (kJ/kg), h (kJ/kg), s (kJ/(kg K)), in order.
   type Wet_Result (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Wet_Values;
         when False => Failure : Errors.Error;
      end case;
   end record;
   function Wet_Properties_Px (P, X : Real) return Wet_Result;
   --  Each property is liquid + X (vapor - liquid), computed in Long_Float
   --  and rounded once. Errors: Quality_Ph for p; Invalid_Input on
   --  nonfinite x; Out_Of_Range x unless 0 <= x <= 1; No_Value.
end Ricemath_Steam.Generic_Select;
