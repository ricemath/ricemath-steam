with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Steam.Generic_Conductivity;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region5;

package body Region_Tests is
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
      package R1 is new Ricemath_Steam.Generic_Region1 (Real);
      package R2 is new Ricemath_Steam.Generic_Region2 (Real);
      package Cond is new Ricemath_Steam.Generic_Conductivity (Real);
      package R5 is new Ricemath_Steam.Generic_Region5 (Real);
      package Replay is new Fixture_Replay (Real);
      Wide : constant Boolean := Real'Machine_Mantissa = 53;

      function Convert
        (A : Fixture_Reader.Numeric; Nan, Pos_Inf, Neg_Inf : Real)
         return Real is
        (case A.Kind is
           when Fixture_Reader.Finite => Real (A.Value),
           when Fixture_Reader.Not_A_Number => Nan,
           when Fixture_Reader.Plus_Infinity => Pos_Inf,
           when Fixture_Reader.Minus_Infinity => Neg_Inf,
           when Fixture_Reader.Missing => 0.0);

      generic
         with function Image
           (X, Y : Real) return Replay.Values.State_Result;
      function Pick (Args : Replay.Arguments; Field : String;
                     Nan, Pos_Inf, Neg_Inf : Real)
         return Replay.Values.Real_Result;

      function Pick (Args : Replay.Arguments; Field : String;
                     Nan, Pos_Inf, Neg_Inf : Real)
         return Replay.Values.Real_Result
      is
         S : constant Replay.Values.State_Result := Image
           (Convert (Args (1), Nan, Pos_Inf, Neg_Inf),
            Convert (Args (2), Nan, Pos_Inf, Neg_Inf));
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         return (Ok => True, Value =>
           (if Field = "t" then S.Value.T elsif Field = "v" then S.Value.V
            elsif Field = "rho" then S.Value.Rho
            elsif Field = "u" then S.Value.U elsif Field = "h" then S.Value.H
            elsif Field = "s" then S.Value.S elsif Field = "cp" then S.Value.Cp
            elsif Field = "cv" then S.Value.Cv else S.Value.W));
      end Pick;

      function Region1_State (X, Y : Real) return Replay.Values.State_Result;
      function Region1_State (X, Y : Real) return Replay.Values.State_Result
      is
         S : constant R1.Core.Values.State_Result := R1.Region1 (X, Y);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         return (Ok => True, Value =>
           (P => S.Value.P, T => S.Value.T, Rho => S.Value.Rho,
            V => S.Value.V, U => S.Value.U, H => S.Value.H, S => S.Value.S,
            Cp => S.Value.Cp, Cv => S.Value.Cv, W => S.Value.W));
      end Region1_State;

      function Region2_State (X, Y : Real) return Replay.Values.State_Result;
      function Region2_State (X, Y : Real) return Replay.Values.State_Result
      is
         S : constant R2.Core.Values.State_Result := R2.Region2 (X, Y);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         return (Ok => True, Value =>
           (P => S.Value.P, T => S.Value.T, Rho => S.Value.Rho,
            V => S.Value.V, U => S.Value.U, H => S.Value.H, S => S.Value.S,
            Cp => S.Value.Cp, Cv => S.Value.Cv, W => S.Value.W));
      end Region2_State;

      function Region5_State (X, Y : Real) return Replay.Values.State_Result;
      function Region5_State (X, Y : Real) return Replay.Values.State_Result
      is
         S : constant R5.Core.Values.State_Result := R5.Region5 (X, Y);
      begin
         if not S.Ok then
            return (Ok => False, Failure => S.Failure);
         end if;
         return (Ok => True, Value =>
           (P => S.Value.P, T => S.Value.T, Rho => S.Value.Rho,
            V => S.Value.V, U => S.Value.U, H => S.Value.H, S => S.Value.S,
            Cp => S.Value.Cp, Cv => S.Value.Cv, W => S.Value.W));
      end Region5_State;

      procedure Replay_One
        (Name : String; Rows, Errors, T_Rows : Natural;
         Nan, Pos_Inf, Neg_Inf : Real);
      procedure Replay_One
        (Name : String; Rows, Errors, T_Rows : Natural;
         Nan, Pos_Inf, Neg_Inf : Real)
      is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read
           (if Wide then "tests/fixtures/values.tsv"
            else "tests/fixtures/values_f32.tsv");
         Counts : Replay.Report;
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result;
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result
         is
            function P1 is new Pick (Region1_State);
            function P2 is new Pick (Region2_State);
            function P5 is new Pick (Region5_State);
            Rho_T : Replay.Values.Real_Result;
            C : Cond.Core.Values.Real_Result;
         begin
            if Name = "region1" then
               return P1 (Args, Field, Nan, Pos_Inf, Neg_Inf);
            elsif Name = "region2" then
               return P2 (Args, Field, Nan, Pos_Inf, Neg_Inf);
            elsif Name = "region5" then
               return P5 (Args, Field, Nan, Pos_Inf, Neg_Inf);
            end if;
            C := Cond.Thermal_Conductivity_Background
              (Convert (Args (1), Nan, Pos_Inf, Neg_Inf),
               Convert (Args (2), Nan, Pos_Inf, Neg_Inf));
            Rho_T := (if C.Ok then (Ok => True, Value => C.Value)
                      else (Ok => False, Failure => C.Failure));
            return Rho_T;
         end Evaluate;
      begin
         --  Given all fixture rows, when replayed, then O, T and P pass.
         Replay.Run (Data, Name, Evaluate'Access, Counts);
         Assert (Counts.Rows = Rows and Counts.Error_Rows = Errors
           and Counts.T_Rows = T_Rows, Name & " rows replayed");
      end Replay_One;

      procedure Check_Region1 (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Check_Region1 (Nan, Pos_Inf, Neg_Inf : Real) is
         type Points is array (Positive range <>) of Real;
         Ps : constant Points := [0.1, 3.0, 50.0, 100.0];
         Ts : constant Points := [300.0, 400.0, 500.0, 623.15];
      begin
         --  Given liquid states, when evaluated, then h = u + 1000 p v.
         for I in Ps'Range loop
            declare
               S : constant R1.Core.Values.State_Result :=
                 R1.Region1 (Ps (I), Ts (I));
               Sv : R1.Core.Values.State;
            begin
               Assert (S.Ok, "region1 state");
               Sv := S.Value;
               Assert (abs (Long_Float (Sv.H) - Long_Float (Sv.U)
                 - 1000.0 * Long_Float (Sv.P) * Long_Float (Sv.V))
                 <= (if Wide then 1.0e-9 else 1.0e-2) * abs Long_Float (Sv.H),
                 "enthalpy identity");
               Assert (Sv.Cp > Sv.Cv and Sv.Cv > 0.0, "cp above cv");
               Assert (Sv.P = Ps (I) and Sv.T = Ts (I), "inputs kept");
            end;
         end loop;
         --  Given invalid inputs, when checked, then errors name the input.
         Assert (not R1.Region1 (0.0, 300.0).Ok
           and then R1.Region1 (0.0, 300.0).Failure.Kind = Invalid_Input
           and then R1.Region1 (0.0, 300.0).Failure.Name.all = "p",
           "p zero");
         Assert (R1.Region1 (100.5, 300.0).Failure.Kind = Out_Of_Range,
           "p above 100");
         Assert (R1.Region1 (1.0, 623.2).Failure.Name.all = "t",
           "t above range");
         Assert (R1.Region1 (Nan, Nan).Failure.Name.all = "p", "nan p first");
         Assert (R1.Region1 (1.0, Pos_Inf).Failure.Name.all = "t", "inf t");
         Assert (R1.Region1 (Neg_Inf, 300.0).Failure.Kind = Invalid_Input,
           "-inf p");
         Assert (R1.Region1 (1.0, 273.15).Ok, "t lower bound");
         Assert (R1.Region1 (100.0, 623.15).Ok, "upper bounds");
      end Check_Region1;

      procedure Check_Region2 (Nan : Real);
      procedure Check_Region2 (Nan : Real) is
         Last : Long_Float := 0.0;
      begin
         --  Given increasing t at 1 MPa, when evaluated, then h rises.
         for K in 0 .. 6 loop
            declare
               S : constant R2.Core.Values.State_Result :=
                 R2.Region2 (1.0, Real (400.0 + 100.0 * Long_Float (K)));
            begin
               Assert (S.Ok, "region2 state");
               Assert (Long_Float (S.Value.H) > Last, "enthalpy rises");
               Last := Long_Float (S.Value.H);
            end;
         end loop;
         Assert (R2.Region2 (1.0, 1073.15).Ok, "t upper bound");
         Assert (R2.Region2 (1.0, 1074.0).Failure.Kind = Out_Of_Range,
           "t above range");
         Assert (R2.Region2 (Nan, 400.0).Failure.Name.all = "p", "nan p");
         Assert (R2.Region2 (0.0, 400.0).Failure.Kind = Invalid_Input,
           "p zero");
      end Check_Region2;

      procedure Check_Conductivity (Nan : Real);
      procedure Check_Conductivity (Nan : Real) is
         Last : Long_Float := 0.0;
      begin
         --  Given rho = 0, when t rises, then the conductivity rises.
         for K in 3 .. 11 loop
            declare
               R : constant Cond.Core.Values.Real_Result :=
                 Cond.Thermal_Conductivity_Background
                   (0.0, Real (100.0 * Long_Float (K)));
            begin
               Assert (R.Ok and then Long_Float (R.Value) > Last, "rises");
               Last := Long_Float (R.Value);
            end;
         end loop;
         --  Given the input rules, when rho or t is bad, then names hold.
         Assert (Cond.Thermal_Conductivity_Background (0.0, 300.0).Ok,
           "rho zero is valid");
         Assert (Cond.Thermal_Conductivity_Background (-1.0, 300.0)
           .Failure.Name.all = "rho", "negative rho");
         Assert (Cond.Thermal_Conductivity_Background (1.0, 1200.0)
           .Failure.Kind = Out_Of_Range, "t above range");
         Assert (Cond.Thermal_Conductivity_Background (Nan, 300.0)
           .Failure.Kind = Invalid_Input, "nan rho");
         Assert (Cond.Thermal_Conductivity_Background (1.0, 0.0)
           .Failure.Kind = Invalid_Input, "t zero");
      end Check_Conductivity;

      procedure Run (Nan, Pos_Inf, Neg_Inf : Real) is
      begin
         Replay_One ("region1", 1224, 104, 18, Nan, Pos_Inf, Neg_Inf);
         Replay_One ("region2", 1416, 104, (if Wide then 18 else 6),
                     Nan, Pos_Inf, Neg_Inf);
         Replay_One ("thermal_conductivity_background", 92, 11,
                     (if Wide then 4 else 0), Nan, Pos_Inf, Neg_Inf);
         Replay_One ("region5", 584, 104, 18, Nan, Pos_Inf, Neg_Inf);
         Check_Region1 (Nan, Pos_Inf, Neg_Inf);
         Check_Region2 (Nan);
         Check_Conductivity (Nan);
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
      Double_Checks.Run
        (Double_Bits (16#7FF8_0000_0000_0000#),
         Double_Bits (16#7FF0_0000_0000_0000#),
         Double_Bits (16#FFF0_0000_0000_0000#));
   end Run_Double;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run_Float'Access, "Regions f32 replay and checks");
      Register_Routine (T, Run_Double'Access, "Regions f64 replay and checks");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Region 1, region 2 and conductivity");
   end Name;
end Region_Tests;
