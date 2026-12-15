with Ricemath_Steam.Generic_Core;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Region3
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);
   function Region3 (Rho, T : Real) return Core.Values.State_Result;
   --  phi = n1 log(delta) + sum n delta**I tau**J; delta=rho/322,
   --  tau=647.096/t. IF97 units: rho kg/m^3, t K, p MPa, h/u kJ/kg,
   --  s/cp/cv kJ/(kg K), v m^3/kg, w m/s. Invalid_Input names rho then t;
   --  Out_Of_Range for t outside 623.15 .. 863.15; No_Value if nonfinite.
   function Region3_Pt (P, T : Real) return Core.Values.State_Result;
   --  Invert phi pressure by bracketing and bisection; same state units.
   --  Invalid_Input names p then t. Out_Of_Range for p > 100 MPa,
   --  t outside 647.096 .. 863.15 K, then p < B23(t).
   --  No_Value for failed root search or nonfinite output.
   function Saturated_Liquid_Region3 (T : Real)
      return Core.Values.State_Result;
   --  First liquid root of p(rho,t)=ps(t), scan down from 765 kg/m^3.
   --  Same units. Invalid_Input for bad t; Out_Of_Range outside
   --  623.15 .. 647.0 K; No_Value for missing root or nonfinite output.
   function Saturated_Vapor_Region3 (T : Real)
      return Core.Values.State_Result;
   --  First vapor root of p(rho,t)=ps(t), scan up from 40 kg/m^3.
   --  Same units and errors as Saturated_Liquid_Region3.
end Ricemath_Steam.Generic_Region3;
