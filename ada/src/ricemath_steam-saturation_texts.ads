private package Ricemath_Steam.Saturation_Texts with SPARK_Mode => On is
   T4 : aliased constant String := "273.15 K <= t <= 647.096 K";
   P4 : aliased constant String := "0.000611212 MPa <= p <= 22.064 MPa";
   T3 : aliased constant String := "623.15 K <= t <= 863.15 K";
   Tp : aliased constant String := "647.096 K <= t <= 863.15 K";
   Ts : aliased constant String := "623.15 K <= t <= 647.0 K";
   P3 : aliased constant String := "0 < p <= 100 MPa";
   B23 : aliased constant String := "p >= B23(t) in region 3";
   Rho : aliased constant String := "rho > 0 kg/m^3";
   Root : aliased constant String := "no saturation density root found";
   Bracket : aliased constant String := "density root could not be bracketed";
   Bisect : aliased constant String := "density bisection did not converge";
end Ricemath_Steam.Saturation_Texts;
