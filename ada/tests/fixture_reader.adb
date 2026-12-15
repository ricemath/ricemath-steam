with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   procedure Fail (Line : Positive; Reason : String) with No_Return;
   procedure Fail (Line : Positive; Reason : String) is
   begin
      raise Fixture_Error with "fixture line " &
        Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Both) & ": " & Reason;
   end Fail;

   function Split (Line : String) return Strings.Vector;
   function Split (Line : String) return Strings.Vector is
      Result : Strings.Vector;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (To_Unbounded_String (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   function Parse (Text : String) return Table is
      Result : Table;
      First : Positive := Text'First;
      Line_Number : Positive := 1;
      procedure Add_Line (Last : Integer);
      procedure Add_Line (Last : Integer) is
         Tail : Integer := Last;
      begin
         if Tail >= First and then Text (Tail) = ASCII.CR then
            Tail := Tail - 1;
         end if;
         if Tail >= First and then Text (First) = '#' then
            return;
         end if;
         declare
            Fields : constant Strings.Vector := Split (Text (First .. Tail));
         begin
            if Result.Columns.Is_Empty then
               if Tail < First then
                  Fail (Line_Number, "empty header");
               end if;
               Result.Columns := Fields;
            elsif Fields.Length /= Result.Columns.Length then
               Fail (Line_Number, "wrong number of fields");
            else
               Result.Rows.Append (Row'(Line_Number, Fields));
            end if;
         end;
      end Add_Line;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Add_Line (I - 1);
            First := I + 1;
            Line_Number := Line_Number + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Add_Line (Text'Last);
      end if;
      if Result.Columns.Is_Empty then
         Fail (Line_Number, "no header");
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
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
         if To_String (Data.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (Data : Row; Index : Positive) return String is
     (To_String (Data.Fields (Index)));

   function Number (Text : String; Line : Positive) return Numeric is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Text = "-" then
         return (Kind => Missing);
      elsif Lower = "nan" then
         return (Kind => Not_A_Number);
      elsif Lower = "inf" or else Lower = "+inf" then
         return (Kind => Plus_Infinity);
      elsif Lower = "-inf" then
         return (Kind => Minus_Infinity);
      end if;
      return (Finite, Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         Fail (Line, "bad number: " & Text);
   end Number;
   function Finite_Number (Text : String; Line : Positive) return Long_Float
   is
      Parsed : constant Numeric := Number (Text, Line);
   begin
      if Parsed.Kind /= Finite then
         Fail (Line, "expected a finite number: " & Text);
      end if;
      return Parsed.Value;
   end Finite_Number;
end Fixture_Reader;
