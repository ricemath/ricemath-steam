--  An error is a value, not an exception.
package Ricemath_Steam.Errors
  with SPARK_Mode => Off  --  access to static text is not SPARK
is

   type Text is not null access constant String;

   Default_Reason : aliased constant String :=
     "the result is not a finite value of the type";

   type Error (Kind : Error_Kind := No_Value) is record
      Reason : Text := Default_Reason'Access;
      case Kind is
         when Invalid_Input | Out_Of_Range =>
            Name : Text;
         when No_Value =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : Text) return Error;
   function Out_Of_Range_Error (Name, Reason : Text) return Error;
   function No_Value_Error (Reason : Text) return Error;

   function Message (E : Error) return String;
   --  The Rust Display text of the error.

   type Batch_Error is record
      Input  : Natural;
      Output : Natural;
   end record;
   --  The Rust BatchError::LengthMismatch variant.

   function Message (E : Batch_Error) return String;

end Ricemath_Steam.Errors;
