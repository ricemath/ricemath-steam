with Ricemath_Steam.Generic_Core;
with Ricemath_Steam.Generic_Measured;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Region4
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);
   package Uncertain is new Ricemath_Steam.Generic_Measured (Real);
   function Saturation_Pressure (T : Real) return Core.Values.Real_Result;
   --  p = beta**4 from A beta**2 + B beta + C = 0; MPa at T in K.
   --  Invalid_Input for nonpositive/nonfinite t; Out_Of_Range outside
   --  273.15 .. 647.096 K; No_Value for a nonfinite result.
   function Saturation_Temperature (P : Real) return Core.Values.Real_Result;
   --  Inverse quadratic, T = 2 c / (b + sqrt (b*b - 4*c)); K at P in MPa.
   --  Invalid_Input for nonpositive/nonfinite p; Out_Of_Range outside
   --  0.000611212 .. 22.064 MPa; No_Value for a nonfinite result.
   function Saturation_Pressure_Slope (T : Real)
      return Core.Values.Real_Result;
   --  dp/dT = 4 beta**3 beta'; MPa/K at T in K. Same errors as pressure.
   function Saturation_Temperature_Slope (P : Real)
      return Core.Values.Real_Result;
   --  dT/dp = 1 / (dp/dT); K/MPa at P in MPa. Same errors as temperature.
   function Vaporization_Enthalpy (T : Real) return Core.Values.Real_Result;
   --  h_v - h_l at p_s(T); kJ/kg at T in K. Invalid_Input for bad t,
   --  Out_Of_Range outside 273.15 .. 623.15 K; No_Value for nonfinite output.
   function Saturation_Pressure (T : Uncertain.Measured)
      return Uncertain.Result;
   function Saturation_Temperature (P : Uncertain.Measured)
      return Uncertain.Result;
   --  Measured forms: the Value is the plain result, the gradient is
   --  dp/dT and dT/dp = 1/(dp/dT); errors are those of the plain call.
   function Saturation_Pressure_Slope (T : Uncertain.Measured)
      return Uncertain.Result;
   function Saturation_Temperature_Slope (P : Uncertain.Measured)
      return Uncertain.Result;
   function Vaporization_Enthalpy (T : Uncertain.Measured)
      return Uncertain.Result;
   --  Measured forms of the slope and enthalpy calls: the Value is the plain
   --  result; the gradient is the central difference of the plain formula.
   function Pressure (T : Long_Float) return Long_Float;
   --  Unchecked pressure in MPa at T in K, for other region packages.
end Ricemath_Steam.Generic_Region4;
