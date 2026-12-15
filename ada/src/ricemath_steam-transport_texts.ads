--  Static error texts of the surface and viscosity packages.
private package Ricemath_Steam.Transport_Texts with SPARK_Mode => On is
   Surface_Range : aliased constant String := "273.15 <= t <= 647.096 K";
   Rho_Range : aliased constant String := "rho >= 0 kg/m^3";
end Ricemath_Steam.Transport_Texts;
