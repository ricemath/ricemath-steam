--  Static error texts remain valid after a local generic instance ends.
private package Ricemath_Steam.B23_Texts with SPARK_Mode => On is
   T_Name : aliased constant String := "t";
   P_Name : aliased constant String := "p";
   Invalid_Reason : aliased constant String :=
     "must be finite and greater than 0";
   T_Range : aliased constant String := "623.15 <= t <= 863.15 K";
   P_Range : aliased constant String := "16.5291643 <= p <= 100 MPa";
   No_Value_Reason : aliased constant String :=
     "the result is not a finite value of the type";

end Ricemath_Steam.B23_Texts;
