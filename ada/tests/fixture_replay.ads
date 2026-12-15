with Fixture_Reader;
with Ricemath_Steam.Generic_State;

generic
   type Real is digits <>;
package Fixture_Replay with SPARK_Mode => Off is
   --  Float arithmetic and test containers are outside SPARK proof.
   package Values is new Ricemath_Steam.Generic_State (Real);
   type Arguments is array (Positive range <>) of Fixture_Reader.Numeric;
   --  Arguments retain NaN and infinity tags for input-validation tests.
   type Report is record
      Rows, Error_Rows, T_Rows : Natural := 0;
   end record;
   Replay_Error : exception;
   procedure Run
     (Data : Fixture_Reader.Table; Function_Name : String;
      Evaluate : not null access function
        (Args : Arguments; Field : String) return Values.Real_Result;
      Counts : out Report);
   --  Callback projects a state field, or returns a scalar for Field = "".
   --  Run rounds finite arguments to Real before it calls the callback.
end Fixture_Replay;
