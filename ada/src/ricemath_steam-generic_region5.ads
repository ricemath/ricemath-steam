with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Core;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Region5
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   package Core is new Ricemath_Steam.Generic_Core (Real);

   function Region5 (P, T : Real) return Core.Values.State_Result;
   --  g = ln pi + sum n0 tau**J + sum n pi**I tau**J.
   --  pi = P (MPa), tau = 1000 / T (K); state units are in Core.Values.
   --  Check p then t: Invalid_Input for nonfinite or nonpositive input;
   --  Out_Of_Range for p > 50 or t outside 1073.15 .. 2273.15 K.
   --  Bounds round to Real. No_Value means a nonfinite output in Real.

   type Coefficients is array (Positive range 1 .. 3) of Real;
   type Coefficients_Result (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Coefficients;
         when False => Failure : Errors.Error;
      end case;
   end record;

   function Region5_Thermal_Coefficients
     (P, T : Real) return Coefficients_Result;
   --  alpha = (1 - tau*g_pitau/g_pi)/T (1/K),
   --  kappa = -(pi*g_pipi/g_pi)/P (1/MPa),
   --  mu = 1000*v*(T*alpha - 1)/cp (K/MPa), in that order.
   --  P is in MPa and T in K. Checks and errors are those of Region5.

   function Region5_Ph (P, H : Real) return Core.Values.State_Result;
   --  Bisect h(P,T) = H (kJ/kg), P in MPa; return the lower adjacent T.
   --  State units are in Core.Values. Check p before h: Invalid_Input for
   --  invalid p or nonfinite h; Out_Of_Range for p > 50 or h outside the
   --  unrounded forward endpoints at 1073.15 and 2273.15 K.
   --  No_Value means nonfinite output or failure to converge.

   function Region5_Ps (P, S : Real) return Core.Values.State_Result;
   --  Bisect s(P,T) = S (kJ/(kg K)), P in MPa; lower adjacent T.
   --  State units, checks and errors follow Region5_Ph, with input name s.

   function Gibbs_At (P, T : Long_Float) return Core.Point;
   --  Reduced variables and Gibbs derivatives, without input checks.
end Ricemath_Steam.Generic_Region5;
