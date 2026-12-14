with Ada.Characters.Handling;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Steam.Generic_Float;

package body Fixture_Support is
   use type Ada.Containers.Count_Type;
   function Wide is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   function Split (Line : String) return Fields.Vector;
   function Split (Line : String) return Fields.Vector is
      Result : Fields.Vector;
      Start : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Result : Table;
      Line_Number : Natural := 0;
      Header : Boolean := False;
      function At_Line return String is
        (Path & ": line " & Ada.Strings.Fixed.Trim
           (Line_Number'Image, Ada.Strings.Both));
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural := Raw'Last -
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then 1 else 0);
            Line : constant String := Raw (Raw'First .. Last);
            Parts : constant Fields.Vector := Split (Line);
         begin
            Line_Number := Line_Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Header then
               if Line = "" then
                  raise Fixture_Error with At_Line & ": empty header";
               end if;
               Result.Columns := Parts;
               Header := True;
            elsif Parts.Length /= Result.Columns.Length then
               raise Fixture_Error with At_Line & ": bad row width";
            else
               Result.Rows.Append (Parts);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Header then
         raise Fixture_Error with At_Line & ": no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (Data : Table; Name : String) return Natural is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Number (Text : String) return Optional_Number is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Text = "-" then
         return (Present => False);
      elsif Lower = "nan" then
         return (True, Wide (16#7FF8_0000_0000_0000#));
      elsif Lower = "inf" or else Lower = "+inf" then
         return (True, Wide (16#7FF0_0000_0000_0000#));
      elsif Lower = "-inf" then
         return (True, Wide (16#FFF0_0000_0000_0000#));
      end if;
      return (True, Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Number;
   type Previous is record
      Group : Ada.Strings.Unbounded.Unbounded_String;
      Value, Bound : Long_Float;
   end record;
   package History is new Ada.Containers.Indefinite_Vectors
     (Positive, Previous);
   procedure Check (Pass : Boolean; Key, Route : String);
   procedure Check (Pass : Boolean; Key, Route : String) is
   begin
      if not Pass then
         raise Fixture_Error with Key & ": failed rows: " & Route;
      end if;
   end Check;
   procedure Compare
     (Row : Fields.Vector; Y, Eps : Long_Float; Key : String;
      Last : in out History.Vector; Stats : in out Report);
   procedure Compare
     (Row : Fields.Vector; Y, Eps : Long_Float; Key : String;
      Last : in out History.Vector; Stats : in out Report) is
      use Ada.Strings.Unbounded;
      Bound : constant Long_Float := Number (Row (7)).Value
        * Eps * Number (Row (6)).Value;
      Group : constant Unbounded_String := To_Unbounded_String (Row (11));
      Found : Boolean := False;
   begin
      Check (abs (Y - Number (Row (5)).Value) <= Bound, Key, "route O");
      if Number (Row (8)).Present and then Number (Row (9)).Present then
         Stats.T_Rows := Stats.T_Rows + 1;
         Check (abs (Y - Number (Row (8)).Value)
                <= Bound + Number (Row (9)).Value, Key, "route T");
      end if;
      if Row (10) = "-" then
         return;
      end if;
      for I in Last.First_Index .. Last.Last_Index loop
         if Last (I).Group = Group then
            declare
               Step : constant Long_Float :=
                 (if Row (10) = "up" then Y - Last (I).Value
                  else Last (I).Value - Y);
            begin
               Check (-Step <= 2.0 * Long_Float'Max
                 (Bound, Last (I).Bound), Key, "route P");
            end;
            Last.Replace_Element (I, (Group, Y, Bound));
            Found := True;
            exit;
         end if;
      end loop;
      if not Found then
         Last.Append (Previous'(Group, Y, Bound));
      end if;
   end Compare;

   procedure Replay (Data : Table; Key : String; Stats : out Report) is
      package Floats is new Ricemath_Steam.Generic_Float (Real);
      Last : History.Vector;

   begin
      Stats := (others => 0);
      Check (Natural (Data.Columns.Length) = 11, Key, "column count");
      Check (Column (Data, "function") = 1
        and then Column (Data, "a1") = 2
        and then Column (Data, "a2") = 3
        and then Column (Data, "error") = 4
        and then Column (Data, "o") = 5
        and then Column (Data, "scale") = 6
        and then Column (Data, "k") = 7
        and then Column (Data, "t") = 8
        and then Column (Data, "tp") = 9
        and then Column (Data, "mono") = 10
        and then Column (Data, "group") = 11, Key, "column names");
      for Row of Data.Rows loop
         declare
            Row_Key : constant String := Row (1);
         begin
            if Row_Key = Key or else
              (Row_Key'Length > Key'Length
               and then Row_Key (1 .. Key'Length + 1) = Key & ".")
            then
               declare
                  Args : Argument_Array (1 .. 2);
                  Count : Natural := 0;
                  Field : constant String :=
                    Row_Key (Key'Length + 2 .. Row_Key'Last);
               begin
                  Stats.Rows := Stats.Rows + 1;
                  for I in 2 .. 3 loop
                     if Number (Row (I)).Present then
                        Count := Count + 1;
                        Args (Count) := Floats.To_F64
                          (Floats.From_F64 (Number (Row (I)).Value));
                     end if;
                  end loop;
                  declare
                     Got : constant Evaluation := Evaluate (Args (1 .. Count),
                                                            Field);
                  begin
                     if Row (4) /= "-" then
                        Stats.Error_Rows := Stats.Error_Rows + 1;
                        Check (not Got.Ok and then
                          Ada.Strings.Unbounded.To_String (Got.Error)
                            = Row (4),
                          Key, "error kind and argument");
                     else
                        Check (Got.Ok, Key, "unexpected error");
                        Compare (Row, Got.Value, Long_Float (Floats.Epsilon),
                                 Key, Last, Stats);
                     end if;
                  end;
               end;
            end if;
         end;
      end loop;
      Check (Stats.Rows > 0, Key, "no rows");
   end Replay;
end Fixture_Support;
