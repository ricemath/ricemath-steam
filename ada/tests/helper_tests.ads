with AUnit.Test_Cases;
with Ada.Tags;
package Helper_Tests is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String is
     (AUnit.Format (Ada.Tags.Expanded_Name (Test_Case'Class (T)'Tag)));
end Helper_Tests;
