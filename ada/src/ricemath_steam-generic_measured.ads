with Ricemath_Steam.Errors;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_Measured
  with SPARK_Mode => Off  --  Float arithmetic is outside SPARK proof.
is
   subtype Measured is Ricemath_Steam.Measured;

   function To_Real (X : Long_Float) return Real;
   --  X rounded to Real; an infinity or an overflow gives Real'Last.

   Max_Inputs : constant := 3;
   type Gradient is array (1 .. Max_Inputs) of Long_Float;
   --  Partial derivatives in the order of the plain inputs; unused are 0.

   type Note_Kind is (None, Near_Limit, Unavailable);

   type Output is private;
   --  One output: value, Std_Dev, gradient and a note.

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Item : Output;
         when False =>
            Failure : Errors.Error;
      end case;
   end record;
   --  Success or the error of the plain call (an error is a value here).

   type Limit is record
      Name   : Errors.Text;
      Lo, Hi : Long_Float;
   end record;
   type Measured_Array is array (Positive range <>) of Measured;
   type Limit_Array is array (Positive range <>) of Limit;

   function Propagate
     (Inputs : Measured_Array; Limits : Limit_Array; Nominal : Real;
      Slope : Gradient) return Result
   with Pre => Inputs'Length = Limits'Length
     and then Inputs'First = 1 and then Limits'First = 1
     and then Inputs'Length <= Max_Inputs;
   --  The Std_Dev check, the variance sum of g(i) g(j) u(i) u(j) r(i)(j)
   --  with r the identity, and the near_limit note. Nominal is the plain
   --  result and keeps its bits.

   Max_Outputs : constant := 10;
   type Output_Array is array (1 .. Max_Outputs) of Output;
   type Real_Vector is array (1 .. Max_Outputs) of Real;
   type Slope_Table is array (1 .. Max_Outputs) of Gradient;
   --  Row K of the table is the gradient of output K.

   type Vector_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Count : Natural := 0;
            Items : Output_Array;
         when False =>
            Failure : Errors.Error;
      end case;
   end record;
   --  Several outputs of one call (a state has ten); Items (1 .. Count).

   function Propagate_Vector
     (Inputs : Measured_Array; Limits : Limit_Array; Count : Natural;
      Nominal : Real_Vector; Slopes : Slope_Table) return Vector_Result
   with Pre => Count <= Max_Outputs;
   --  Propagate for each output K in 1 .. Count with its own gradient.

   function Unavailable_Vector
     (Count : Natural; Reason : Errors.Text) return Vector_Result
   with Pre => Count <= Max_Outputs;
   --  Count outputs, each unavailable with the reason.

   function Derivative
     (F : not null access function (X : Long_Float) return Long_Float;
      X : Long_Float) return Long_Float;
   --  Five-point central difference of F at X with the step 1e-4 max (|X|, 1);
   --  the error is far below 1e-9 of the slope for the smooth functions here.

   function Value (O : Output) return Real;
   --  Raises Constraint_Error when the output is unavailable.
   function Std_Dev (O : Output) return Real;
   function Slope (O : Output; I : Positive) return Long_Float;
   function Kind (O : Output) return Note_Kind;
   function Note_Input (O : Output) return String;
   --  The input named by a near_limit note, else "".
   function Image (O : Output) return String;
   --  The note: "", "near_limit: <input>" or "unavailable: <reason>".

   function Unavailable_Output (Reason : Errors.Text) return Output;
   --  An output with no value and the reason.

private
   type Output is record
      Kind    : Note_Kind := None;
      Text    : Errors.Text := Errors.Default_Reason'Access;
      Nominal : Real := 0.0;
      Spread  : Real := 0.0;
      Slopes  : Gradient := [others => 0.0];
   end record;
end Ricemath_Steam.Generic_Measured;
