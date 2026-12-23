with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Region2_Metastable
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function Region2_Metastable (P, T : Real) return Core.Values.State_Result;
   --  State of metastable (supersaturated) vapor below the saturation
   --  temperature, from the metastable region 2 Gibbs equation.
   --  Units: P in MPa, T in K.
   --  Invalid_Input names p, then t, for nonfinite or nonpositive input.
   --  Out_Of_Range names p outside 0.000611657 .. 10 MPa, then t outside
   --  the 5 % equilibrium moisture temperature .. saturation temperature
   --  at p.
   --  No_Value means that a result is not finite in Real.
end Ricemath_Steam.Generic_Region2_Metastable;
