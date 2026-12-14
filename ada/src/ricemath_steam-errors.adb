with Ada.Strings.Fixed;

package body Ricemath_Steam.Errors
  with SPARK_Mode => Off  --  the spec is not SPARK
is

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Invalid_Input_Error (Name, Reason : Text) return Error
   is (Kind => Invalid_Input, Reason => Reason, Name => Name);

   function Out_Of_Range_Error (Name, Reason : Text) return Error
   is (Kind => Out_Of_Range, Reason => Reason, Name => Name);

   function No_Value_Error (Reason : Text) return Error
   is (Kind => No_Value, Reason => Reason);

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & E.Name.all & ": " & E.Reason.all;
         when Out_Of_Range =>
            return "out of range " & E.Name.all & ": " & E.Reason.all;
         when No_Value =>
            return "no value: " & E.Reason.all;
      end case;
   end Message;

   function Message (E : Batch_Error) return String
   is ("batch length mismatch: " & Image (E.Input) & " inputs, "
       & Image (E.Output) & " outputs");

end Ricemath_Steam.Errors;
