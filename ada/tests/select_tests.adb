with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Ricemath_Steam.Errors;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region5;

package body Select_Tests is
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
      package Sel is new Generic_Select (Real);
      package Replay is new Fixture_Replay (Real);
      use Fixture_Reader;
      use type Strings.Vector;
      Wide : constant Boolean := Real'Machine_Mantissa = 53;
      function Convert (A : Numeric; Nan, Pos_Inf, Neg_Inf : Real)
        return Real is
        (case A.Kind is
           when Finite => Real (A.Value), when Not_A_Number => Nan,
           when Plus_Infinity => Pos_Inf, when Minus_Infinity => Neg_Inf,
           when Missing => 0.0);
      procedure Properties;
      procedure Properties is
         type Points is array (Positive range <>) of Real;
         A, B : Sel.Core.Values.State_Result;
      begin
         --  Given saturation states, when built, then p and t agree.
         for T of Points'[300.0, 450.0, 600.0] loop
            A := Sel.Saturated_Liquid (T);
            B := Sel.Saturated_Vapor (T);
            Assert (A.Ok and then B.Ok and then A.Value.P = B.Value.P
              and then A.Value.T = B.Value.T and then A.Value.H < B.Value.H,
              "saturated phase agreement");
         end loop;
         --  Given region limits, when checked, then the input name holds.
         Assert (Sel.State_Pt (50.0, 700.0).Failure.Name.all = "p",
                 "region three needs density");
         Assert (Sel.Region_Of (60.0, 1500.0).Failure.Name.all = "p",
                 "hot pressure limit");
         Assert (Sel.Saturated_Liquid (630.0).Failure.Name.all = "t",
                 "saturation limit");
      end Properties;
      procedure Rust_Properties;
      procedure Rust_Properties is
         package R1 is new Generic_Region1 (Real);
         package R2 is new Generic_Region2 (Real);
         package R5 is new Generic_Region5 (Real);
         use type Sel.Core.Values.State;
         A, B : Sel.Core.Values.State_Result;
      begin
         --  Given each supported region, when selected, then all fields agree.
         A := Sel.State_Pt (3.0, 300.0);
         declare
            D : constant R1.Core.Values.State := R1.Region1 (3.0, 300.0).Value;
         begin
            B := (True, (D.P, D.T, D.Rho, D.V, D.U, D.H,
                         D.S, D.Cp, D.Cv, D.W));
         end;
         Assert (A.Ok and then A.Value = B.Value, "direct region one");
         A := Sel.State_Pt (0.1, 500.0);
         declare
            D : constant R2.Core.Values.State := R2.Region2 (0.1, 500.0).Value;
         begin
            B := (True, (D.P, D.T, D.Rho, D.V, D.U, D.H,
                         D.S, D.Cp, D.Cv, D.W));
         end;
         Assert (A.Ok and then A.Value = B.Value, "direct region two");
         A := Sel.State_Pt (0.5, 1500.0);
         declare
            D : constant R5.Core.Values.State :=
              R5.Region5 (0.5, 1500.0).Value;
         begin
            B := (True, (D.P, D.T, D.Rho, D.V, D.U, D.H,
                         D.S, D.Cp, D.Cv, D.W));
         end;
         Assert (A.Ok and then A.Value = B.Value, "direct region five");
      end Rust_Properties;
      Nan, Pos_Inf, Neg_Inf : Real := 0.0;
      Current : Positive := 1;
      Keys : constant Strings.Vector := Strings.To_Vector ("region_of", 1)
        & "state_pt" & "saturated_liquid" & "saturated_vapor";
      Counts : Replay.Report;
      function Evaluate (Args : Replay.Arguments; Field : String)
        return Replay.Values.Real_Result;
      function Evaluate (Args : Replay.Arguments; Field : String)
        return Replay.Values.Real_Result
      is
         Key : constant String := Keys.Element (Current);
         A : constant Real := Convert (Args (1), Nan, Pos_Inf, Neg_Inf);
         B : constant Real := (if Args'Length = 2 then
           Convert (Args (2), Nan, Pos_Inf, Neg_Inf) else 0.0);
         S : Sel.Core.Values.State_Result;
      begin
         if Key = "region_of" then
            declare
               R : constant Sel.Region_Result := Sel.Region_Of (A, B);
            begin
               return (if R.Ok then (True,
                 (case R.Value is when Sel.One => 1.0,
                  when Sel.Two => 2.0, when Sel.Three => 3.0,
                  when Sel.Five => 5.0))
                 else (False, R.Failure));
            end;
         end if;
         S := (if Key = "state_pt" then Sel.State_Pt (A, B)
           elsif Key = "saturated_liquid" then Sel.Saturated_Liquid (A)
           else Sel.Saturated_Vapor (A));
         return (if not S.Ok then (False, S.Failure)
           else (True,
           (if Field = "p" then S.Value.P
            elsif Field = "t" or Field = "" then S.Value.T
            elsif Field = "rho" then S.Value.Rho
            elsif Field = "v" then S.Value.V
            elsif Field = "u" then S.Value.U
            elsif Field = "h" then S.Value.H
            elsif Field = "s" then S.Value.S
            elsif Field = "cp" then S.Value.Cp
            elsif Field = "cv" then S.Value.Cv else S.Value.W)));
      end Evaluate;
      procedure Standard (Rows, Errors : Natural);
      procedure Standard (Rows, Errors : Natural) is
         Data : constant Table := Read
           (if Wide then "tests/fixtures/values.tsv"
            else "tests/fixtures/values_f32.tsv");
      begin
         Replay.Run (Data, Keys.Element (Current), Evaluate'Access, Counts);
         Assert (Counts.Rows = Rows and Counts.Error_Rows = Errors
           and Counts.T_Rows = 0, Keys.Element (Current) & " all rows");
         Current := Current + 1;
      end Standard;
      procedure Wet;
      procedure Wet is
         --  Given tests/data/wet_steam*.tsv, when each case is evaluated,
         --  then values meet k * eps * scale and errors match by name.
         Path : constant String :=
           (if Wide then "tests/data/wet_steam.tsv"
            else "tests/data/wet_steam_f32.tsv");
         Eps : constant Long_Float := 2.0 ** (1 - Real'Machine_Mantissa);
         File : Ada.Text_IO.File_Type;
         Cases : Natural := 0;
         Fails : Natural := 0;
         function Cut (Text : String; Sep : Character)
           return Strings.Vector;
         function Cut (Text : String; Sep : Character)
           return Strings.Vector
         is
            Out_List : Strings.Vector;
            First : Positive := Text'First;
         begin
            for I in Text'Range loop
               if Text (I) = Sep then
                  Out_List.Append (Text (First .. I - 1));
                  First := I + 1;
               end if;
            end loop;
            Out_List.Append (Text (First .. Text'Last));
            return Out_List;
         end Cut;
         function Num (Text : String) return Real is
           (Convert (Number (Text, 1), Nan, Pos_Inf, Neg_Inf));
         function Code (E : Errors.Error) return String is
           ((if E.Kind = Invalid_Input then "InvalidInput:"
             elsif E.Kind = Out_Of_Range then "OutOfRange:" else "NoValue")
            & (if E.Kind = No_Value then "" else E.Name.all));
         procedure Check (Name : String; Cols : Strings.Vector);
         procedure Check (Name : String; Cols : Strings.Vector) is
            P : constant Real := Num (Cols (1));
            Arg : constant Positive :=
              (if Name /= "wet_properties_px"
               and then Natural (Cols.Length) /= 3
               then 3 else 2);
            Y : constant Real := Num (Cols (Arg));
            Q : Sel.Core.Values.Real_Result;
            M : Sel.Wet_Result;
         begin
            if Natural (Cols.Length) /= 3 then
               Cases := Cases + 1;
            end if;
            if Name = "wet_properties_px" then
               M := Sel.Wet_Properties_Px (P, Y);
            elsif Name = "quality_ph" then
               Q := Sel.Quality_Ph (P, Y);
            else
               Q := Sel.Quality_Ps (P, Y);
            end if;
            if Natural (Cols.Length) = 3 then
               if (if Name = "wet_properties_px" then M.Ok else Q.Ok)
                 or else Code ((if Name = "wet_properties_px"
                   then M.Failure else Q.Failure)) /= Cols (3)
               then
                  Fails := Fails + 1;
               end if;
               return;
            end if;
            for I in 0 .. 3 loop
               declare
                  Base : constant Positive := 3 + 4 * I;
                  Want : constant Long_Float :=
                    Long_Float'Value (Cols (Base + 1));
                  K : constant Long_Float := Long_Float'Value
                    (Cols (Base + 2));
                  Scale : constant Long_Float := Long_Float'Value
                    (Cols (Base + 3));
                  Got : Long_Float := 0.0;
               begin
                  if Name = "wet_properties_px" then
                     if M.Ok then Got := Long_Float (M.Value (I + 1));
                     else Fails := Fails + 1; end if;
                  elsif I = 0 then
                     if Q.Ok then Got := Long_Float (Q.Value);
                     else Fails := Fails + 1; end if;
                  end if;
                  if (Name = "wet_properties_px" or I = 0)
                    and then abs (Got - Want) > K * Eps * Scale
                  then
                     Fails := Fails + 1;
                  end if;
                  exit when Name /= "wet_properties_px" and I = 0;
               end;
            end loop;
         end Check;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Tab : Natural := 0;
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  for I in Line'Range loop
                     if Line (I) = ASCII.HT then Tab := I; exit; end if;
                  end loop;
                  for Item of Cut (Line (Tab + 1 .. Line'Last), ';') loop
                     Check (Line (Line'First .. Tab - 1), Cut (Item, ','));
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Cases = 90 and Fails = 0, "wet steam reference cases"
           & Cases'Image & Fails'Image);
      end Wet;
      procedure Wet_Errors;
      procedure Wet_Errors is
         --  Given a quality pair, when p or the value is invalid, then the
         --  first failing input is named and the quality ends hold.
         L : constant Sel.Wet_Result := Sel.Wet_Properties_Px (1.0, 0.0);
         G : constant Sel.Wet_Result := Sel.Wet_Properties_Px (1.0, 1.0);
      begin
         Assert (L.Ok and then G.Ok, "wet ends");
         Assert (Sel.Quality_Ph (1.0, 1.0e6).Failure.Name.all = "h"
           and Sel.Quality_Ps (1.0, -0.1).Failure.Name.all = "s"
           and Sel.Wet_Properties_Px (1.0, 1.1).Failure.Name.all = "x"
           and Sel.Wet_Properties_Px (0.0, 0.5).Failure.Name.all = "p",
           "wet error names");
         Assert (abs (Sel.Quality_Ph (1.0,
           (L.Value (3) + G.Value (3)) / 2.0).Value - 0.5) < 1.0e-6,
           "mid quality");
      end Wet_Errors;
      Inverse_Key : String (1 .. 8) := "state_ph";
      function Evaluate_Inverse (Args : Replay.Arguments; Field : String)
        return Replay.Values.Real_Result;
      function Evaluate_Inverse (Args : Replay.Arguments; Field : String)
        return Replay.Values.Real_Result
      is
         A : constant Real := Convert (Args (1), Nan, Pos_Inf, Neg_Inf);
         B : constant Real := Convert (Args (2), Nan, Pos_Inf, Neg_Inf);
         S : constant Sel.Core.Values.State_Result :=
           (if Inverse_Key = "state_ph" then Sel.State_Ph (A, B)
            else Sel.State_Ps (A, B));
      begin
         return (if not S.Ok then (False, S.Failure)
           else (True,
           (if Field = "t" or Field = "" then S.Value.T
            elsif Field = "v" then S.Value.V
            elsif Field = "h" then S.Value.H else S.Value.S)));
      end Evaluate_Inverse;
      procedure Inverse_Replay;
      procedure Inverse_Replay is
         --  Given tests/data/state_ph*.tsv, when both inverses replay, then
         --  values meet k * eps * scale, errors match and t rises with y.
         Data : constant Table := Read
           (if Wide then "tests/data/state_ph.tsv"
            else "tests/data/state_ph_f32.tsv");
      begin
         for Key of Strings.Vector'(Strings.To_Vector ("state_ph", 1)
           & "state_ps")
         loop
            Inverse_Key := Key;
            Replay.Run (Data, Key, Evaluate_Inverse'Access, Counts);
            Assert (Counts.Rows = (if Wide then 321 else 321)
              and then Counts.Error_Rows > 0, Key & " reference rows");
         end loop;
      end Inverse_Replay;
      procedure Thermal_Replay;
      procedure Thermal_Replay is
         --  Given tests/data/thermal_coefficients*.tsv, when each row is
         --  evaluated, then alpha, kappa and mu meet k * eps * scale.
         Data : constant Table := Read
           (if Wide then "tests/data/thermal_coefficients.tsv"
            else "tests/data/thermal_coefficients_f32.tsv");
         Eps : constant Long_Float := 2.0 ** (1 - Real'Machine_Mantissa);
         Rows : Natural := 0;
         Errs : Natural := 0;
         procedure One_Row (Cols : Strings.Vector);
         procedure One_Row (Cols : Strings.Vector) is
            function N (I : Positive) return Real is
              (Convert (Number (Cols (I), 1), Nan, Pos_Inf, Neg_Inf));
            R : constant Sel.Thermal_Result :=
              Sel.Thermal_Coefficients_Pt (N (2), N (3));
         begin
            Rows := Rows + 1;
            if Cols (4) /= "-" then
               Errs := Errs + 1;
               Assert (not R.Ok and then (if R.Failure.Kind = Invalid_Input
                 then "InvalidInput:" elsif R.Failure.Kind = Out_Of_Range
                 then "OutOfRange:" else "NoValue")
                 & R.Failure.Name.all = Cols (4), "thermal error row");
               return;
            end if;
            Assert (R.Ok, "thermal ok row");
            for I in 0 .. 2 loop
               Assert (abs (Long_Float (R.Value (I + 1))
                 - Long_Float'Value (Cols (5 + 3 * I))) <=
                 Long_Float'Value (Cols (7 + 3 * I)) * Eps
                 * Long_Float'Value (Cols (6 + 3 * I)),
                 "thermal value" & Rows'Image);
            end loop;
         end One_Row;
      begin
         --  The file has no header line: the reader keeps row 1 as columns.
         One_Row (Data.Columns);
         for R of Data.Rows loop
            One_Row (R.Fields);
         end loop;
         Assert (Rows = (if Wide then 42 else 39) and then Errs = 9,
           "thermal rows");
      end Thermal_Replay;
      procedure Run (Nan, Pos_Inf, Neg_Inf : Real) is
      begin
         Checks.Nan := Nan;
         Checks.Pos_Inf := Pos_Inf;
         Checks.Neg_Inf := Neg_Inf;
         --  Given fixtures, when both types replay, then all bounds hold.
         Standard (264, (if Wide then 19 else 22));
         Standard (1104, (if Wide then 160 else 200));
         Standard (152, 56);
         Standard (152, 56);
         Properties;
         Rust_Properties;
         Wet;
         Wet_Errors;
         Inverse_Replay;
         Thermal_Replay;
      end Run;
   end Checks;
   package Float_Checks is new Checks (Float);
   package Double_Checks is new Checks (Long_Float);
   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Run (Float_Bits (16#7FC0_0000#), Float_Bits (16#7F80_0000#),
        Float_Bits (16#FF80_0000#));
   end Run_Float;
   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Double_Checks.Run (Double_Bits (16#7FF8_0000_0000_0000#),
        Double_Bits (16#7FF0_0000_0000_0000#),
        Double_Bits (16#FFF0_0000_0000_0000#));
   end Run_Double;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run_Float'Access, "select f32 replay");
      Register_Routine (T, Run_Double'Access, "select f64 replay");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Select");
   end Name;
end Select_Tests;
