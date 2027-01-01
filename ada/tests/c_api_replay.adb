with Ada.Text_IO;
with Fixture_Reader;
with Interfaces.C;
with Ricemath_Steam.C_API;
with System;

procedure C_API_Replay is
   package C renames Ricemath_Steam.C_API;
   use type C.Code;
   use type C.Count;
   use type C.Real;
   use type C.U64;
   use type C.U32;

   function Id (Name : String) return C.Code is
     (C.Function_Id (Interfaces.C.To_C (Name)));
   function Num (Text : String) return C.Real is (C.Real'Value (Text));
   function Fresh return C.Bulk_Stats is
     ((Size => C.Bulk_Stats'Size / System.Storage_Unit, others => <>));

   procedure Registry;
   procedure Registry is
      N, M : aliased C.Count := 999;
   begin
      --  Given every registry id, when shaped, then it is callable.
      pragma Assert (C.Code'Size = 32 and then C.Real'Size = 64);
      pragma Assert (C.Function_Count > 0);
      for I in 0 .. C.Function_Count - 1 loop
         pragma Assert (C.Function_Shape (I, N'Access, M'Access) = 0);
         pragma Assert (N in 1 .. 3 and then M in 1 .. 10);
      end loop;
      pragma Assert (Id ("ionization_pkw") >= 0);
      pragma Assert (Id ("unknown_function") = -4);
      pragma Assert (C.Function_Shape (-1, N'Access, M'Access) = -1);
      pragma Assert (C.Function_Shape (0, null, M'Access) = -2);
   end Registry;

   procedure Replay_Bulk;
   procedure Replay_Bulk is
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/ionization_reference.tsv");
      T, Rho, Expected, Output : C.Reals (0 .. 199);
      Status : C.Codes (0 .. 199) := [others => -99];
      Inputs : C.Addresses (0 .. 1) := [T'Address, Rho'Address];
      Outputs : constant C.Addresses (0 .. 0) := [0 => Output'Address];
      Lens : C.Counts (0 .. 1) := [others => 200];
      Total, Left, Right : aliased C.Bulk_Stats := Fresh;
      Part : aliased C.Summary;
      N : C.Count := 0;
      Mean, Variance : C.Real := 0.0;
      Limits : C.Reals (0 .. 0) := [0 => 20.0];
      Below, Above : C.Tallies (0 .. 0) := [others => 0];
      Bins : C.Tallies (0 .. 1) := [others => 0];
      Groups : C.Group_Ids (0 .. 199);
      Group_Stats : C.Summaries (0 .. 1);
      Distribution : aliased C.Bulk_Stats := Fresh;
      Low_Count, High_Count : C.U64 := 0;
   begin
      --  Given the oracle grid, when batched, then every result agrees.
      for Row of Data.Rows loop
         if Row.Fields (1) = "grid" then
            T (N) := Num (Row.Fields (2));
            Rho (N) := Num (Row.Fields (3)) * 1000.0;
            Expected (N) := Num (Row.Fields (4));
            Mean := Mean + Expected (N);
            Groups (N) := C.U32 (N mod 2);
            N := N + 1;
         end if;
      end loop;
      pragma Assert (N = 200);
      Mean := Mean / C.Real (N);
      for Value of Expected loop
         Variance := Variance + (Value - Mean) ** 2;
         if Value < Limits (0) then
            Low_Count := Low_Count + 1;
         else
            High_Count := High_Count + 1;
         end if;
      end loop;
      Variance := Variance / C.Real (N - 1);
      pragma Assert (C.Call_Batch
        (Id ("ionization_pkw"), N, Inputs'Address, Lens'Address,
         Outputs'Address, Status'Address) = 0);
      for I in Output'Range loop
         pragma Assert (Status (I) = 0);
         pragma Assert (abs (Output (I) - Expected (I))
                        <= 1.0E-12 * abs Expected (I));
      end loop;
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), N, Inputs'Address, Lens'Address,
         System.Null_Address, Status'Address, Total'Access) = 0);
      pragma Assert (Total.Total.Count = C.U64 (N));
      pragma Assert (Total.Total.Failed = 0);
      pragma Assert (abs (Total.Total.Mean - Mean) <= 1.0E-12 * abs Mean);
      pragma Assert (abs (Total.Total.Variance - Variance)
                     <= 1.0E-12 * Variance);
      pragma Assert (Total.Total.Has_Min = 1 and then Total.Total.Has_Max = 1);
      pragma Assert (Total.Total.Min_Row < C.U64 (N));
      pragma Assert (Total.Total.Max_Row < C.U64 (N));
      pragma Assert (abs (Total.Total.Min - Expected
        (C.Count (Total.Total.Min_Row))) <= 1.0E-12 * abs Total.Total.Min);
      pragma Assert (abs (Total.Total.Max - Expected
        (C.Count (Total.Total.Max_Row))) <= 1.0E-12 * abs Total.Total.Max);
      --  Given two chunks, when merged, then summaries equal one pass.
      Lens := [others => N / 2];
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), N / 2, Inputs'Address, Lens'Address,
         System.Null_Address, Status'Address, Left'Access) = 0);
      Inputs := [T (N / 2)'Address, Rho (N / 2)'Address];
      Right.First_Row := C.U64 (N / 2);
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), N / 2, Inputs'Address, Lens'Address,
         System.Null_Address, Status'Address, Right'Access) = 0);
      Part := Left.Total;
      pragma Assert (C.Summary_Merge (Part'Access, Right.Total'Access) = 0);
      pragma Assert (C.Stats_Merge (Left'Access, Right'Access) = 0);
      pragma Assert (Part.Count = Total.Total.Count);
      pragma Assert (Left.Total.Count = Total.Total.Count);
      pragma Assert (abs (Part.Mean - Total.Total.Mean)
                     <= 128.0 * C.Real (Long_Float'Model_Epsilon) * abs Mean);
      pragma Assert (abs (Left.Total.Variance - Total.Total.Variance)
                     <= 128.0 * C.Real (Long_Float'Model_Epsilon) * Variance);
      pragma Assert (Left.Total.Min_Row = Total.Total.Min_Row);
      pragma Assert (Left.Total.Max_Row = Total.Total.Max_Row);
      --  Given limits, bins and groups, when requested, then counts agree.
      Inputs := [T'Address, Rho'Address];
      Lens := [others => N];
      Distribution.N_Limits := 1;
      Distribution.Limits := Limits'Address;
      Distribution.Below := Below'Address;
      Distribution.At_Or_Above := Above'Address;
      Distribution.Bins := 2;
      Distribution.Low := 0.0;
      Distribution.High := 40.0;
      Distribution.Bin_Counts := Bins'Address;
      Distribution.N_Groups := 2;
      Distribution.Group_Ids := Groups'Address;
      Distribution.N_Group_Ids := N;
      Distribution.Groups := Group_Stats'Address;
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), N, Inputs'Address, Lens'Address,
         System.Null_Address, Status'Address, Distribution'Access) = 0);
      pragma Assert (Below (0) = Low_Count and then Above (0) = High_Count);
      pragma Assert (Group_Stats (0).Count = 100);
      pragma Assert (Group_Stats (1).Count = 100);
      pragma Assert (Bins (0) + Bins (1) + Distribution.Hist_Below
                     + Distribution.Hist_Above = C.U64 (N));
      pragma Assert (C.Stats_Merge (Left'Access, Distribution'Access) = -5);
      pragma Assert (C.Summary_Merge (null, Part'Access) = -2);
   end Replay_Bulk;

   procedure Batch_Edges;
   procedure Batch_Edges is
      T : C.Reals (0 .. 2) := [300.0, 600.0, 0.0];
      Rho : C.Reals (0 .. 0) := [0 => 1000.0];
      Output : C.Reals (0 .. 2) := [others => -99.0];
      Inputs : constant C.Addresses := [T'Address, Rho'Address];
      Outputs : constant C.Addresses := [0 => Output'Address];
      Lens : C.Counts := [C.Count'(3), 1];
      Status : C.Codes (0 .. 2) := [others => -99];
      Stats : aliased C.Bulk_Stats := Fresh;
   begin
      --  Given broadcast and a bad row, when called, then good rows survive.
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), 3, Inputs'Address, Lens'Address,
         Outputs'Address, Status'Address, Stats'Access) = 0);
      pragma Assert (Status (0) = 0 and then Status (1) = 0);
      pragma Assert (Status (2) = 2);
      pragma Assert (Stats.Total.Count = 2 and then Stats.Total.Failed = 1);
      --  Given null statistics, when called, then ordinary outputs agree.
      declare
         First : constant C.Real := Output (0);
      begin
         pragma Assert (C.Call_Batch_Stats
           (Id ("ionization_pkw"), 3, Inputs'Address, Lens'Address,
            Outputs'Address, Status'Address, null) = 0);
         pragma Assert (Output (0) = First);
      end;
      pragma Assert (C.Call_Batch
        (Id ("ionization_pkw"), 3, System.Null_Address, Lens'Address,
         Outputs'Address, Status'Address) = -2);
      --  Given bad setup, when called, then output is untouched.
      Output := [others => -99.0];
      Lens (0) := 2;
      pragma Assert (C.Call_Batch
        (Id ("ionization_pkw"), 3, Inputs'Address, Lens'Address,
         Outputs'Address, Status'Address) = -3);
      for Value of Output loop
         pragma Assert (Value = -99.0);
      end loop;
      pragma Assert (C.Call_Batch
        (-1, 3, Inputs'Address, Lens'Address,
         Outputs'Address, Status'Address) = -1);
      Lens (0) := 3;
      Stats.Size := 0;
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), 3, Inputs'Address, Lens'Address,
         Outputs'Address, Status'Address, Stats'Access) = -5);
      T := [others => 0.0];
      Stats := Fresh;
      pragma Assert (C.Call_Batch_Stats
        (Id ("ionization_pkw"), 3, Inputs'Address, Lens'Address,
         System.Null_Address, Status'Address, Stats'Access) = 0);
      pragma Assert (Stats.Total.Count = 0 and then Stats.Total.Failed = 3);
   end Batch_Edges;

   procedure Replay_Whole_State;
   procedure Replay_Whole_State is
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/state_pairs.tsv");
      Output : aliased C.Whole_State;
      Detail : aliased C.Error_Detail;
      Rows : Natural := 0;
   begin
      --  Given single-phase reference states, when called, then fields agree.
      for Row of Data.Rows loop
         if Row.Fields (1) = "single"
           and then Num (Row.Fields (4)) <= 1173.15
           and then (Row.Fields (2) /= "3"
                     or else Num (Row.Fields (4)) >= 647.096)
         then
            pragma Assert (C.Steam_State
              (Num (Row.Fields (3)), Num (Row.Fields (4)),
               Output'Access, Detail'Access) = 0,
              "whole state row" & Row.Line'Image);
            pragma Assert (Detail.Status = 0 and then Detail.Flags = 0);
            pragma Assert (Output.Region = C.Code'Value (Row.Fields (2)));
            pragma Assert (Output.Phase in 1 .. 3);
            pragma Assert (Output.Properties.P = Num (Row.Fields (3)));
            pragma Assert (Output.Properties.T = Num (Row.Fields (4)));
            pragma Assert (abs (Output.Properties.V - Num (Row.Fields (5)))
                           <= 1.0E-7 * abs Num (Row.Fields (5)));
            pragma Assert (abs (Output.Properties.H - Num (Row.Fields (7)))
                           <= 1.0E-7 * abs Num (Row.Fields (7)));
            pragma Assert (abs (Output.Properties.U - Num (Row.Fields (6)))
                           <= 1.0E-7 * abs Num (Row.Fields (6)));
            pragma Assert (abs (Output.Properties.S - Num (Row.Fields (8)))
                           <= 1.0E-7 * abs Num (Row.Fields (8)));
            pragma Assert (abs (Output.Properties.Rho
                           * Output.Properties.V - 1.0) <= 1.0E-12);
            pragma Assert (Output.Properties.Cp > Output.Properties.Cv);
            pragma Assert (Output.Properties.Cv > 0.0);
            pragma Assert (Output.Properties.W > 0.0);
            pragma Assert (Output.Viscosity > 0.0);
            Rows := Rows + 1;
         end if;
      end loop;
      pragma Assert (Rows > 100);
      pragma Assert (C.Steam_State (0.0, 300.0, Output'Access,
                                   Detail'Access) /= 0);
      pragma Assert (Detail.Status /= 0);
      pragma Assert (Interfaces.C.To_Ada (Detail.Field) = "p");
      pragma Assert (C.Steam_State (1.0, 300.0, Output'Access,
                                   Detail'Access) = 0);
      pragma Assert (Detail.Status = 0);
      pragma Assert (Output.Phase = 1 and then Output.Region = 1);
      pragma Assert (Output.Has_Saturation_Temperature = 1);
      pragma Assert (Output.Has_Saturation_Pressure = 1);
      pragma Assert (Output.Has_Difference_To_Saturation = 1);
      pragma Assert (Output.Has_Thermal_Conductivity = 1);
      pragma Assert (Output.Thermal_Conductivity > 0.0);
      pragma Assert (Output.Difference_To_Saturation =
        Output.Properties.T - Output.Saturation_Temperature);
      pragma Assert (C.Steam_State (30.0, 700.0, Output'Access) = 0);
      pragma Assert (Output.Phase = 3);
      pragma Assert (Output.Has_Saturation_Temperature = 0);
      pragma Assert (Output.Has_Saturation_Pressure = 0);
      pragma Assert (Output.Has_Difference_To_Saturation = 0);
      pragma Assert (C.Steam_State (1.0, 700.0, null) /= 0);
   end Replay_Whole_State;
begin
   Registry;
   Replay_Bulk;
   Batch_Edges;
   Replay_Whole_State;
   Ada.Text_IO.Put_Line ("Ada C API replay passed");
end C_API_Replay;
