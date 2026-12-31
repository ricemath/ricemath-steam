with AUnit.Test_Cases;
with Error_Tests;
with Constant_Tests;
with B23_Tests;
with Region_Tests;
with Saturation_Tests;
with Select_Tests;
with Transport_Tests;
with Fluid_Tests;
with Uncertain_Tests;
with State_Uncertain_Tests;
with Pairs_Tests;
with Gaps_Tests;

package body Steam_Suite is

   subtype Case_Access is AUnit.Test_Cases.Test_Case_Access;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Case_Access'(new Error_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Constant_Tests.Float_Case));
      Result.Add_Test (Case_Access'(new Constant_Tests.Long_Float_Case));
      Result.Add_Test (Case_Access'(new B23_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Region_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Saturation_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Select_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Transport_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Fluid_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Uncertain_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new State_Uncertain_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Pairs_Tests.Test_Case));
      Result.Add_Test (Case_Access'(new Gaps_Tests.Test_Case));
      return Result;
   end Suite;

end Steam_Suite;
