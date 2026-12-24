--  Static error texts of the Gibbs-region and conductivity packages.
private package Ricemath_Steam.Core_Texts with SPARK_Mode => On is
   P_Name : aliased constant String := "p";
   T_Name : aliased constant String := "t";
   Rho_Name : aliased constant String := "rho";
   Positive_Reason : aliased constant String :=
     "must be finite and greater than 0";
   Zero_Ok_Reason : aliased constant String :=
     "must be finite and at least 0";
   No_Value_Reason : aliased constant String :=
     "the result is not a finite value of the type";
   Std_Name : aliased constant String := "std_dev";
   Std_Reason : aliased constant String :=
     "must be finite and at least 0";
   P_Range : aliased constant String := "p <= 100 MPa";
   R1_T_Range : aliased constant String := "273.15 K <= t <= 623.15 K";
   R2_T_Range : aliased constant String := "273.15 K <= t <= 1073.15 K";
   Rho_Range : aliased constant String := "rho >= 0";
   Cond_T_Range : aliased constant String := "273.15 K <= t <= 1173.15 K";
end Ricemath_Steam.Core_Texts;
