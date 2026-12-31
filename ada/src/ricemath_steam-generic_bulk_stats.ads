with Ricemath_Steam.Generic_Bulk;
generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Bulk_Stats with SPARK_Mode => Off is
   package Bulk is new Generic_Bulk (Real);
   subtype Count is Long_Long_Integer range 0 .. Long_Long_Integer'Last;
   type Summary is record
      N, Failed : Count := 0;
      Mean, M2, Variance, Std_Dev : Long_Float := 0.0;
      Min, Max : Long_Float := 0.0;
      Min_Row, Max_Row : Natural := 0;
   end record;
   --  Mean/min/max require N > 0; sample variance/std_dev require N > 1.
   --  M2 is merge state; leave it unchanged between calls.
   type Counts is array (Positive range <>) of Count;
   type Limits is array (Positive range <>) of Long_Float;
   type Summaries is array (Positive range <>) of Summary;
   type Group_Vector is array (Natural range <>) of Natural;
   type Group_Access is access constant Group_Vector;
   type Statistics (N_Limits, Bins, N_Groups : Natural) is record
      Column : Positive := 1;
      First_Row : Natural := 0;
      Total : Summary;
      Limit : Limits (1 .. N_Limits) := [others => 0.0];
      Below, At_Or_Above : Counts (1 .. N_Limits) := [others => 0];
      Low, High : Long_Float := 0.0;
      Bin_Counts : Counts (1 .. Bins) := [others => 0];
      Hist_Below, Hist_Above : Count := 0;
      Group_Ids : Group_Access := null;
      Groups : Summaries (1 .. N_Groups);
   end record;
   procedure Summary_Merge (Target : in out Summary; Other : Summary);
   procedure Stats_Merge
     (Target : in out Statistics; Other : Statistics; Code : out Integer);
   --  Incompatible column, limits, bins/edges, or groups: -5, no writes.
   procedure Call_Batch_Stats
     (Id : Integer; X : Bulk.Inputs; Y : Bulk.Outputs;
      Row_Status : in out Bulk.Status_Vector;
      Stats : in out Statistics; Code : out Integer);
   --  Same values/status as Call_Batch. Replaces results, retains settings.
   --  Group ids use global zero-based First_Row + row, groups are zero-based.
   --  At most 16 limits, 64 groups. Invalid settings: -5, no writes.
end Ricemath_Steam.Generic_Bulk_Stats;
