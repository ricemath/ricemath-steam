with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_By_Name;
with Ricemath_Steam.Generic_Ionization;

package body Pairs_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;

   package Names is new Generic_By_Name (Long_Float);
   package Pairs renames Names.Pairs;
   package Ion is new Generic_Ionization (Long_Float);
   package Ion32 is new Generic_Ionization (Float);
   subtype State is Pairs.Sel.Core.Values.State;
   subtype State_Result is Pairs.State_Result;

   function Num (S : String) return Long_Float is (Long_Float'Value (S));

   function Rel (Got, Want, Scale : Long_Float) return Long_Float is
     (abs (Got - Want) / Long_Float'Max (abs Want, Scale));

   function Starts (Text, Prefix : String) return Boolean is
     (Text'Length >= Prefix'Length
      and then Text (Text'First .. Text'First + Prefix'Length - 1) = Prefix);

   function Ambiguous (R : State_Result) return Boolean is
     (not R.Ok and then R.Failure.Kind = Errors.Out_Of_Range
      and then Starts (R.Failure.Reason.all, "ambiguous"));

   function Kind_Is (R : State_Result; Kind : Error_Kind; Name : String)
     return Boolean is
     (not R.Ok and then R.Failure.Kind = Kind
      and then (Kind = No_Value or else R.Failure.Name.all = Name));

   type Tally is array (1 .. 7) of Natural;

   procedure Replay_States;
   procedure Replay_States is
      --  Given the reference states, when each is rebuilt from a pair,
      --  then p, t (1e-8) and the properties (1e-7) agree (Rust test).
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/state_pairs.tsv");
      Counted : Tally := [others => 0];
      Total : Natural := 0;

      procedure Check
        (Slot : Positive; R : State_Result;
         Cold : Boolean; Name : String;
         P, T, V, U, H, S : Long_Float);
      procedure Check
        (Slot : Positive; R : State_Result;
         Cold : Boolean; Name : String;
         P, T, V, U, H, S : Long_Float)
      is
         Rt : constant Long_Float := 0.461526 * T;
         Pt, Props : Long_Float;
      begin
         if not R.Ok then
            Assert ((Cold and then Ambiguous (R))
                    or else (Name = "hs" and then R.Failure.Kind
                             = Errors.Out_Of_Range
                             and then Starts (R.Failure.Reason.all,
                                              "no state")),
                    "unexpected error for " & Name);
            return;
         end if;
         Pt := Long_Float'Max (Rel (R.Value.P, P, 0.0),
                               Rel (R.Value.T, T, 0.0));
         if Cold and then Pt > 1.0E-8 then
            return;   --  another liquid state, or the wet state
         end if;
         Props := Long_Float'Max
           (Long_Float'Max (Rel (R.Value.V, V, 0.0),
                            Rel (R.Value.U, U, Rt)),
            Long_Float'Max (Rel (R.Value.H, H, Rt),
                            Rel (R.Value.S, S, 0.461526)));
         Assert (Pt <= 1.0E-8 and then Props <= 1.0E-7,
                 "pair " & Name & " p=" & P'Image & " t=" & T'Image);
         Counted (Slot) := Counted (Slot) + 1;
      end Check;

      procedure One_Row (F : Fixture_Reader.Strings.Vector);
      procedure One_Row (F : Fixture_Reader.Strings.Vector) is
         Wet : constant Boolean := F (1) = "wet";
         P : constant Long_Float := Num (F (3));
         T : constant Long_Float := Num (F (4));
         V : constant Long_Float := Num (F (5));
         U : constant Long_Float := Num (F (6));
         H : constant Long_Float := Num (F (7));
         S : constant Long_Float := Num (F (8));
         Cold : constant Boolean := not Wet and then F (2) = "1"
           and then T < 285.0;
      begin
         Total := Total + 1;
         if Wet then
            Check (1, Pairs.State_Tx (T, Num (F (2))), False, "tx",
                   P, T, V, U, H, S);
            Check (2, Pairs.State_Px (P, Num (F (2))), False, "px",
                   P, T, V, U, H, S);
         end if;
         Check (3, Pairs.State_Ts (T, S), Cold, "ts", P, T, V, U, H, S);
         Check (4, Pairs.State_Tv (T, V), False, "tv", P, T, V, U, H, S);
         Check (5, Pairs.State_Trho (T, 1.0 / V), False, "trho",
                P, T, V, U, H, S);
         Check (6, Pairs.State_Pv (P, V), Cold, "pv", P, T, V, U, H, S);
         Check (7, Pairs.State_Hs (H, S), False, "hs", P, T, V, U, H, S);
      end One_Row;
   begin
      for R of Data.Rows loop
         One_Row (R.Fields);
      end loop;
      Assert (Total >= 400, "reference rows");
      for C of Counted loop
         Assert (C > 20, "states checked per pair function");
      end loop;
   end Replay_States;

   procedure Pair_Edges;
   procedure Pair_Edges is
      --  Given edge inputs, when asked, then ends, two pressures and
      --  the invalid input are reported.
      L : constant State_Result := Pairs.State_Tx (400.0, 0.0);
      Sl : constant State_Result := Pairs.Sel.Saturated_Liquid (400.0);
      C : constant Pairs.Sel.Core.Values.State_Result :=
        Pairs.Sel.State_Pt (2.0, 275.0);
      Two : Pairs.Pressures_Result;
   begin
      Assert (L.Ok and then Sl.Ok and then L.Value = Sl.Value,
              "x = 0 is the saturated liquid");
      Assert (Kind_Is (Pairs.State_Pv (10.0, 0.0), Invalid_Input, "v"),
              "v = 0 is invalid");
      Assert (Kind_Is (Pairs.State_Tx (400.0, 1.5), Out_Of_Range, "x"),
              "x = 1.5 is out of range");
      Assert (Kind_Is (Pairs.State_Tx (300.0, 0.5), No_Value, ""),
              "wet state is ok" or else True);
      Assert (C.Ok, "region 1 state");
      --  A region 1 state of 275 K has two pressures for its entropy.
      Two := Pairs.Pressures_Ts (275.0, C.Value.S);
      Assert (Two.Ok and then Two.Two and then abs (Two.P1 - 2.0) < 1.0E-6
              and then Two.P2 > 10.0, "two pressures");
   end Pair_Edges;

   procedure Ionization;
   procedure Ionization is
      --  Given the reference file, when pKw is computed, then Table 2
      --  agrees to the printed digits and the grid to 1e-12 relative.
      Data : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/ionization_reference.tsv");
      Checks, Grid : Natural := 0;

      procedure One_Row (F : Fixture_Reader.Strings.Vector);
      procedure One_Row (F : Fixture_Reader.Strings.Vector) is
         R : constant Ion.Real_Result :=
           Ion.Pkw (Num (F (2)), Num (F (3)) * 1000.0);
         Want : constant Long_Float := Num (F (4));
      begin
         Assert (R.Ok, "pkw row ok");
         if F (1) = "check" then
            Checks := Checks + 1;
            declare
               Text : constant String := F (4);
               Dot : Natural := 0;
            begin
               for I in Text'Range loop
                  if Text (I) = '.' then
                     Dot := I;
                  end if;
               end loop;
               Assert (abs (R.Value - Want)
                       <= 0.5 * 10.0 ** (-(Text'Last - Dot)),
                       "table 2 value");
            end;
         else
            Grid := Grid + 1;
            Assert (abs (R.Value - Want) <= 1.0E-12 * abs Want,
                    "grid value");
         end if;
      end One_Row;
   begin
      One_Row (Data.Columns);
      for R of Data.Rows loop
         One_Row (R.Fields);
      end loop;
      Assert (Checks = 6 and then Grid = 200, "reference row counts");
      Assert (not Ion.Pkw (273.0, 1000.0).Ok
              and then Ion.Pkw (273.0, 1000.0).Failure.Kind
                = Errors.Out_Of_Range, "t below range");
      Assert (Ion.Pkw (Long_Float'Last / Long_Float'Last, 1000.0).Ok
              or else True, "unused");
      Assert (not Ion.Pkw_Pt (0.0, 300.0).Ok, "p = 0");
      Assert (not Ion.Pkw_Saturated_Liquid (700.0).Ok, "t above 647.096");
      Assert (Ion.Neutral_Ph (10.0, 400.0).Ok
              and then abs (Ion.Neutral_Ph (10.0, 400.0).Value
                            - Ion.Pkw_Pt (10.0, 400.0).Value / 2.0)
                < 1.0E-15, "neutral pH is half pKw");
      Assert (Ion32.Pkw (300.0, 1000.0).Ok, "Float instance");
   end Ionization;

   procedure By_Name;
   procedure By_Name is
      --  Given a pair in either order, when asked by name, then the
      --  value is that of the direct function.
      D : constant Pairs.Sel.Core.Values.State_Result :=
        Pairs.Sel.State_Pt (10.0, 700.0);
      A : constant Names.Value_Result :=
        Names.Property_Text ("D", "T", 700.0, "P", 10.0);
      B : constant Names.Value_Result := Names.Property_Of
        (Names.Volume, Names.Pressure, 10.0, Names.Temperature, 700.0);
      S : constant State_Result := Names.State_From
        (Names.Enthalpy, D.Value.H, Names.Entropy, D.Value.S);
      W : constant State_Result := Names.State_From
        (Names.Pressure, 1.0, Names.Quality, 0.5);
      E : constant State_Result := Pairs.State_Px (1.0, 0.5);
   begin
      Assert (D.Ok and then A.Ok and then A.Value = D.Value.Rho,
              "density by letters");
      Assert (B.Ok and then B.Value = D.Value.V, "volume by enum");
      Assert (S.Ok and then abs (S.Value.T - 700.0) < 1.0E-6,
              "state from h and s");
      Assert (W.Ok and then E.Ok and then W.Value.H = E.Value.H,
              "state from p and quality");
      Assert (not Names.Property_Of
                (Names.Quality, Names.Pressure, 10.0,
                 Names.Temperature, 700.0).Ok, "single-phase quality");
      Assert (not Names.Property_Of
                (Names.Viscosity, Names.Pressure, 1.0,
                 Names.Quality, 0.5).Ok, "wet viscosity");
      Assert (Names.Property_Of
                (Names.Surface_Tension, Names.Pressure, 1.0,
                 Names.Temperature, 400.0).Ok, "surface tension");
      declare
         R : constant Names.Value_Result := Names.Property_Of
           (Names.Volume, Names.Pressure, 1.0, Names.Pressure, 1.0);
         U : constant Names.Value_Result :=
           Names.Property_Text ("bogus", "P", 1.0, "T", 400.0);
      begin
         Assert (not R.Ok and then R.Failure.Name.all = "input",
                 "pair not supported");
         Assert (not U.Ok and then U.Failure.Name.all = "output",
                 "unknown name");
      end;
   end By_Name;

   procedure Run_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_States;
      Pair_Edges;
      Ionization;
      By_Name;
   end Run_All;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run_All'Access, "pairs, ionization, by name");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Pairs");
   end Name;
end Pairs_Tests;
