with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Steam.Generic_State;
with Ricemath_Steam.Generic_Float;
with Fixture_Reader;
with Fixture_Replay;
with Ada.Exceptions;
with Ricemath_Steam.Errors;
with Ada.Strings.Unbounded;

package body Constant_Tests is

   use AUnit.Assertions;

   Prefix : constant String := "version = """;

   function Version_In (Path : String) return String;
   --  The version in the first "version" line of a file, or "".

   function Cargo_Version return String;

   procedure Fixture_Checks (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_Checks (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Fixture_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Tab : constant Character := ASCII.HT;
      A : constant Table := Read ("tests/fixtures/values.tsv");
      B : constant Table := Read ("tests/fixtures/values_f32.tsv");
      Edge : constant Table := Parse
        ("# comment" & ASCII.CR & ASCII.LF & "a" & Tab & "b" & ASCII.LF
         & "3" & Tab & ASCII.CR & ASCII.LF);
   begin
      --  Given both fixtures, when read, then counts match TestFixtureTables.
      Assert (Natural (A.Rows.Length) = 5960, "Go f64 row count");
      Assert (Natural (B.Rows.Length) = 5960, "Go f32 row count");
      Assert (Column (A, "group") = 11, "column lookup");
      Assert (Column (A, "absent") = 0, "absent column");
      Assert (Field (Edge.Rows.First_Element, 2) = "", "empty field");
      Assert (Number ("-", 1).Kind = Missing, "absent number");
      Assert (Number ("nan", 1).Kind = Not_A_Number, "NaN");
      Assert (Number ("inf", 1).Kind = Plus_Infinity, "infinity");
      Assert (Number ("-inf", 1).Kind = Minus_Infinity, "minus infinity");
      Assert (Number ("1.25", 1).Value = 1.25, "Go number value");
      begin
         declare
            Bad : constant Table := Parse
              ("# comment" & ASCII.LF & "a" & Tab & "b" & ASCII.LF
               & "1" & ASCII.LF);
         begin
            Assert (Bad.Rows.Is_Empty, "bad row accepted");
         end;
         Assert (False, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 3") > 0,
              "bad row names its line");
      end;
      begin
         declare
            Bad : constant Numeric := Number ("bad", 7);
         begin
            Assert (Bad.Kind = Missing, "bad number accepted");
         end;
         Assert (False, "bad number accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 7") > 0,
              "bad number names its line");
      end;
   end Fixture_Checks;

   procedure Reader_Edges (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reader_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      procedure Reject_Text (Text : String);
      procedure Reject_Text (Text : String) is
      begin
         declare
            Data : constant Table := Parse (Text);
         begin
            Assert (Data.Rows.Is_Empty, "malformed text accepted");
         end;
         Assert (False, "malformed text accepted");
      exception
         when Fixture_Error => null;
      end Reject_Text;
      Data : constant Table := Parse ("a" & ASCII.LF & "tail");
   begin
      --  Given malformed tables, when read, then the reader rejects them.
      Reject_Text ("");
      Reject_Text ("# comment" & ASCII.LF);
      Reject_Text (ASCII.LF & "a");
      Reject_Text ("a" & ASCII.LF & "b" & ASCII.HT & "c");
      Assert (Field (Data.Rows.First_Element, 1) = "tail",
        "no final newline");
      Assert (Number ("NaN", 1).Kind = Not_A_Number, "mixed-case NaN");
      Assert (Number ("+inf", 1).Kind = Plus_Infinity, "positive infinity");
      begin
         declare
            Bad : constant Long_Float := Finite_Number ("-", 9);
         begin
            Assert (Bad = 0.0, "missing required number accepted");
         end;
         Assert (False, "missing required number accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 9") > 0,
              "missing required number names its line");
      end;
   end Reader_Edges;

   package Replay is new Fixture_Replay (Long_Float);
   Mode : Natural := 0;
   P_Text : aliased constant String := "p";
   Why : aliased constant String := "test";
   procedure Monotonic_Checks
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Evaluate
     (Args : Replay.Arguments; Field : String)
      return Replay.Values.Real_Result;
   function Evaluate
     (Args : Replay.Arguments; Field : String)
      return Replay.Values.Real_Result
   is
      pragma Unreferenced (Field);
   begin
      if Mode = 2 then
         return (Ok => False, Failure =>
           Ricemath_Steam.Errors.Invalid_Input_Error
             (P_Text'Access, Why'Access));
      end if;
      return (Ok => True, Value =>
        (if Mode = 3 then Args (1).Value
         elsif Mode = 1 then 0.0 else 1.0));
   end Evaluate;

   procedure Set_Field
     (Data : in out Fixture_Reader.Table; C : Positive; Text : String);
   procedure Set_Field
     (Data : in out Fixture_Reader.Table; C : Positive; Text : String) is
   begin
      Data.Rows (1).Fields.Replace_Element
        (C, Ada.Strings.Unbounded.To_Unbounded_String (Text));
   end Set_Field;

   procedure Reject (Data : Fixture_Reader.Table; Key : String := "unit");
   procedure Reject (Data : Fixture_Reader.Table; Key : String := "unit") is
      Counts : Replay.Report;
   begin
      Replay.Run (Data, Key, Evaluate'Access, Counts);
      Assert (False, "wrong replay accepted");
   exception
      when Replay.Replay_Error => null;
   end Reject;

   function Unit_Table return Fixture_Reader.Table;
   function Unit_Table return Fixture_Reader.Table is
      Data : Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      R : constant Fixture_Reader.Row := Data.Rows.First_Element;
   begin
      Data.Rows.Clear;
      Data.Rows.Append (R);
      Set_Field (Data, 1, "unit");
      for C in 4 .. 11 loop
         Set_Field (Data, C, "-");
      end loop;
      for C in 5 .. 7 loop
         Set_Field (Data, C, "1");
      end loop;
      return Data;
   end Unit_Table;

   procedure Replay_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : Fixture_Reader.Table := Unit_Table;
      Counts : Replay.Report;
   begin
      --  Given rows, when replayed, then O, T and errors are checked.
      Mode := 0;
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 1, "replay row count");
      Mode := 1;
      Reject (Data);
      Mode := 0;
      Set_Field (Data, 8, "0");
      Set_Field (Data, 9, "0");
      Reject (Data);
      Set_Field (Data, 8, "1");
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.T_Rows = 1, "route T count");
      Set_Field (Data, 4, "InvalidInput:p");
      Reject (Data);
      Mode := 2;
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Error_Rows = 1, "expected error count");
      Set_Field (Data, 4, "InvalidInput:t");
      Reject (Data);
      Set_Field (Data, 4, "OutOfRange:p");
      Reject (Data);
      Set_Field (Data, 4, "NoValue");
      Reject (Data);
      Reject (Data, "absent");
      Set_Field (Data, 4, "-");
      Mode := 0;
      Set_Field (Data, 1, "unit.v");
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 1, "state field selected");
      Set_Field (Data, 1, "unit_extra");
      Reject (Data);
   end Replay_Checks;

   procedure Monotonic_Checks
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Data : Fixture_Reader.Table := Unit_Table;
      Counts : Replay.Report;
   begin
      --  Given exact O matches, when the direction reverses, then P fails.
      Mode := 3;
      Set_Field (Data, 2, "2");
      Set_Field (Data, 5, "2");
      Set_Field (Data, 10, "up");
      Set_Field (Data, 11, "group");
      Data.Rows.Append (Data.Rows.First_Element);
      Set_Field (Data, 2, "1");
      Set_Field (Data, 5, "1");
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 2, "increasing group");
      Set_Field (Data, 2, "3");
      Set_Field (Data, 5, "3");
      Reject (Data);
      Set_Field (Data, 10, "down");
      Data.Rows (2).Fields.Replace_Element
        (10, Ada.Strings.Unbounded.To_Unbounded_String ("down"));
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 2, "decreasing group");
      Set_Field (Data, 2, "1");
      Set_Field (Data, 5, "1");
      Reject (Data);
      Set_Field (Data, 11, "independent");
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 2, "independent groups");
      Set_Field (Data, 2, "2");
      Set_Field (Data, 5, "2");
      Set_Field (Data, 6, "0");
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 2, "zero scale exact match");
      Mode := 0;
      Reject (Data);
   end Monotonic_Checks;

   procedure Single_Replay_Checks
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Single_Replay_Checks
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package Single is new Fixture_Replay (Float);
      Data : Fixture_Reader.Table := Unit_Table;
      Counts : Single.Report;
      function Rounded
        (Args : Single.Arguments; Field : String)
         return Single.Values.Real_Result;
      function Rounded
        (Args : Single.Arguments; Field : String)
         return Single.Values.Real_Result
      is
         pragma Unreferenced (Field);
      begin
         Assert (Args (1).Value = 1.0, "arguments rounded to Float");
         return (Ok => True, Value => 1.0);
      end Rounded;
   begin
      --  Given f32 rows, when replayed, then bounds use the f32 epsilon.
      Set_Field (Data, 2, Long_Float'Image (1.0 + 2.0 ** (-25)));
      Set_Field (Data, 5, Long_Float'Image (1.0 + 2.0 ** (-25)));
      Single.Run (Data, "unit", Rounded'Access, Counts);
      Assert (Counts.Rows = 1, "f32 replay");
      Mode := 0;
      Reject (Data);
   end Single_Replay_Checks;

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
      package Helpers is new Ricemath_Steam.Generic_Float (Real);
      Data : constant Fixture_Reader.Table := Fixture_Reader.Read
        (if Helpers.Mantissa_Digits = 53 then "tests/fixtures/values.tsv"
         else "tests/fixtures/values_f32.tsv");
      Checked : Natural := 0;
   begin
      --  Given fixture inputs, when math identities run, then bounds hold.
      for R of Data.Rows loop
         declare
            use Fixture_Reader;
            Arg : constant Numeric := Number (Field (R, 2), R.Line);
         begin
            if Arg.Kind = Finite and then Arg.Value > 0.0
              and then Field (R, 4) = "-"
            then
               declare
                  X : constant Long_Float := Arg.Value;
                  Bound : constant Long_Float :=
                    Number (Field (R, 7), R.Line).Value * Helpers.Epsilon * X;
               begin
                  Assert (abs (Helpers.Exp (Helpers.Log (X)) - X) <= Bound,
                    "exp and log fixture tolerance");
                  Assert (abs (Helpers.Sqrt (X * X) - X) <= Bound,
                    "sqrt fixture tolerance");
                  Assert (abs (Helpers.Pow (X, 1.5) / X - Helpers.Sqrt (X))
                    <= Bound, "power fixture tolerance");
                  Checked := Checked + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Checked > 0, "math inputs checked");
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
        (T, Reader_Edges'Access, "reader edges");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay_Checks'Access, "replay guards");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Monotonic_Checks'Access, "monotonic guards");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Single_Replay_Checks'Access, "f32 replay");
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
