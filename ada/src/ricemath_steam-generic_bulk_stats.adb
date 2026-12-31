with Ada.Numerics.Long_Elementary_Functions;
package body Ricemath_Steam.Generic_Bulk_Stats is
   use type Bulk.Output_Column;
   procedure Finish (S : in out Summary);
   procedure Finish (S : in out Summary) is
   begin
      if S.N > 1 then
         S.Variance := S.M2 / Long_Float (S.N - 1);
         S.Std_Dev := Ada.Numerics.Long_Elementary_Functions.Sqrt
           (Long_Float'Max (0.0, S.Variance));
      end if;
   end Finish;
   procedure Push (S : in out Summary; Row : Natural; X : Long_Float);
   procedure Push (S : in out Summary; Row : Natural; X : Long_Float) is
      D : constant Long_Float := X - S.Mean;
   begin
      if X /= X or else abs X > Long_Float'Last then
         S.Failed := S.Failed + 1;
         return;
      end if;
      if S.N = 0 or else X < S.Min then
         S.Min := X;
         S.Min_Row := Row;
      end if;
      if S.N = 0 or else X > S.Max then
         S.Max := X;
         S.Max_Row := Row;
      end if;
      S.N := S.N + 1;
      S.Mean := S.Mean + D / Long_Float (S.N);
      S.M2 := S.M2 + D * (X - S.Mean);
      Finish (S);
   end Push;
   procedure Summary_Merge (Target : in out Summary; Other : Summary) is
      Failed : constant Count := Target.Failed + Other.Failed;
      N : constant Count := Target.N + Other.N;
      D : constant Long_Float := Other.Mean - Target.Mean;
   begin
      if Other.N = 0 then
         Target.Failed := Failed;
         return;
      elsif Target.N = 0 then
         Target := Other;
         Target.Failed := Failed;
         return;
      end if;
      if Other.Min < Target.Min or else
        (Other.Min = Target.Min and then Other.Min_Row < Target.Min_Row)
      then
         Target.Min := Other.Min;
         Target.Min_Row := Other.Min_Row;
      end if;
      if Other.Max > Target.Max or else
        (Other.Max = Target.Max and then Other.Max_Row < Target.Max_Row)
      then
         Target.Max := Other.Max;
         Target.Max_Row := Other.Max_Row;
      end if;
      Target.Mean := Target.Mean + D * Long_Float (Other.N) / Long_Float (N);
      Target.M2 := Target.M2 + Other.M2 + D * D
        * (Long_Float (Target.N) * Long_Float (Other.N) / Long_Float (N));
      Target.N := N;
      Target.Failed := Failed;
      Finish (Target);
   end Summary_Merge;
   procedure Stats_Merge
     (Target : in out Statistics; Other : Statistics; Code : out Integer) is
   begin
      Code := -5;
      if Target.Column /= Other.Column
        or else Target.N_Limits /= Other.N_Limits
        or else Target.Bins /= Other.Bins
        or else Target.N_Groups /= Other.N_Groups
        or else Target.Limit /= Other.Limit
        or else Target.Low /= Other.Low or else Target.High /= Other.High
      then
         return;
      end if;
      Summary_Merge (Target.Total, Other.Total);
      for I in Target.Limit'Range loop
         Target.Below (I) := Target.Below (I) + Other.Below (I);
         Target.At_Or_Above (I) := Target.At_Or_Above (I)
           + Other.At_Or_Above (I);
      end loop;
      for I in Target.Bin_Counts'Range loop
         Target.Bin_Counts (I) := Target.Bin_Counts (I) + Other.Bin_Counts (I);
      end loop;
      Target.Hist_Below := Target.Hist_Below + Other.Hist_Below;
      Target.Hist_Above := Target.Hist_Above + Other.Hist_Above;
      for I in Target.Groups'Range loop
         Summary_Merge (Target.Groups (I), Other.Groups (I));
      end loop;
      Code := 0;
   end Stats_Merge;
   function Valid (S : Statistics; Rows, Columns : Natural) return Boolean;
   function Valid (S : Statistics; Rows, Columns : Natural) return Boolean is
   begin
      if S.Column > Columns or else S.N_Limits > 16 or else S.N_Groups > 64
        or else S.First_Row > Natural'Last - Rows
      then
         return False;
      end if;
      for L of S.Limit loop
         if L /= L or else abs L > Long_Float'Last then
            return False;
         end if;
      end loop;
      if S.Bins > 0 and then
        (S.Low /= S.Low or else S.High /= S.High
         or else abs S.Low > Long_Float'Last
         or else abs S.High > Long_Float'Last or else S.Low >= S.High)
      then
         return False;
      end if;
      if S.N_Groups > 0 then
         if S.Group_Ids = null then
            return False;
         end if;
         for Row in S.First_Row .. S.First_Row + Rows - 1 loop
            if Row not in S.Group_Ids'Range
              or else S.Group_Ids (Row) >= S.N_Groups
            then
               return False;
            end if;
         end loop;
      end if;
      return True;
   end Valid;
   procedure Accumulate
     (S : in out Statistics; Row : Natural; X : Long_Float);
   procedure Accumulate
     (S : in out Statistics; Row : Natural; X : Long_Float) is
   begin
      Push (S.Total, Row, X);
      if S.N_Groups > 0 then
         Push (S.Groups (S.Group_Ids (Row) + 1), Row, X);
      end if;
      if X /= X or else abs X > Long_Float'Last then
         return;
      end if;
      for I in S.Limit'Range loop
         if X < S.Limit (I) then
            S.Below (I) := S.Below (I) + 1;
         else
            S.At_Or_Above (I) := S.At_Or_Above (I) + 1;
         end if;
      end loop;
      if S.Bins = 0 then
         return;
      elsif X < S.Low then
         S.Hist_Below := S.Hist_Below + 1;
      elsif X >= S.High then
         S.Hist_Above := S.Hist_Above + 1;
      else
         declare
            I : constant Positive := Positive'Min (S.Bins,
              Natural (Long_Float'Floor
                ((X - S.Low) / (S.High - S.Low) * Long_Float (S.Bins))) + 1);
         begin
            S.Bin_Counts (I) := S.Bin_Counts (I) + 1;
         end;
      end if;
   end Accumulate;
   procedure Call_Batch_Stats
     (Id : Integer; X : Bulk.Inputs; Y : Bulk.Outputs;
      Row_Status : in out Bulk.Status_Vector;
      Stats : in out Statistics; Code : out Integer)
   is
      Selected : aliased Bulk.Vector := [1 .. Row_Status'Length => 0.0];
      Dest : Bulk.Outputs := Y;
      Fresh : Statistics := Stats;
   begin
      Code := -5;
      if not Valid (Stats, Row_Status'Length, Y'Length) then
         return;
      end if;
      --  The selected column is captured even when the caller discards it.
      Dest (Dest'First + Stats.Column - 1) := Selected'Unchecked_Access;
      --  Check the original destination as well, before the first write.
      if Y (Y'First + Stats.Column - 1) /= null and then
        Y (Y'First + Stats.Column - 1)'Length /= Row_Status'Length
      then
         Code := -3;
         return;
      end if;
      Bulk.Call_Batch (Id, X, Dest, Row_Status, Code);
      if Code /= 0 then
         return;
      end if;
      Fresh.Total := (others => <>);
      Fresh.Groups := [others => (others => <>)];
      Fresh.Below := [others => 0];
      Fresh.At_Or_Above := [others => 0];
      Fresh.Bin_Counts := [others => 0];
      Fresh.Hist_Below := 0;
      Fresh.Hist_Above := 0;
      for Row in Selected'Range loop
         Accumulate (Fresh, Stats.First_Row + Row - 1,
                     Long_Float (Selected (Row)));
         if Y (Y'First + Stats.Column - 1) /= null then
            Y (Y'First + Stats.Column - 1)
              (Y (Y'First + Stats.Column - 1)'First + Row - 1) :=
                Selected (Row);
         end if;
      end loop;
      Stats := Fresh;
   end Call_Batch_Stats;
end Ricemath_Steam.Generic_Bulk_Stats;
