with Error_Tests;
with Constant_Tests;

package body Steam_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Error_Tests.Test_Case);
      Result.Add_Test (new Constant_Tests.Float_Case);
      Result.Add_Test (new Constant_Tests.Long_Float_Case);
      return Result;
   end Suite;

end Steam_Suite;
