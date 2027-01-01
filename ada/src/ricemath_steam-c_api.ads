with Interfaces;
with Interfaces.C;
with System;

package Ricemath_Steam.C_API
  with SPARK_Mode => Off  --  C pointers are outside SPARK proof.
is
   --  Optional bindings to the C library; native generics do not need it.
   --  Record layouts and contracts: capi/include/ricemath_steam*.h.
   subtype Code is Interfaces.Integer_32;
   subtype Count is Interfaces.C.size_t;
   subtype Real is Interfaces.C.double;
   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   type Reals is array (Count range <>) of aliased Real
     with Convention => C;
   type Counts is array (Count range <>) of aliased Count
     with Convention => C;
   type Codes is array (Count range <>) of aliased Code
     with Convention => C;
   type Addresses is array (Count range <>) of System.Address
     with Convention => C;
   type Tallies is array (Count range <>) of aliased U64
     with Convention => C;
   type Group_Ids is array (Count range <>) of aliased U32
     with Convention => C;
   type Summary_State is array (0 .. 11) of U64
     with Convention => C;

   type Summary is record
      Size : Count := 0;
      Count, Failed : U64 := 0;
      Mean, Variance, Std_Dev : Real := 0.0;
      Has_Min, Has_Max : Code := 0;
      Min_Row : U64 := 0;
      Min : Real := 0.0;
      Max_Row : U64 := 0;
      Max : Real := 0.0;
      State : Summary_State := [others => 0];
   end record with Convention => C;
   --  State is private to the C library. Preserve it when copying.
   type Summaries is array (Count range <>) of aliased Summary
     with Convention => C;

   type Bulk_Stats is record
      Size : Count := 0;
      Column : Count := 0;
      First_Row : U64 := 0;
      Total : aliased Summary;
      N_Limits : Count := 0;
      Limits, Below, At_Or_Above : System.Address := System.Null_Address;
      Bins : Count := 0;
      Low, High : Real := 0.0;
      Bin_Counts : System.Address := System.Null_Address;
      Hist_Below, Hist_Above : U64 := 0;
      N_Groups : Count := 0;
      Group_Ids : System.Address := System.Null_Address;
      N_Group_Ids : Count := 0;
      Groups : System.Address := System.Null_Address;
   end record with Convention => C;

   type State is record
      P, T, Rho, V, U, H, S, Cp, Cv, W : Real := 0.0;
   end record with Convention => C;
   type Whole_State is record
      Phase, Region : Code := 0;
      Properties : State;
      Saturation_Temperature : Real := 0.0;
      Has_Saturation_Temperature : Code := 0;
      Saturation_Pressure : Real := 0.0;
      Has_Saturation_Pressure : Code := 0;
      Difference_To_Saturation : Real := 0.0;
      Has_Difference_To_Saturation : Code := 0;
      Viscosity, Thermal_Conductivity : Real := 0.0;
      Has_Thermal_Conductivity : Code := 0;
   end record with Convention => C;
   type Error_Detail is record
      Status : Code := 0;
      Flags : U32 := 0;
      Expected, Found, Index : U64 := 0;
      Expected_Value, Found_Value : Real := 0.0;
      Field : Interfaces.C.char_array (0 .. 31)
        := [others => Interfaces.C.nul];
      Reason : Interfaces.C.char_array (0 .. 127)
        := [others => Interfaces.C.nul];
   end record with Convention => C;

   function Function_Count return Code
     with Import, Convention => C,
          External_Name => "rm_steam_function_count";
   function Function_Id (Name : Interfaces.C.char_array) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_function_id";
   --  Name must end with Interfaces.C.nul. Unknown name returns -4.
   function Function_Shape
     (Id : Code; N_Inputs, N_Outputs : access Count) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_function_shape";

   function Call_Batch
     (Id : Code; Rows : Count;
      Inputs, Input_Lens, Outputs, Row_Status : System.Address) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_call_batch";
   function Call_Batch_Stats
     (Id : Code; Rows : Count;
      Inputs, Input_Lens, Outputs, Row_Status : System.Address;
      Stats : access Bulk_Stats) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_call_batch_stats";
   --  Addresses refer to C-convention arrays above. Input lengths are
   --  Rows or 1 (broadcast); output columns and row codes have Rows items.
   --  No pointer may overlap a writable buffer. Keep every buffer alive
   --  throughout the call. An invalid setup returns before writing values.
   --  Row status: 0 success, 1 invalid, 2 range, 3 no value; bad values NaN.
   --  Set Stats.Size to Bulk_Stats'Size / System.Storage_Unit before use.
   --  Stats may be null. Outputs may be null for statistics alone.

   function Summary_Merge
     (Target : access Summary; Other : access constant Summary) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_summary_merge";
   function Stats_Merge
     (Target : access Bulk_Stats;
      Other : access constant Bulk_Stats) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_stats_merge";
   --  Shapes must match; preserve the complete records and buffer storage.
   function Steam_State
     (P, T : Real; Output : access Whole_State;
      Detail : access Error_Detail := null) return Code
     with Import, Convention => C,
          External_Name => "rm_steam_steam_state";
   --  Output changes only on success (0). Detail is filled on each call.
   --  Optional fields have a Has_* flag; read them only when it is 1.
end Ricemath_Steam.C_API;
