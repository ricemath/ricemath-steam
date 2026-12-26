with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_State_Pairs;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_By_Name
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   --  Native port of src/by_name.rs: one call by property name. Values
   --  are IAPWS-IF97 values in the units of State (K, MPa, kJ/kg,
   --  kJ/(kg K), m^3/kg, kg/m^3); viscosity is Pa s, conductivity
   --  W/(m K), surface tension N/m.
   package Pairs is new Ricemath_Steam.Generic_State_Pairs (Real);
   subtype State_Result is Pairs.Sel.Core.Values.State_Result;

   type Property is
     (Temperature, Pressure, Enthalpy, Entropy, Volume, Density,
      Internal_Energy, Cp, Cv, Speed_Of_Sound, Quality, Viscosity,
      Thermal_Conductivity, Surface_Tension, Prandtl_Number);

   type Value_Result (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Long_Float;
         when False => Failure : Errors.Error;
      end case;
   end record;

   function State_From
     (Input1 : Property; Value1 : Real;
      Input2 : Property; Value2 : Real) return State_Result;
   --  Pairs (either order): P-T, P-H, P-S, P-Quality, T-Quality, T-S,
   --  T-Volume, T-Density, P-Volume, H-S. Else Invalid_Input "input".

   function Property_Of
     (Output : Property;
      Input1 : Property; Value1 : Real;
      Input2 : Property; Value2 : Real) return Value_Result;
   --  No_Value: quality of a single-phase state; viscosity, conductivity
   --  and Prandtl number of wet steam.

   function Property_Text
     (Output : String;
      Input1 : String; Value1 : Real;
      Input2 : String; Value2 : Real) return Value_Result;
   --  Names, not case sensitive: temperature, pressure, enthalpy,
   --  entropy, volume, density, internal_energy, cp, cv, speed_of_sound,
   --  quality, viscosity, thermal_conductivity, surface_tension, prandtl;
   --  letters T, P, H, S, D, U, Q, C, O, A, V, L, I. An unknown name is
   --  Invalid_Input named output, input1 or input2.
end Ricemath_Steam.Generic_By_Name;
