with Ricemath_Steam.Generic_Select;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Ionization
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   --  Native port of src/ionization.rs (IAPWS R11-24, pKw of water).
   package Sel is new Ricemath_Steam.Generic_Select (Real);
   subtype Real_Result is Sel.Core.Values.Real_Result;

   function Pkw (T, Rho : Real) return Real_Result;
   --  T in K, 273.15 .. 1273.15; Rho in kg/m^3, 0 .. 1690.
   function Pkw_Pt (P, T : Real) return Real_Result;
   --  P in MPa, 0 < P <= 1000; the density comes from State_Pt.
   function Pkw_Saturated_Liquid (T : Real) return Real_Result;
   --  T in K, 273.15 .. 647.096.
   function Neutral_Ph (P, T : Real) return Real_Result;
   --  Pkw_Pt / 2.
end Ricemath_Steam.Generic_Ionization;
