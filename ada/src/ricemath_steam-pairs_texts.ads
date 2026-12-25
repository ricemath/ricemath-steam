--  Static error texts of the state pair, ionization and by-name packages.
private package Ricemath_Steam.Pairs_Texts with SPARK_Mode => On is
   V_Name : aliased constant String := "v";
   Rho_Name : aliased constant String := "rho";
   Solver_Name : aliased constant String := "solver";
   No_Convergence : aliased constant String :=
     "no convergence in 100 steps";
   No_State : aliased constant String :=
     "no state with this value in the supported regions";
   No_Entropy : aliased constant String :=
     "no state with this entropy in the supported regions";
   Ambiguous : aliased constant String :=
     "ambiguous: two or more states have this value";
   Ambiguous_Three : aliased constant String :=
     "ambiguous: three or more states have this entropy";
   Tx_T_Range : aliased constant String := "273.15 K <= t <= 623.15 K";
   V_Range : aliased constant String := "v > 0";
   Rho_Range : aliased constant String := "rho > 0";
   P_Max_Range : aliased constant String := "p <= 100 MPa";
   Ion_T_Range : aliased constant String := "273.15 K <= t <= 1273.15 K";
   Ion_Rho_Range : aliased constant String := "0 <= rho <= 1690 kg/m^3";
   Ion_P_Range : aliased constant String := "0 < p <= 1000 MPa";
   Ion_Sat_Range : aliased constant String := "273.15 K <= t <= 647.096 K";
   Not_Finite : aliased constant String := "not a finite number";
   Ion_No_Value : aliased constant String :=
     "the ionization constant is not a finite number";
   Output_Name : aliased constant String := "output";
   Input1_Name : aliased constant String := "input1";
   Input2_Name : aliased constant String := "input2";
   Input_Name : aliased constant String := "input";
   Pair_Reason : aliased constant String := "pair not supported";
   Names_Reason : aliased constant String :=
     "temperature, pressure, enthalpy, entropy, volume, density, "
     & "internal_energy, cp, cv, speed_of_sound, quality, viscosity, "
     & "thermal_conductivity, surface_tension, prandtl; "
     & "letters T, P, H, S, D, U, Q, C, O, A, V, L, I";
   Wet_Reason : aliased constant String :=
     "defined for one phase only: the state is in the wet region";
   Single_Reason : aliased constant String :=
     "the state is single-phase: no quality";
   No_Quality_Reason : aliased constant String :=
     "quality is not defined for this pair";
end Ricemath_Steam.Pairs_Texts;
