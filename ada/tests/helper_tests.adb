with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Steam.Generic_Float;

package body Helper_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use type Interfaces.Unsigned_32;
   function Wide is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   function Bits is new Ada.Unchecked_Conversion
     (Float, Interfaces.Unsigned_32);
   package Single is new Ricemath_Steam.Generic_Float (Float);
   package Double is new Ricemath_Steam.Generic_Float (Long_Float);

   procedure Tables (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Edges (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Conversions (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay_Checks (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Equal (Got, Want : Long_Float);
   procedure Equal (Got, Want : Long_Float) is
   begin
      Assert (Got = Want, "constant matches Rust");
   end Equal;
   procedure Write (Path, Text : String);
   procedure Write (Path, Text : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      for C of Text loop
         Ada.Text_IO.Put (File, (if C = '|' then ASCII.HT else C));
      end loop;
      Ada.Text_IO.Close (File);
   end Write;

   procedure Tables (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Is_Single in Boolean loop
         declare
            Data : constant Table := Read ("tests/fixtures/values" &
              (if Is_Single then "_f32" else "") & ".tsv");
         begin
            Assert (Natural (Data.Rows.Length) = 5960, "Go reader row count");
            Assert (Natural (Data.Columns.Length) = 11, "column count");
            Assert (Column (Data, "function") = 1, "function column");
            Assert (Column (Data, "group") = 11, "group column");
            Assert (Column (Data, "absent") = 0, "absent column");
         end;
      end loop;
   end Tables;

   procedure Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : Table;
   begin
      Write ("ada/obj/reader-edge.tsv", "# comment" & ASCII.CR & ASCII.LF
        & "a|b" & ASCII.CR & ASCII.LF & "1|" & ASCII.CR & ASCII.LF);
      Data := Read ("ada/obj/reader-edge.tsv");
      Assert (Data.Rows.First_Element.Element (2) = "", "empty field");
      Assert (not Number ("-").Present, "absent number");
      Assert (Number ("1.25").Value = 1.25, "decimal number");
      Assert (not Double.Is_Finite (Number ("nan").Value), "NaN");
      Assert (not Double.Is_Finite (Number ("inf").Value), "infinity");
      Assert (Number ("-inf").Value < 0.0, "negative infinity");
      Write ("ada/obj/reader-edge.tsv",
             "# comment" & ASCII.LF & "a|b" & ASCII.LF & "1" & ASCII.LF);
      begin
         Data := Read ("ada/obj/reader-edge.tsv");
         Assert (False, "bad width accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 3") > 0,
              "bad row names its physical line");
      end;
   end Edges;

   procedure Conversions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check_Bits
        (Input : Long_Float; Expected : Interfaces.Unsigned_32);
      procedure Check_Bits
        (Input : Long_Float; Expected : Interfaces.Unsigned_32) is
      begin
         Assert (Bits (Single.From_F64 (Input)) = Expected,
                 "binary32 result bits match Rust rounding");
      end Check_Bits;
   begin
      Equal (Long_Float (Single.Mantissa_Digits), 24.0);
      Equal (Long_Float (Double.Mantissa_Digits), 53.0);
      Equal (Long_Float (Single.Epsilon), 2.0 ** (-23));
      Equal (Double.Epsilon, 2.0 ** (-52));
      Assert (Single.From_F64 (1.0 + 2.0 ** (-24)) = 1.0,
              "halfway rounds to even");
      Assert (Single.From_F64 (1.0 + 3.0 * 2.0 ** (-24)) =
              1.0 + 2.0 ** (-22), "odd halfway rounds up");
      Assert (Single.To_F64 (0.5) = 0.5, "exact widening");
      Assert (Double.From_F64 (0.1) = 0.1, "identity conversion");
      Check_Bits (Wide (16#8000_0000_0000_0000#), 16#8000_0000#);
      Check_Bits (2.0 ** (-149), 1);
      Check_Bits (2.0 ** (-150), 0);
      Check_Bits (3.0 * 2.0 ** (-150), 2);
      Check_Bits (2.0 ** 128, 16#7F80_0000#);
      Check_Bits (Wide (16#7FF0_0000_0000_0000#), 16#7F80_0000#);
      Check_Bits (Wide (16#FFF0_0000_0000_0000#), 16#FF80_0000#);
      Check_Bits (Wide (16#7FF0_0000_2000_0000#), 16#7FC0_0001#);
   end Conversions;

   procedure Replay_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Identity
        (Args : Argument_Array; Field : String) return Evaluation is
        (if Field = "" then (True, Args (1))
         else (False, Ada.Strings.Unbounded.To_Unbounded_String ("field")));
      procedure Run is new Replay (Long_Float, Identity);
      Data : Table;
      Stats : Report;
      procedure Reject (Row, Col : Positive; Text : String);
      procedure Reject (Row, Col : Positive; Text : String) is
         Saved : constant Fields.Vector := Data.Rows (Row);
         Bad : Fields.Vector := Saved;
      begin
         Bad.Replace_Element (Col, Text);
         Data.Rows.Replace_Element (Row, Bad);
         begin
            Run (Data, "identity", Stats);
            Assert (False, "wrong output accepted");
         exception
            when Fixture_Error => null;
         end;
         Data.Rows.Replace_Element (Row, Saved);
      end Reject;
   begin
      Write ("ada/obj/replay-edge.tsv",
        "function|a1|a2|error|o|scale|k|t|tp|mono|group" & ASCII.LF &
        "identity|1|-|-|1|1|16|1|0|up|a" & ASCII.LF &
        "identity|2|-|-|2|2|16|-|-|up|a" & ASCII.LF);
      Data := Read ("ada/obj/replay-edge.tsv");
      Run (Data, "identity", Stats);
      Assert (Stats.Rows = 2 and Stats.T_Rows = 1, "replay counts");
      Reject (1, 5, "3");  --  Route O.
      Reject (1, 8, "3");  --  Route T.
      Reject (2, 10, "down");  --  Route P.
      Reject (1, 4, "InvalidInput:p");
      Reject (1, 2, "nan");
   end Replay_Checks;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Replay_Checks'Access, "replay rejects wrong values");
      Register_Routine (T, Tables'Access, "fixture row counts equal Go");
      Register_Routine (T, Edges'Access, "reader edges and line errors");
      Register_Routine (T, Conversions'Access, "Float conversions");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture and float helpers");
   end Name;
end Helper_Tests;
