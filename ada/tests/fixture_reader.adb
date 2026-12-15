with Ada.Strings.Unbounded;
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
   function Split
     (Line : String; Separator : Character := ASCII.HT)
      return Strings.Vector;
   function Split
     (Line : String; Separator : Character := ASCII.HT)
      return Strings.Vector
   is
      Result : Strings.Vector;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Separator then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;
   function Parse (Text : String) return Table is
      Result : Table;
      Lines : constant Strings.Vector := Split (Text, ASCII.LF);
   begin
      for I in Lines.First_Index .. Lines.Last_Index loop
         declare
            Raw : constant String := Lines (I);
            Tail : constant Integer := Raw'Last -
              Boolean'Pos (Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR);
            Line : constant String := Raw (Raw'First .. Tail);
         begin
            if (I = Lines.Last_Index and then Raw = "" and then I > 1)
              or else (Line'Length > 0 and then Line (Line'First) = '#')
            then
               null;
            elsif Result.Columns.Is_Empty then
               if Line = "" then
                  Fail (I, "empty header");
               end if;
               Result.Columns := Split (Line);
            else
               declare
                  Fields : constant Strings.Vector := Split (Line);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     Fail (I, "wrong number of fields");
                  end if;
                  Result.Rows.Append (Row'(I, Fields));
               end;
            end if;
         end;
      end loop;
      if Result.Columns.Is_Empty then
         Fail (Positive (Lines.Length), "no header");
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
         if Data.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;
   function Field (Data : Row; Index : Positive) return String is
     (Data.Fields (Index));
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
