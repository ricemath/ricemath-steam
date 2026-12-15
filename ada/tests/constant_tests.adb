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

   procedure Replay_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Replay is new Fixture_Replay (Long_Float);
      Data : Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Counts : Replay.Report;
      Mode : Natural := 0;
      P_Text : aliased constant String := "p";
      Why : aliased constant String := "test";
      function Evaluate
        (Args : Replay.Arguments; Field : String)
         return Replay.Values.Real_Result;
      function Evaluate
        (Args : Replay.Arguments; Field : String)
         return Replay.Values.Real_Result
      is
         pragma Unreferenced (Args, Field);
      begin
         if Mode = 2 then
            return (Ok => False, Failure =>
              Ricemath_Steam.Errors.Invalid_Input_Error
                (P_Text'Access, Why'Access));
         end if;
         return (Ok => True, Value => (if Mode = 1 then 0.0 else 1.0));
      end Evaluate;
      procedure More_Checks;
      procedure More_Checks is
      begin
      Mode := 0;
      --  An exact oracle match must still fail an incorrect release value.
      Data.Rows (1).Fields.Replace_Element (8,
        Ada.Strings.Unbounded.To_Unbounded_String ("0"));
      Data.Rows (1).Fields.Replace_Element (9,
        Ada.Strings.Unbounded.To_Unbounded_String ("0"));
      begin
         Replay.Run (Data, "unit", Evaluate'Access, Counts);
         Assert (False, "wrong route T accepted");
      exception
         when Replay.Replay_Error => null;
      end;
      Data.Rows (1).Fields.Replace_Element (8,
        Ada.Strings.Unbounded.To_Unbounded_String ("1"));
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.T_Rows = 1, "route T count");
      Data.Rows (1).Fields.Replace_Element (4,
        Ada.Strings.Unbounded.To_Unbounded_String ("InvalidInput:p"));
      begin
         Replay.Run (Data, "unit", Evaluate'Access, Counts);
         Assert (False, "missing error accepted");
      exception
         when Replay.Replay_Error => null;
      end;
      Mode := 2;
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Error_Rows = 1, "expected error count");
      begin
         Replay.Run (Data, "absent", Evaluate'Access, Counts);
         Assert (False, "empty replay accepted");
      exception
         when Replay.Replay_Error => null;
      end;
      end More_Checks;
   begin
      --  Given fixture rows, when replayed, then O, T and P reject errors.
      declare
         R : constant Fixture_Reader.Row := Data.Rows.First_Element;
      begin
         Data.Rows.Clear;
         Data.Rows.Append (R);
      end;
      Data.Rows (1).Fields.Replace_Element (1,
        Ada.Strings.Unbounded.To_Unbounded_String ("unit"));
      for C in 4 .. 11 loop
         Data.Rows (1).Fields.Replace_Element (C,
           Ada.Strings.Unbounded.To_Unbounded_String ("-"));
      end loop;
      for C in 5 .. 7 loop
         Data.Rows (1).Fields.Replace_Element (C,
           Ada.Strings.Unbounded.To_Unbounded_String ("1"));
      end loop;
      Replay.Run (Data, "unit", Evaluate'Access, Counts);
      Assert (Counts.Rows = 1, "replay row count");
      Mode := 1;
      begin
         Replay.Run (Data, "unit", Evaluate'Access, Counts);
         Assert (False, "wrong oracle result accepted");
      exception
         when Replay.Replay_Error => null;
      end;
      More_Checks;
   end Replay_Checks;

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

   procedure Check_Constants is
      package State_Types is new Ricemath_Steam.Generic_State (Real);
      use Ricemath_Steam;
      package Helpers is new Ricemath_Steam.Generic_Float (Real);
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
      Assert (Helpers.Sqrt (4.0) = 2.0, "sqrt");
      Assert (Helpers.Log (1.0) = 0.0, "log");
      Assert (Helpers.Exp (0.0) = 1.0, "exp");
      Assert (Helpers.Pow (2.0, 3.0) = 8.0, "power");
      Assert (S.W = Real (Cargo_Version'Length), "state field");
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
        (T, Replay_Checks'Access, "replay guards");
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
