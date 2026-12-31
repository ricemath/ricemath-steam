with AUnit.Assertions;
with Ricemath_Steam.Generic_Bulk;
with Ricemath_Steam.Generic_Whole;
with Ricemath_Steam.Generic_Bulk_Stats;
package body Gaps_Tests is
   use AUnit.Assertions;
   package Bulk is new Ricemath_Steam.Generic_Bulk (Long_Float);
   package Stats is new Ricemath_Steam.Generic_Bulk_Stats (Long_Float);
   package Whole is new Ricemath_Steam.Generic_Whole (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Stats.Bulk.Function_Count = 45, "stats registry");
      Assert (Bulk.Function_Count = 45, "registry count");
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
