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
   type Real_Array is array (Positive range <>) of Real;
   subtype Array_Length is Positive range 3 .. 4;
   type Array_Result
     (Ok : Boolean := False; Length : Array_Length := 3) is record
      case Ok is
         when True => Value : Real_Array (1 .. Length);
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
   function Saturated_Liquid (T : Real) return Core.Values.State_Result;
   --  Region One at unrounded p_sat(T), T in K; state units: Core.Values.
   --  Invalid_Input on t, Out_Of_Range outside 273.15 .. 623.15 K,
   --  No_Value for nonfinite output.
   function Saturated_Vapor (T : Real) return Core.Values.State_Result;
   --  Region Two at unrounded p_sat(T); units and errors: Saturated_Liquid.
   function State_Ph (P, H : Real) return Core.Values.State_Result;
   --  Bisect h(P,T) = H (kJ/kg), P in MPa; return lower adjacent T.
   --  State units: Core.Values. Invalid_Input checks p then finite h.
   --  Out_Of_Range: p > 100, two-phase/region Three target, or
   --  target outside 273.15 .. 1073.15 K; No_Value for nonfinite output.
   function State_Ps (P, S : Real) return Core.Values.State_Result;
   --  Bisect s(P,T) = S (kJ/(kg K)); units and errors: State_Ph, name s.
   function Thermal_Coefficients_Pt (P, T : Real) return Array_Result;
   --  alpha=(1-tau*g_pitau/g_pi)/T (1/K),
   --  kappa=-(pi*g_pipi/g_pi)/P (1/MPa), mu=1000*v*(T*alpha-1)/cp (K/MPa).
   --  P in MPa, T in K. Region_Of errors; Out_Of_Range names p for Three,
   --  t for Five. No_Value for nonfinite rounded output.
   function Quality_Ph (P, H : Real) return Core.Values.Real_Result;
   --  Clamp (H-h_l)/(h_v-h_l) to [0,1]; P in MPa, H in kJ/kg.
   --  Invalid_Input checks positive finite p then finite h; Out_Of_Range
   --  names p outside p_sat(273.15 .. 623.15 K), h outside the dome.
   --  Real bounds allow 64 f64 eps times the largest endpoint magnitude.
   function Quality_Ps (P, S : Real) return Core.Values.Real_Result;
   --  Clamp (S-s_l)/(s_v-s_l); S in kJ/(kg K). Quality_Ph errors, name s.
   function Wet_Properties_Px (P, X : Real) return Array_Result;
   --  [v,u,h,s] = liquid + X*(vapor-liquid); X=1 returns vapor exactly.
   --  P in MPa, X mass fraction; m^3/kg, kJ/kg, kJ/kg, kJ/(kg K).
   --  Invalid_Input checks positive finite p then finite x. Out_Of_Range
   --  names p outside p_sat(273.15 .. 623.15 K), x outside [0,1].
   --  No_Value for nonfinite output. All methods compute in Long_Float.
end Ricemath_Steam.Generic_Select;
