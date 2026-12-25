private package Ricemath_Steam.Select_Texts with SPARK_Mode => On is
   Pt_Range : aliased constant String := "273.15 K <= t <= 2273.15 K";
   Hot_P : aliased constant String := "p <= 50 MPa when t > 1073.15 K";
   Density : aliased constant String := "region 3 needs the density";
   Finite_Reason : aliased constant String := "must be finite";
   H_Name : aliased constant String := "h";
   S_Name : aliased constant String := "s";
   X_Name : aliased constant String := "x";
   Wet_P_Range : aliased constant String :=
     "saturation pressure at 273.15 K <= p <= saturation pressure at 623.15 K";
   Dome : aliased constant String := "between saturated liquid and vapor";
   X_Range : aliased constant String := "0 <= x <= 1";
   Two_Phase : aliased constant String := "two-phase";
   Region_Three : aliased constant String := "region 3";
   Inverse_T_Range : aliased constant String :=
     "273.15 K <= t <= 1073.15 K";
   Thermal_Reason : aliased constant String :=
     "thermal coefficients require region 1 or 2";
end Ricemath_Steam.Select_Texts;
