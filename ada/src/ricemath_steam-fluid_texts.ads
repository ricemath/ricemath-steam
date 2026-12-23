--  Static error texts of the optical, dielectric and metastable packages.
private package Ricemath_Steam.Fluid_Texts with SPARK_Mode => On is
   Wavelength_Name : aliased constant String := "wavelength";
   Dielectric_T_Range : aliased constant String := "238 <= t <= 873 K";
   Dielectric_Rho_Range : aliased constant String :=
     "0 <= rho <= 1300 kg/m^3";
   Refractive_T_Range : aliased constant String := "-12 <= t <= 500 C";
   Refractive_Rho_Range : aliased constant String :=
     "0 <= rho <= 1060 kg/m^3";
   Wavelength_Range : aliased constant String :=
     "0.2 <= wavelength <= 1.1 um";
   Meta_P_Range : aliased constant String :=
     "0.000611657 MPa <= p <= 10 MPa";
   Meta_T_Range : aliased constant String :=
     "5% equilibrium moisture temperature <= t <= saturation temperature"
     & " at p";
   Rho_Positive_Range : aliased constant String := "rho > 0 kg/m^3";
   Region3_T_Range : aliased constant String :=
     "623.15 K <= t <= 863.15 K";
end Ricemath_Steam.Fluid_Texts;
