with Ricemath_Steam.Generic_Measured;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_State_Uncertain
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);
   subtype Measured is Uncertain.Measured;
   subtype Result is Uncertain.Result;
   subtype Vector_Result is Uncertain.Vector_Result;
   --  Same-name forms of the state, quality, wet, thermal-coefficient and
   --  conductivity calls for Measured inputs, in the order of the plain
   --  call. A state gives ten outputs in the order p, t, rho, v, u, h, s,
   --  cp, cv, w (Uncertain.Items (1 .. Count)). Each Value has the bits of
   --  the plain result and an error is the error of the plain call. The
   --  gradient is a five-point central difference of the plain formula in
   --  Long_Float; the inputs are independent. A gradient point outside the
   --  range gives outputs marked unavailable.

   function Region1 (P, T : Measured) return Vector_Result;
   function Region2 (P, T : Measured) return Vector_Result;
   function Region2_Metastable (P, T : Measured) return Vector_Result;
   function Region3 (Rho, T : Measured) return Vector_Result;
   function Region3_Pt (P, T : Measured) return Vector_Result;
   function Region5 (P, T : Measured) return Vector_Result;
   function Region5_Ph (P, H : Measured) return Vector_Result;
   function Region5_Ps (P, S : Measured) return Vector_Result;
   function Region5_Thermal_Coefficients (P, T : Measured)
     return Vector_Result;
   --  Three outputs: alpha, kappa, mu.
   function State_Pt (P, T : Measured) return Vector_Result;
   function Saturated_Liquid (T : Measured) return Vector_Result;
   function Saturated_Vapor (T : Measured) return Vector_Result;
   function Saturated_Liquid_Region3 (T : Measured) return Vector_Result;
   function Saturated_Vapor_Region3 (T : Measured) return Vector_Result;
   function Wet_Properties_Px (P, X : Measured) return Vector_Result;
   --  Four outputs: v, u, h, s.
   function State_Ph (P, H : Measured) return Vector_Result;
   function State_Ps (P, S : Measured) return Vector_Result;
   --  Ten outputs as State_Pt. The plain call bisects T; the gradient
   --  comes from the forward state and the implicit function rule.
   function Thermal_Coefficients_Pt (P, T : Measured) return Vector_Result;
   --  Three outputs: alpha, kappa, mu.
   function Quality_Ph (P, H : Measured) return Result;
   function Quality_Ps (P, S : Measured) return Result;
   function Thermal_Conductivity_Background (Rho, T : Measured)
     return Result;
   function Thermal_Conductivity_Rho_T (Rho, T : Measured) return Result;
end Ricemath_Steam.Generic_State_Uncertain;
