generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Bulk with SPARK_Mode => Off is
   --  Stable ids and column order follow the C bulk header and Rust table.
   type Vector is array (Positive range <>) of Real;
   type Input_Column is access constant Vector;
   type Output_Column is access all Vector;
   type Inputs is array (Positive range <>) of Input_Column;
   type Outputs is array (Positive range <>) of Output_Column;
   type Status_Vector is array (Positive range <>) of Integer;
   type Shape is record
      N_Inputs, N_Outputs : Natural := 0;
   end record;
   function Function_Count return Natural;
   function Function_Id (Name : String) return Integer;
   --  Unknown names return -4. Ids start at zero.
   function Function_Shape (Id : Integer) return Shape;
   --  An unknown id returns (0, 0).
   procedure Call_Batch
     (Id : Integer; X : Inputs; Y : Outputs;
      Row_Status : in out Status_Vector; Code : out Integer);
   --  Code: 0 success, -1 unknown id, -2 null input, -3 shape/length.
   --  Validate before writes. Inputs broadcast length one. Null outputs
   --  discard a column. Bad rows write NaN, status 1/2/3 as in C.
end Ricemath_Steam.Generic_Bulk;
