with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Steam.Generic_Ionization;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Conductivity_Critical;
with Ricemath_Steam.Generic_Bulk;
with Ricemath_Steam.Generic_Whole;
with Ricemath_Steam.Generic_Bulk_Stats;
package body Gaps_Tests is
   use AUnit.Assertions;
   package Bulk is new Ricemath_Steam.Generic_Bulk (Long_Float);
   package Stats is new Ricemath_Steam.Generic_Bulk_Stats (Long_Float);
   package Whole is new Ricemath_Steam.Generic_Whole (Long_Float);
   package Ion is new Ricemath_Steam.Generic_Ionization (Long_Float);
   package KC is new Ricemath_Steam.Generic_Conductivity_Critical
     (Long_Float);
   package R4 is new Ricemath_Steam.Generic_Region4 (Long_Float);
   use type Whole.Phase;
   use type Stats.Bulk.Status_Vector;
   use type Stats.Bulk.Vector;
   function Near (A, B : Long_Float) return Boolean is
     (abs (A - B) <= 1.0E-7 * Long_Float'Max (1.0, abs B));
   procedure Replay;
   procedure Replay is
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/state_pairs.tsv");
      N : Natural := 0;
      Total, First, Second : Stats.Statistics (1, 2, 2);
      Expected : Long_Float := 0.0;
      Merge_Code : Integer;
      Ids : aliased Stats.Group_Vector := [0 .. 0 => 0];
      function Num (R : Fixture_Reader.Row; Col : Positive)
        return Long_Float is
        (Fixture_Reader.Finite_Number (Fixture_Reader.Field (R, Col),
                                      R.Line));
   begin
      --  Given generated single-phase rows, when the new APIs run,
      --  then states and merged statistics agree with the replay data.
      Total.Column := 6;
      Total.Limit := [1000.0];
      Total.Low := 0.0;
      Total.High := 5000.0;
      for R of Data.Rows loop
         if Fixture_Reader.Field (R, 1) = "single" then
            declare
               P : aliased Stats.Bulk.Vector := [Num (R, 3)];
               T : aliased Stats.Bulk.Vector := [Num (R, 4)];
               X : constant Stats.Bulk.Inputs :=
                 [P'Unchecked_Access, T'Unchecked_Access];
               Y : Stats.Bulk.Outputs (1 .. 10) := [others => null];
               H : aliased Stats.Bulk.Vector := [0.0];
               Status : Stats.Bulk.Status_Vector (1 .. 1) := [99];
               One : Stats.Statistics := Total;
               Code : Integer;
               St : constant Whole.Result :=
                 Whole.Steam_State (P (1), T (1));
               Pkw : constant Ion.Real_Result := Ion.Pkw_Pt (P (1), T (1));
               Ref : constant Ion.Real_Result :=
                 Ion.Pkw (T (1), 1.0 / Num (R, 5));
            begin
               One.First_Row := 0;
               One.Group_Ids := Ids'Unchecked_Access;
               Ids (0) := N mod 2;
               Y (6) := H'Unchecked_Access;
               Stats.Call_Batch_Stats (33, X, Y, Status, One, Code);
               Assert (Code = 0 and then Status (1) = 0, "replay call");
               Assert (Near (H (1), Num (R, 7)), "bulk enthalpy replay");
               Assert (St.Ok and then Near (St.Value.State.H, Num (R, 7))
                 and then Near (St.Value.State.S, Num (R, 8))
                 and then Near (St.Value.State.V, Num (R, 5)),
                 "whole state replay");
               Assert (St.Value.Viscosity > 0.0
                 and then St.Value.Thermal_Conductivity.Present,
                 "whole transport fields");
               Assert (Pkw.Ok and then Ref.Ok
                 and then Near (Pkw.Value, Ref.Value), "pKw PT replay");
               if T (1) <= 623.15 then
                  declare
                     Sat : constant Ion.Real_Result :=
                       Ion.Pkw_Saturated_Liquid (T (1));
                     L : constant Ion.Sel.Core.Values.State_Result :=
                       Ion.Sel.Saturated_Liquid (T (1));
                  begin
                     Assert (Sat.Ok and then Near (Sat.Value,
                       Ion.Pkw (T (1), L.Value.Rho).Value),
                       "saturated pKw composition at replay T");
                  end;
               end if;
               if N = 0 then
                  First := One;
               elsif N = 1 then
                  Second := One;
               end if;
               Expected := Expected + Num (R, 7);
               if N = 0 then
                  Total := One;
               else
                  Stats.Stats_Merge (Total, One, Code);
                  Assert (Code = 0, "merge replay chunk");
               end if;
               N := N + 1;
            end;
         end if;
      end loop;
      Assert (N > 10 and then Total.Total.N = Stats.Count (N),
              "replay count");
      Assert (Near (Total.Total.Mean, Expected / Long_Float (N)),
              "summary mean from replay");
      Assert (Total.Below (1) + Total.At_Or_Above (1) = Stats.Count (N),
              "limit counts");
      Assert (Total.Groups (1).N + Total.Groups (2).N = Stats.Count (N),
              "group counts");
      Assert (Total.Bin_Counts (1) + Total.Bin_Counts (2)
        + Total.Hist_Below + Total.Hist_Above = Stats.Count (N),
        "histogram counts");
      declare
         Merged : Stats.Summary := First.Total;
      begin
         Stats.Summary_Merge (Merged, Second.Total);
         Stats.Stats_Merge (First, Second, Merge_Code);
         Assert (Merge_Code = 0 and then Merged.N = First.Total.N
           and then Near (Merged.Mean, First.Total.Mean)
           and then Near (Merged.Variance, First.Total.Variance),
           "summary and statistics merges agree");
      end;
      Second.Limit (1) := 999.0;
      declare
         Saved : constant Stats.Summary := First.Total;
      begin
         Stats.Stats_Merge (First, Second, Merge_Code);
         Assert (Merge_Code = -5 and then First.Total.N = Saved.N,
                 "mismatched merge writes nothing");
      end;
   end Replay;
   procedure Conductivity_Replay;
   procedure Conductivity_Replay is
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/conductivity_critical.tsv");
      N : Natural := 0;
   begin
      --  Given full-conductivity fixtures, when the new composition runs,
      --  then pressure/temperature values include the critical enhancement.
      for R of Data.Rows loop
         if Fixture_Reader.Field (R, 1) = "thermal_conductivity"
           and then Fixture_Reader.Field (R, 4) = "-"
         then
            declare
               P : constant Long_Float := Fixture_Reader.Finite_Number
                 (Fixture_Reader.Field (R, 2), R.Line);
               T : constant Long_Float := Fixture_Reader.Finite_Number
                 (Fixture_Reader.Field (R, 3), R.Line);
               Want : constant Long_Float := Fixture_Reader.Finite_Number
                 (Fixture_Reader.Field (R, 5), R.Line);
               Got : constant KC.Core.Values.Real_Result := KC.At_Pt (P, T);
            begin
               Assert (Got.Ok and then Near (Got.Value, Want),
                       "full conductivity replay");
               N := N + 1;
            end;
         end if;
      end loop;
      Assert (N > 0, "full conductivity rows replayed");
   end Conductivity_Replay;
   procedure Edges;
   procedure Edges is
      T : aliased Stats.Bulk.Vector := [300.0, -1.0, 400.0, 500.0];
      P : aliased Stats.Bulk.Vector := [3.0];
      Out_Col : aliased Stats.Bulk.Vector := [1 .. 4 => -99.0];
      X : constant Stats.Bulk.Inputs := [T'Unchecked_Access];
      Y : constant Stats.Bulk.Outputs := [Out_Col'Unchecked_Access];
      Status : Stats.Bulk.Status_Vector (1 .. 4) := [others => 99];
      S : Stats.Statistics (1, 2, 2);
      Groups : aliased Stats.Group_Vector := [2 => 0, 3 => 1, 4 => 0, 5 => 1];
      Code : Integer;
   begin
      --  Given mixed rows, when batched, then bad rows are isolated.
      S.First_Row := 2;
      S.Group_Ids := Groups'Unchecked_Access;
      S.Limit := [R4.Saturation_Pressure (400.0).Value];
      S.Low := R4.Saturation_Pressure (300.0).Value;
      S.High := R4.Saturation_Pressure (500.0).Value;
      Stats.Call_Batch_Stats (2, X, Y, Status, S, Code);
      Assert (Code = 0 and then Status = [0, 1, 0, 0], "mixed statuses");
      Assert (Out_Col (2) /= Out_Col (2), "bad result is NaN");
      Assert (S.Total.N = 3 and then S.Total.Failed = 1,
              "failed rows excluded");
      Assert (S.Total.Min_Row = 2 and then S.Total.Max_Row = 5,
              "global extreme row numbers");
      Assert (S.Below (1) = 1 and then S.At_Or_Above (1) = 2,
              "limit equality belongs above");
      Assert (S.Hist_Above = 1 and then S.Groups (2).Failed = 1,
              "histogram upper edge and group failure");
      --  Given a call error, when checked, then destinations stay intact.
      Out_Col := [others => -99.0];
      Status := [others => 99];
      Stats.Bulk.Call_Batch (-1, X, Y, Status, Code);
      Assert (Code = -1 and then Out_Col = [1 .. 4 => -99.0]
        and then Status = [1 .. 4 => 99], "unknown id atomic");
      Stats.Bulk.Call_Batch (33, X, Y, Status, Code);
      Assert (Code = -3 and then Status = [1 .. 4 => 99], "shape atomic");
      Groups (5) := 2;
      Stats.Call_Batch_Stats (2, X, Y, Status, S, Code);
      Assert (Code = -5 and then Status = [1 .. 4 => 99],
              "group range checked before writes");
      --  Given a singleton input and no outputs, when run, then it broadcasts.
      declare
         Inputs : constant Stats.Bulk.Inputs := [P'Unchecked_Access];
         Discard : constant Stats.Bulk.Outputs := [1 => null];
      begin
         Stats.Bulk.Call_Batch (3, Inputs, Discard, Status, Code);
         Assert (Code = 0 and then Status = [1 .. 4 => 0], "broadcast");
      end;
      Assert (not Whole.Steam_State (25.0, 640.0).Ok,
              "subcritical region three rejected");
      Assert (not Whole.Steam_State (-1.0, 300.0).Ok, "invalid pressure");
      Assert (Whole.Steam_State (25.0, 650.0).Value.Phase_Of
        = Whole.Supercritical, "supercritical phase");
      Assert (Whole.Steam_State (0.1, 700.0).Value.Phase_Of = Whole.Vapor,
              "vapor phase");
      Assert (not Whole.Steam_State (1.0, 1200.0).Ok, "viscosity range");
   end Edges;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay;
      Conductivity_Replay;
      Edges;
      Assert (Stats.Bulk.Function_Count = 45, "stats registry");
      Assert (Bulk.Function_Count = 45, "registry count");
      Assert (Bulk.Function_Id ("unknown") = -4, "unknown name");
      Assert (Bulk.Function_Shape (33).N_Inputs = 2
        and then Bulk.Function_Shape (33).N_Outputs = 10,
        "state function shape");
      Assert (Bulk.Function_Shape (-1).N_Inputs = 0,
              "unknown function shape");
      Assert (Bulk.Function_Id ("saturation_pressure") = 2, "stable id");
      Assert (Whole.Steam_State (1.0, 300.0).Ok, "whole state");
   end Run;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run'Access, "language gaps replay and edges");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada language gaps");
   end Name;
end Gaps_Tests;
