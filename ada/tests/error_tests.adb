with AUnit.Assertions;
with Ricemath_Steam.Errors;

package body Error_Tests is

   use Ricemath_Steam.Errors;
   use AUnit.Assertions;

   P_Text : aliased constant String := "p";
   T_Text : aliased constant String := "t";
   R_Text : aliased constant String := "r";

   procedure Invalid_Input_Text (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Out_Of_Range_Text (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure No_Value_Text (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Batch_Text (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  Same inputs and texts as the Rust test errors_display.

   procedure Invalid_Input_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      E : constant Error :=
        Invalid_Input_Error (P_Text'Access, R_Text'Access);
   begin
      Assert (Message (E) = "invalid input p: r", "invalid input text");
   end Invalid_Input_Text;

   procedure Out_Of_Range_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      E : constant Error :=
        Out_Of_Range_Error (T_Text'Access, R_Text'Access);
   begin
      Assert (Message (E) = "out of range t: r", "out of range text");
   end Out_Of_Range_Text;

   procedure No_Value_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Error := No_Value_Error (R_Text'Access);
   begin
      Assert (Message (E) = "no value: r", "no value text");
   end No_Value_Text;

   procedure Batch_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Batch_Error := (Input => 3, Output => 2);
   begin
      Assert
        (Message (E) = "batch length mismatch: 3 inputs, 2 outputs",
         "batch text");
   end Batch_Text;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Invalid_Input_Text'Access, "invalid input text");
      Register_Routine (T, Out_Of_Range_Text'Access, "out of range text");
      Register_Routine (T, No_Value_Text'Access, "no value text");
      Register_Routine (T, Batch_Text'Access, "batch length text");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Error texts");
   end Name;

end Error_Tests;
