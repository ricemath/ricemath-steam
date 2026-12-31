with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Errors;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Whole with SPARK_Mode => Off is
   package Sel is new Generic_Select (Real);
   type Phase is (Liquid, Vapor, Supercritical);
   type Optional is record
      Present : Boolean := False;
      Value : Real := 0.0;
   end record;
   type Whole_State is record
      Phase_Of : Phase;
      Region_Of : Sel.Region;
      State : Sel.Core.Values.State;
      Saturation_Temperature, Saturation_Pressure : Optional;
      Difference_To_Saturation, Thermal_Conductivity : Optional;
      Viscosity : Real;
   end record;
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Whole_State;
         when False => Failure : Errors.Error;
      end case;
   end record;
   function Steam_State (P, T : Real) return Result;
   --  MPa and K. Region 3 below 647.096 K requires a density input.
   --  Viscosity limits T to 1173.15 K. Optional fields carry availability.
end Ricemath_Steam.Generic_Whole;
