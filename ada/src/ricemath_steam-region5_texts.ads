--  Static error texts remain valid for nested generic instances.
private package Ricemath_Steam.Region5_Texts with SPARK_Mode => On is
   P_Range : aliased constant String := "p <= 50 MPa";
   T_Range : aliased constant String := "1073.15 K <= t <= 2273.15 K";
   H_Name : aliased constant String := "h";
   S_Name : aliased constant String := "s";
   Finite_Reason : aliased constant String := "must be finite";
   Root_Reason : aliased constant String :=
     "temperature root did not converge";
end Ricemath_Steam.Region5_Texts;
