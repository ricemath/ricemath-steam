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
   function Saturated_Liquid (T : Real) return Core.Values.State_Result;
   --  Region One at unrounded p_sat(T), T in K; state units: Core.Values.
   --  Invalid_Input on t, Out_Of_Range outside 273.15 .. 623.15 K,
   --  No_Value for nonfinite output.
   function Saturated_Vapor (T : Real) return Core.Values.State_Result;
   --  Region Two at unrounded p_sat(T); units and errors: Saturated_Liquid.
end Ricemath_Steam.Generic_Select;
