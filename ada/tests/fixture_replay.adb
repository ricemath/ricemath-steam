with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Strings.Fixed;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Errors;

package body Fixture_Replay is
   use Fixture_Reader;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   type Previous is record
      Y, Bound : Long_Float;
   end record;
   package Groups is new Ada.Containers.Indefinite_Hashed_Maps
     (String, Previous, Ada.Strings.Hash, "=");

   function Error_Text (E : Ricemath_Steam.Errors.Error) return String;
   function Error_Text (E : Ricemath_Steam.Errors.Error) return String is
   begin
      case E.Kind is
         when Ricemath_Steam.Invalid_Input =>
            return "InvalidInput:" & E.Name.all;
         when Ricemath_Steam.Out_Of_Range =>
            return "OutOfRange:" & E.Name.all;
         when Ricemath_Steam.No_Value => return "NoValue";
      end case;
   end Error_Text;

   procedure Check_Row
     (R : Row; Field_Name : String;
      Evaluate : not null access function
        (Args : Arguments; Field : String) return Values.Real_Result;
      Last : in out Groups.Map; Counts : in out Report;
      Failures : in out Natural);
   procedure Check_Row
     (R : Row; Field_Name : String;
      Evaluate : not null access function
        (Args : Arguments; Field : String) return Values.Real_Result;
      Last : in out Groups.Map; Counts : in out Report;
      Failures : in out Natural)
   is
      function N (Index : Positive) return Long_Float is
        (Finite_Number (Field (R, Index), R.Line));
      Args : Arguments (1 .. 2);
      Length : Natural := 0;
      Got : Values.Real_Result := (Ok => True, Value => 0.0);
      Y, Bound : Long_Float;
      Group : constant String := Field (R, 11);
      procedure Check (Condition : Boolean);
      procedure Check (Condition : Boolean) is
      begin
         if not Condition then
            Failures := Failures + 1;
         end if;
      end Check;
   begin
      Counts.Rows := Counts.Rows + 1;
      for I in 2 .. 3 loop
         declare
            Arg : constant Numeric := Number (Field (R, I), R.Line);
         begin
            if Arg.Kind /= Missing then
               Length := Length + 1;
               Args (Length) := Arg;
               if Arg.Kind = Finite then
                  Args (Length).Value := Floats.To_F64
                    (Floats.From_F64 (Arg.Value));
               end if;
            end if;
         end;
      end loop;
      Got := Evaluate (Args (1 .. Length), Field_Name);
      if Field (R, 4) /= "-" then
         Counts.Error_Rows := Counts.Error_Rows + 1;
         Check (not Got.Ok and then
           Error_Text (Got.Failure) = Field (R, 4));
         return;
      end if;
      Check (Got.Ok);
      if not Got.Ok then
         return;
      end if;
      Y := Floats.To_F64 (Got.Value);
      Bound := N (7) * Floats.Epsilon * N (6);
      Check (abs (Y - N (5)) <= Bound);
      if Field (R, 8) /= "-" and then Field (R, 9) /= "-" then
         Counts.T_Rows := Counts.T_Rows + 1;
         Check (abs (Y - N (8)) <= Bound + N (9));
      end if;
      if Field (R, 10) /= "-" then
         if Last.Contains (Group) then
            declare
               Old : constant Previous := Last (Group);
               Step : constant Long_Float :=
                 (if Field (R, 10) = "up" then Y - Old.Y else Old.Y - Y);
            begin
               Check (-Step <= 2.0 * Long_Float'Max (Bound, Old.Bound));
            end;
         end if;
         Last.Include (Group, (Y, Bound));
      end if;
   end Check_Row;

   procedure Run
     (Data : Table; Function_Name : String;
      Evaluate : not null access function
        (Args : Arguments; Field : String) return Values.Real_Result;
      Counts : out Report)
   is
      Last : Groups.Map;
      Failures : Natural := 0;
   begin
      Counts := (others => 0);
      for R of Data.Rows loop
         declare
            Key : constant String := Field (R, 1);
            Prefix : constant String := Function_Name & ".";
         begin
            if Key = Function_Name then
               Check_Row (R, "", Evaluate, Last, Counts, Failures);
            elsif Ada.Strings.Fixed.Index (Key, Prefix) = 1 then
               Check_Row
                 (R, Key (Prefix'Length + 1 .. Key'Last),
                  Evaluate, Last, Counts, Failures);
            end if;
         end;
      end loop;
      if Counts.Rows = 0 or else Failures > 0 then
         raise Replay_Error with Function_Name & ": failed rows:" &
           Failures'Image & "; matched rows:" & Counts.Rows'Image;
      end if;
   end Run;
end Fixture_Replay;
