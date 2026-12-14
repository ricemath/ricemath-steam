with Ada.Characters.Handling;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Support is
   use type Ada.Containers.Count_Type;
   function Wide is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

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
end Fixture_Support;
