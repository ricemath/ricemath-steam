with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_B23;

package body B23_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;
   function Float_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   function Double_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Nan, Pos_Inf, Neg_Inf : Real);
   end Checks;

   package body Checks is
      package Boundary is new Ricemath_Steam.Generic_B23 (Real);
      package Replay is new Fixture_Replay (Real);
      use Boundary;
      procedure Expect_Error
        (R : Values.Real_Result; Kind : Error_Kind; Name, Reason : String);
      procedure Check_Properties;
      procedure Check_Inputs (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Check_Replay (Nan, Pos_Inf, Neg_Inf : Real);

      procedure Check_Replay (Nan, Pos_Inf, Neg_Inf : Real) is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read
           (if Real'Machine_Mantissa = 53 then "tests/fixtures/values.tsv"
            else "tests/fixtures/values_f32.tsv");
         Inverse : Boolean := False;
         Counts : Replay.Report;
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result;

         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result
         is
            X : Real;
            R : Values.Real_Result := (Ok => True, Value => 0.0);
         begin
            Assert (Field = "", "scalar fixture");
            case Args (1).Kind is
               when Fixture_Reader.Finite => X := Real (Args (1).Value);
               when Fixture_Reader.Not_A_Number => X := Nan;
               when Fixture_Reader.Plus_Infinity => X := Pos_Inf;
               when Fixture_Reader.Minus_Infinity => X := Neg_Inf;
               when Fixture_Reader.Missing =>
                  Assert (False, "missing argument");
                  X := 0.0;
            end case;
            R := (if Inverse then B23_Temperature (X) else B23_Pressure (X));
            if R.Ok then
               return (Ok => True, Value => R.Value);
            end if;
            return (Ok => False, Failure => R.Failure);
         end Evaluate;

      begin
         --  Given all B23 fixture rows, when replayed, then O, T and P pass.
         for I in 1 .. 2 loop
            Inverse := I = 2;
            Replay.Run
              (Data, (if Inverse then "b23_temperature" else "b23_pressure"),
               Evaluate'Access, Counts);
            Assert (Counts.Rows = 14 and Counts.Error_Rows = 7
              and Counts.T_Rows =
                (if Real'Machine_Mantissa = 53 then 1 else 0),
              "all B23 fixture rows replayed");
         end loop;
      end Check_Replay;

      procedure Expect_Error
        (R : Values.Real_Result; Kind : Error_Kind; Name, Reason : String)
      is
      begin
         Assert (not R.Ok and then R.Failure.Kind = Kind, "error kind");
         Assert (R.Failure.Name.all = Name, "error input name");
         Assert (R.Failure.Reason.all = Reason, "error reason");
         Assert (Errors.Message (R.Failure) =
           (if Kind = Invalid_Input then "invalid input " else "out of range ")
           & Name & ": " & Reason, "error display");
      end Expect_Error;
      procedure Check_Properties is
         type Points is array (Positive range <>) of Real;
         Temps : constant Points :=
           [Real (Long_Float'(623.15)), 700.0, 800.0,
            Real (Long_Float'(863.15))];
         Pressures : constant Points :=
           [Real (Long_Float'(16.529_164_3)), 30.0, 60.0, 100.0];
      begin
         --  Given increasing inputs, when evaluated, then both outputs rise.
         for I in Temps'Range loop
            Assert (B23_Pressure (Temps (I)).Ok, "temperature bound accepted");
            Assert (B23_Temperature (Pressures (I)).Ok,
              "pressure bound accepted");
            if I > Temps'First then
               Assert (B23_Pressure (Temps (I - 1)).Value
                 < B23_Pressure (Temps (I)).Value, "pressure rises");
               Assert (B23_Temperature (Pressures (I - 1)).Value
                 < B23_Temperature (Pressures (I)).Value, "temperature rises");
            end if;
         end loop;
      end Check_Properties;

      procedure Check_Inputs (Nan, Pos_Inf, Neg_Inf : Real) is
         type Points is array (Positive range <>) of Real;
         Bad : constant Points := [Nan, Pos_Inf, Neg_Inf, -1.0, 0.0];
         Outside_T : constant Points :=
           [Real (Long_Float'(623.14)), Real (Long_Float'(863.16))];
         Outside_P : constant Points :=
           [Real (Long_Float'(16.52)), Real (Long_Float'(100.01))];
      begin
         --  Given invalid inputs, when checked, then errors name the input.
         for X of Bad loop
            Expect_Error (B23_Pressure (X), Invalid_Input, "t",
              "must be finite and greater than 0");
            Expect_Error (B23_Temperature (X), Invalid_Input, "p",
              "must be finite and greater than 0");
         end loop;
         for X of Outside_T loop
            Expect_Error (B23_Pressure (X), Out_Of_Range, "t",
              "623.15 <= t <= 863.15 K");
         end loop;
         for X of Outside_P loop
            Expect_Error (B23_Temperature (X), Out_Of_Range, "p",
              "16.5291643 <= p <= 100 MPa");
         end loop;
      end Check_Inputs;

      procedure Run (Nan, Pos_Inf, Neg_Inf : Real) is
      begin
         Check_Replay (Nan, Pos_Inf, Neg_Inf);
         Check_Properties;
         Check_Inputs (Nan, Pos_Inf, Neg_Inf);
      end Run;
   end Checks;

   package Float_Checks is new Checks (Float);
   package Double_Checks is new Checks (Long_Float);
   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Run (Float_Bits (16#7FC0_0000#), Float_Bits (16#7F80_0000#),
        Float_Bits (16#FF80_0000#));
   end Run_Float;

   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Double_Checks.Run
        (Double_Bits (16#7FF8_0000_0000_0000#),
         Double_Bits (16#7FF0_0000_0000_0000#),
         Double_Bits (16#FFF0_0000_0000_0000#));
   end Run_Double;

   procedure Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Boundary is new Ricemath_Steam.Generic_B23 (Long_Float);
      type Points is array (Positive range <>) of Long_Float;
      Temps : constant Points := [623.15, 700.0, 800.0, 863.15];
   begin
      --  Given boundary temperatures, when inverted, then they round trip.
      for Temp of Temps loop
         declare
            P : constant Long_Float := Boundary.B23_Pressure (Temp).Value;
            Back : constant Long_Float := Boundary.B23_Temperature
              (Long_Float'Max (16.529_164_3, Long_Float'Min (100.0, P))).Value;
         begin
            Assert (abs (Back - Temp) <= 1.0e-9 * Temp, "round trip");
         end;
      end loop;
   end Round_Trip;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run_Float'Access, "B23 f32 replay and inputs");
      Register_Routine (T, Run_Double'Access, "B23 f64 replay and inputs");
      Register_Routine (T, Round_Trip'Access, "B23 inverse round trip");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("B23 boundary");
   end Name;
end B23_Tests;
