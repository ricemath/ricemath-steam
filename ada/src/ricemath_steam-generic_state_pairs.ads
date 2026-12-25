with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Select;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_State_Pairs
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   --  Native port of src/state_pairs.rs. Units: pressure MPa, temperature
   --  K, v m^3/kg, rho kg/m^3, h kJ/kg, s kJ/(kg K). A two-phase state
   --  has Cp, Cv and W as NaN. Region 3 is not covered.
   package Sel is new Ricemath_Steam.Generic_Select (Real);
   subtype State_Result is Sel.Core.Values.State_Result;

   function State_Px (P, X : Real) return State_Result;
   --  Wet state at pressure P (MPa) and quality X, 0 .. 1.
   function State_Tx (T, X : Real) return State_Result;
   --  Wet state at T (K, 273.15 .. 623.15) and quality X.
   function State_Ts (T, S : Real) return State_Result;
   --  Out_Of_Range "ambiguous" when two pressures have the entropy.
   function State_Tv (T, V : Real) return State_Result;
   function State_Trho (T, Rho : Real) return State_Result;
   function State_Pv (P, V : Real) return State_Result;
   function State_Hs (H, S : Real) return State_Result;

   type Pressures_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            P1 : Real;   --  First pressure, MPa.
            P2 : Real;   --  Second pressure, MPa; used when Two.
            Two : Boolean;
         when False =>
            Failure : Errors.Error;
      end case;
   end record;
   function Pressures_Ts (T, S : Real) return Pressures_Result;
   --  The pressures of the single-phase states with entropy S at T.
end Ricemath_Steam.Generic_State_Pairs;
