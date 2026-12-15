with Ada.Containers;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region5;

package body Select_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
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
      package Sat is new Generic_Region4 (Long_Float);
      use Fixture_Reader;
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
         Eps : constant Real := Real (2.0 ** (1 - Real'Machine_Mantissa));
         A, B, Back : Sel.Core.Values.State_Result;
         M, Prev : Sel.Array_Result;
         C : Sel.Array_Result;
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
         --  Given ordered qualities, when mixed, then properties rise.
         for P of Points'[0.001, 0.1, 1.0, 5.0, 10.0, 16.0] loop
            Prev := Sel.Wet_Properties_Px (P, 0.0);
            for X of Points'[0.25, 0.5, 0.9, 1.0] loop
               M := Sel.Wet_Properties_Px (P, X);
               Assert (abs (Sel.Quality_Ph (P, M.Value (3)).Value - X)
                 <= 32.0 * Eps, "enthalpy quality round trip");
               Assert (abs (Sel.Quality_Ps (P, M.Value (4)).Value - X)
                 <= 32.0 * Eps, "entropy quality round trip");
               for I in 1 .. 4 loop
                  Assert (M.Value (I) > Prev.Value (I), "mixture rises");
               end loop;
               Prev := M;
            end loop;
            Assert (Sel.Quality_Ps (P, Prev.Value (4) * 1.000_001)
              .Failure.Name.all = "s", "outside vapor entropy");
            Assert (Sel.Quality_Ph (P, Prev.Value (3) * 1.000_001)
              .Failure.Name.all = "h", "outside vapor enthalpy");
         end loop;
         --  Given single phase states, when inverted, then t returns.
         for P of Points'[0.001, 1.0, 20.0, 100.0] loop
            for T of Points'[300.0, 1000.0] loop
               A := Sel.State_Pt (P, T);
               Back := Sel.State_Ph (P, A.Value.H);
               Assert (Back.Ok and then abs (Back.Value.T - T)
                 <= 32.0 * Eps * T, "ph round trip");
               Back := Sel.State_Ps (P, A.Value.S);
               Assert (Back.Ok and then abs (Back.Value.T - T)
                 <= 32.0 * Eps * T, "ps round trip");
               C := Sel.Thermal_Coefficients_Pt (P, T);
               Assert (abs (A.Value.Cp - A.Value.Cv -
                 1000.0 * T * A.Value.V * C.Value (1) * C.Value (1)
                 / C.Value (2)) <= 128.0 * Eps * A.Value.Cp,
                 "heat capacity identity");
            end loop;
         end loop;
         --  Given water, when heated, then expansion changes sign.
         Assert (Sel.Thermal_Coefficients_Pt (0.1, 275.0).Value (1) < 0.0
           and Sel.Thermal_Coefficients_Pt (0.1, 300.0).Value (1) > 0.0,
           "density maximum");
         C := Sel.Thermal_Coefficients_Pt (0.001, 1000.0);
         Assert (abs (1000.0 * C.Value (1) - 1.0) < 1.0e-4
           and abs (0.001 * C.Value (2) - 1.0) < 1.0e-4,
           "dilute steam limits");
      end Properties;
      procedure Rust_Properties;
      procedure Rust_Properties is
         package R1 is new Generic_Region1 (Real);
         package R2 is new Generic_Region2 (Real);
         package R5 is new Generic_Region5 (Real);
         use type Sel.Core.Values.State;
         type Points is array (Positive range <>) of Real;
         A, B : Sel.Core.Values.State_Result;
         T : Real;
         X : Sel.Core.Values.Real_Result;
         Expected : Real;
         Bound : constant Real := 1.0e-9;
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
         --  Given saturation temperatures, when inverted, then x is 0 or 1.
         --  Rust tests this identity in f64. Rounding T to Float changes
         --  its saturation pressure; Float quality uses the mixture tests.
         if not Wide then return; end if;
         for P of Points'[0.01, 0.1, 1.0, 10.0] loop
            T := Real (Sat.Saturation_Temperature (Long_Float (P)).Value);
            A := Sel.Saturated_Liquid (T);
            B := Sel.Saturated_Vapor (T);
            for I in 1 .. 4 loop
               X := (case I is
                 when 1 => Sel.Quality_Ph (P, A.Value.H),
                 when 2 => Sel.Quality_Ph (P, B.Value.H),
                 when 3 => Sel.Quality_Ps (P, A.Value.S),
                 when 4 => Sel.Quality_Ps (P, B.Value.S));
               Expected := (if I mod 2 = 1 then 0.0 else 1.0);
               Assert (X.Ok and then X.Value in 0.0 .. 1.0
                 and then abs (X.Value - Expected) < Bound,
                 "quality at saturation temperature");
            end loop;
            --  Given entropy below the dome, when checked, then s is named.
            X := Sel.Quality_Ps (P, A.Value.S * (1.0 - 1.0e-6));
            Assert (not X.Ok and then X.Failure.Kind = Out_Of_Range
              and then X.Failure.Name.all = "s", "below liquid entropy");
         end loop;
      end Rust_Properties;
      procedure Edges;
      procedure Edges is
         type Points is array (Positive range <>) of Long_Float;
         P : Real;
         A, B : Sel.Array_Result;
         Tol : Real;
      begin
         --  Given pressure bounds, when mixed, then both types accept them.
         for T of Points'[273.15, 623.15] loop
            P := Real (Sat.Pressure (T));
            Assert (Sel.Wet_Properties_Px (P, 0.5).Ok, "wet pressure ends");
         end loop;
         --  Given tolerance endpoints, when inverted, then quality clamps.
         for Pr of Points'[0.01, 1.0, 10.0] loop
            P := Real (Pr);
            A := Sel.Wet_Properties_Px (P, 0.0);
            B := Sel.Wet_Properties_Px (P, 1.0);
            for I in 3 .. 4 loop
               Tol := Real (64.0 * 2.0 ** (-52)) * B.Value (I);
               Assert (Sel.Core.Values.Real_Result'
                 (if I = 3 then Sel.Quality_Ph (P, A.Value (I) - Tol)
                 else Sel.Quality_Ps (P, A.Value (I) - Tol)).Ok,
                 "lower tolerance inclusive");
               Assert (Sel.Core.Values.Real_Result'
                 (if I = 3 then Sel.Quality_Ph (P, B.Value (I) + Tol)
                 else Sel.Quality_Ps (P, B.Value (I) + Tol)).Ok,
                 "upper tolerance inclusive");
            end loop;
         end loop;
      end Edges;
      Nan, Pos_Inf, Neg_Inf : Real := 0.0;
      Current : Strings.Vector;
      Counts : Replay.Report;
      function Evaluate (Args : Replay.Arguments; Field : String)
        return Replay.Values.Real_Result;
      function Evaluate (Args : Replay.Arguments; Field : String)
        return Replay.Values.Real_Result
      is
         Key : constant String := Current (1);
         A : constant Real := Convert (Args (1), Nan, Pos_Inf, Neg_Inf);
         B : constant Real := (if Args'Length = 2 then
           Convert (Args (2), Nan, Pos_Inf, Neg_Inf) else 0.0);
         S : Sel.Core.Values.State_Result;
         Q : Sel.Core.Values.Real_Result;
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
         elsif Key = "quality_ph" or Key = "quality_ps" then
            Q := (if Key = "quality_ph" then Sel.Quality_Ph (A, B)
                  else Sel.Quality_Ps (A, B));
            return (if Q.Ok then (True, Q.Value)
                    else (False, Q.Failure));
         elsif Key = "thermal_coefficients_pt" or Key = "wet_properties_px"
         then
            declare
               R : constant Sel.Array_Result :=
                 (if Key = "thermal_coefficients_pt" then
                    Sel.Thermal_Coefficients_Pt (A, B)
                  else Sel.Wet_Properties_Px (A, B));
            begin
               return (if R.Ok then (True,
                 R.Value (Positive'Value (Field)))
                 else (False, R.Failure));
            end;
         end if;
         S := (if Key = "state_pt" then Sel.State_Pt (A, B)
           elsif Key = "state_ph" then Sel.State_Ph (A, B)
           elsif Key = "state_ps" then Sel.State_Ps (A, B)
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
      procedure Standard (Key : String; Rows, Errors : Natural);
      procedure Packed (Kind : String; Expected : Natural);
      procedure Standard (Key : String; Rows, Errors : Natural) is
         Data : constant Table := Read
           (if Key = "state_ph" or Key = "state_ps" then
              (if Wide then "tests/data/state_ph.tsv"
               else "tests/data/state_ph_f32.tsv")
            elsif Wide then "tests/fixtures/values.tsv"
            else "tests/fixtures/values_f32.tsv");
      begin
         Current.Clear;
         Current.Append (Key);
         Replay.Run (Data, Key, Evaluate'Access, Counts);
         Assert (Counts.Rows = Rows and Counts.Error_Rows = Errors,
                 Key & " all rows");
      end Standard;
      procedure Packed (Kind : String; Expected : Natural) is
         Data : Table := Read ("tests/data/" & Kind &
           (if Wide then ".tsv" else "_f32.tsv"));
         Canonical : Table;
         procedure Add (Key, A, B, Err, O, Scale, K : String);
         procedure Add (Key, A, B, Err, O, Scale, K : String) is
         begin
            Canonical.Rows.Append (Row'(1, Split
              (Key & ASCII.HT & A & ASCII.HT & B & ASCII.HT & Err
               & ASCII.HT & O & ASCII.HT & Scale & ASCII.HT & K
               & ASCII.HT & "-" & ASCII.HT & "-" & ASCII.HT & "-"
               & ASCII.HT & "-")));
         end Add;
         Total : Natural := 0;
      begin
         Data.Rows.Prepend (Row'(1, Data.Columns));
         for R of Data.Rows loop
            Canonical.Rows.Clear;
            Current.Clear;
            Current.Append (Field (R, 1));
            if Kind = "thermal_coefficients" then
               for I in 1 .. (if Field (R, 4) = "-" then 3 else 1) loop
                  Add (Field (R, 1) & "." & I'Image,
                    Field (R, 2), Field (R, 3), Field (R, 4),
                    (if Field (R, 4) = "-" then Field (R, 3 * I + 2)
                     else "-"),
                    (if Field (R, 4) = "-" then Field (R, 3 * I + 3)
                     else "-"),
                    (if Field (R, 4) = "-" then Field (R, 3 * I + 4)
                     else "-"));
               end loop;
            else
               for Text of Split (Field (R, 2), ';') loop
                  declare
                     C : constant Strings.Vector := Split (Text, ',');
                  begin
                     if C.Length = 3 then
                        Add (Field (R, 1) & ".1", C (1), C (2), C (3),
                             "-", "-", "-");
                     else
                        for I in 0 .. (Natural (C.Length) - 3) / 4 loop
                           Add (Field (R, 1) & "." & Integer'(I + 1)'Image,
                             C (1), (if Field (R, 1) = "wet_properties_px"
                               then C (2) else C (3 + 4 * I)),
                             "-",
                             C (4 + 4 * I), C (6 + 4 * I), C (5 + 4 * I));
                        end loop;
                     end if;
                  end;
               end loop;
            end if;
            Replay.Run (Canonical, Field (R, 1), Evaluate'Access, Counts);
            Total := Total + Counts.Rows;
         end loop;
         Assert (Total = Expected, Kind & " all rows" & Total'Image);
      end Packed;
      procedure Run (Nan, Pos_Inf, Neg_Inf : Real) is
      begin
         Checks.Nan := Nan;
         Checks.Pos_Inf := Pos_Inf;
         Checks.Neg_Inf := Neg_Inf;
         --  Given fixtures, when both types replay, then all bounds hold.
         Standard ("region_of", 264,
                   (if Wide then 19 else 22));
         Standard ("state_pt", 1104,
                   (if Wide then 160 else 200));
         Standard ("saturated_liquid", 152, 56);
         Standard ("saturated_vapor", 152, 56);
         Standard ("state_ph", 321, 33);
         Standard ("state_ps", 321, 33);
         Packed ("thermal_coefficients", (if Wide then 108 else 99));
         Packed ("wet_steam", 214);
         Properties;
         Rust_Properties;
         Edges;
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
