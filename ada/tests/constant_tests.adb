with Ada.Containers;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Steam.Generic_State;
with Ricemath_Steam.Generic_Float;
with Fixture_Reader;
with Fixture_Replay;
with Ada.Exceptions;

package body Constant_Tests is

   use AUnit.Assertions;

   Prefix : constant String := "version = """;

   function Version_In (Path : String) return String;
   --  The version in the first "version" line of a file, or "".

   function Cargo_Version return String;

   procedure Fixture_Checks (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Fixture_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Edge : constant Table := Parse
        ("# comment" & ASCII.CR & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF
         & "3" & ASCII.HT);
   begin
      --  Given TSV edge cases, when read, then fields and tags survive.
      Assert (Field (Edge.Rows.First_Element, 2) = "", "empty field");
      Assert (Column (Edge, "b") = 2, "column lookup");
      Assert (Column (Edge, "absent") = 0, "absent column");
      Assert (Number ("-", 1).Kind = Missing, "absent number");
      Assert (Number ("NaN", 1).Kind = Not_A_Number, "NaN");
      Assert (Number ("+inf", 1).Kind = Plus_Infinity, "infinity");
      Assert (Number ("-inf", 1).Kind = Minus_Infinity, "minus infinity");
      begin
         declare
            Bad : constant Table := Parse ("a" & ASCII.LF & "b" & ASCII.HT);
         begin
            Assert (Bad.Rows.Is_Empty, "bad row accepted");
         end;
         Assert (False, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 2") > 0,
              "bad row names its line");
      end;
      begin
         Assert (Finite_Number ("bad", 7) = 0.0, "bad number accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 7") > 0,
              "bad number names its line");
      end;
   end Fixture_Checks;

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Version_In (Path : String) return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            First : constant Positive := Line'First;
            Last  : constant Natural := First + Prefix'Length - 1;
         begin
            if Line'Length > Prefix'Length and then Line (First .. Last)
              = Prefix
            then
               Ada.Text_IO.Close (File);
               return Line (Last + 1 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   exception
      when Ada.Text_IO.Name_Error =>
         return "";
   end Version_In;

   function Cargo_Version return String is
      Here : constant String := Version_In ("Cargo.toml");
      Up   : constant String := Version_In ("../Cargo.toml");
   begin
      return (if Here /= "" then Here else Up);
   end Cargo_Version;

   generic
      type Real is digits <>;
   procedure Check_Constants;

   generic
      type Real is digits <>;
   procedure Check_Math;

   procedure Check_Math is
      use Fixture_Reader;
      use type Ada.Containers.Count_Type;
      package Helpers is new Ricemath_Steam.Generic_Float (Real);
      package Replay is new Fixture_Replay (Real);
      Data : Table := Read
        (if Helpers.Mantissa_Digits = 53 then "tests/fixtures/values.tsv"
         else "tests/fixtures/values_f32.tsv");
      Counts : Replay.Report;
      Current : constant Positive := 1;
      Corrupt : Boolean := False;
      function Evaluate
        (Args : Replay.Arguments; Field : String)
         return Replay.Values.Real_Result;
      function Evaluate
        (Args : Replay.Arguments; Field : String)
         return Replay.Values.Real_Result
      is
         pragma Unreferenced (Field);
         R : constant Row := Data.Rows (Current);
         O : constant Long_Float := Finite_Number (Fixture_Reader.Field
           (R, 5), R.Line);
      begin
         for A of Args loop
            if A.Kind = Finite then
               Assert (A.Value = Helpers.To_F64
                 (Helpers.From_F64 (A.Value)), "arguments rounded");
            end if;
         end loop;
         return (Ok => True, Value => Helpers.From_F64
           (if Corrupt then O + 1.0 else O));
      end Evaluate;
   begin
      --  Given each fixture, when read, then its count matches the Go reader.
      Assert (Natural (Data.Rows.Length) = 5960, "Go fixture row count");
      --  Given fixture inputs, when math identities run, then row bounds hold.
      for R of Data.Rows loop
         declare
            Arg : constant Numeric := Number (Field (R, 2), R.Line);
         begin
            if Arg.Kind = Finite and then Arg.Value > 0.0 then
               declare
                  X : constant Long_Float := Arg.Value;
                  Bound : constant Long_Float := 16.0 * Helpers.Epsilon * X;
               begin
                  Assert (abs (Helpers.Exp (Helpers.Log (X)) - X) <= Bound,
                    "exp and log tolerance");
                  Assert (abs (Helpers.Sqrt (X * X) - X) <= Bound, "sqrt");
                  Assert (abs (Helpers.Pow (X, 1.5) / X - Helpers.Sqrt (X))
                    <= Bound, "power tolerance");
               end;
            end if;
         end;
      end loop;
      --  Given oracle results, when replayed, then wrong results fail.
      Data.Rows.Delete (2, Data.Rows.Length - 1);
      Replay.Run
        (Data, Field (Data.Rows (Current), 1), Evaluate'Access, Counts);
      Assert (Counts.Rows = 1, "replay count");
      Corrupt := True;
      begin
         Replay.Run
           (Data, Field (Data.Rows (Current), 1), Evaluate'Access, Counts);
         Assert (False, "wrong result accepted");
      exception
         when Replay.Replay_Error => null;
      end;
   end Check_Math;

   procedure Check_Constants is
      package State_Types is new Ricemath_Steam.Generic_State (Real);
      use Ricemath_Steam;
      package Helpers is new Ricemath_Steam.Generic_Float (Real);
      procedure Math_Checks is new Check_Math (Real);
      S : constant State_Types.State :=
        (others => Real (Cargo_Version'Length));
   begin
      Assert (Version = Cargo_Version, "Version equals Cargo.toml");
      Assert (Cargo_Version'Length > 0, "Cargo.toml version found");
      Assert
        (Batch_Kernel = Ada.Strings.Fixed.Trim ("scalar ", Ada.Strings.Both),
         "batch kernel name");
      --  Given Go conversion inputs, when converted, then values agree.
      Assert (abs (Helpers.To_F64 (Helpers.From_F64 (0.1)) - 0.1)
        <= Helpers.Epsilon * 0.1, "rounded conversion");
      Assert (Helpers.To_F64 (Real (0.5)) = 0.5, "exact widening");
      Assert (Helpers.Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Assert (Helpers.Epsilon = 2.0 ** (1 - Real'Machine_Mantissa),
        "epsilon");
      Assert (Helpers.Is_Finite (Real'Last), "finite upper bound");
      Assert (Helpers.To_F64 (Helpers.From_F64
        (1.0 + Helpers.Epsilon / 2.0)) = 1.0, "even midpoint");
      Assert (Helpers.To_F64 (Helpers.From_F64
        (1.0 + 1.5 * Helpers.Epsilon)) = 1.0 + 2.0 * Helpers.Epsilon,
        "odd midpoint");
      Assert (Helpers.Sqrt (4.0) = 2.0, "sqrt");
      Assert (Helpers.Log (1.0) = 0.0, "log");
      Assert (Helpers.Exp (0.0) = 1.0, "exp");
      Assert (Helpers.Pow (2.0, 3.0) = 8.0, "power");
      Assert (S.W = Real (Cargo_Version'Length), "state field");
      Math_Checks;
   end Check_Constants;

   procedure Check_Float is new Check_Constants (Float);
   procedure Check_Long_Float is new Check_Constants (Long_Float);

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
   end Run_Float;

   procedure Run_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Long_Float;
   end Run_Long_Float;

   overriding procedure Register_Tests (T : in out Float_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Fixture_Checks'Access, "fixture reader");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Run_Float'Access, "constants for Float");
   end Register_Tests;

   overriding function Name (T : Float_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Constants, Float");
   end Name;

   overriding procedure Register_Tests (T : in out Long_Float_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Run_Long_Float'Access, "constants for Long_Float");
   end Register_Tests;

   overriding function Name
     (T : Long_Float_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Constants, Long_Float");
   end Name;

end Constant_Tests;
