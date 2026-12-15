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

      procedure Replay_Inverse (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Replay_Inverse (Nan, Pos_Inf, Neg_Inf : Real) is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read
           (if Wide then "tests/data/region5_inverse.tsv"
            else "tests/data/region5_inverse_f32.tsv");
         Counts : Replay.Report;
         Total, Errors : Natural := 0;
         Enthalpy : Boolean := True;
         function Evaluate (Args : Replay.Arguments; Field : String)
           return Replay.Values.Real_Result;
         function Evaluate (Args : Replay.Arguments; Field : String)
           return Replay.Values.Real_Result
         is
            P : constant Real := Convert (Args (1), Nan, Pos_Inf, Neg_Inf);
            X : constant Real := Convert (Args (2), Nan, Pos_Inf, Neg_Inf);
            St : constant R5.Core.Values.State_Result :=
              (if Enthalpy then R5.Region5_Ph (P, X)
               else R5.Region5_Ps (P, X));
         begin
            if not St.Ok then
               return (Ok => False, Failure => St.Failure);
            end if;
            return (Ok => True, Value =>
              (if Field = "v" then St.Value.V
               elsif Field = "h" then St.Value.H
               elsif Field = "s" then St.Value.S else St.Value.T));
         end Evaluate;
      begin
         --  Given inverse fixtures, when replayed, then bounds hold.
         for H in Boolean loop
            Enthalpy := H;
            Replay.Run (Data, (if H then "region5_ph" else "region5_ps"),
                        Evaluate'Access, Counts);
            Total := Total + Counts.Rows;
            Errors := Errors + Counts.Error_Rows;
         end loop;
         Assert (Total = 172 and Errors = 22, "all inverse rows");
      end Replay_Inverse;

      procedure Replay_Coefficients (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Replay_Coefficients (Nan, Pos_Inf, Neg_Inf : Real) is
         use Fixture_Reader;
         Data : Table := Read
           (if Wide then "tests/data/region5_coefficients.tsv"
            else "tests/data/region5_coefficients_f32.tsv");
         Count, Errors : Natural := 0;
         Eps : constant Long_Float := 2.0 ** (1 - Real'Machine_Mantissa);
      begin
         --  This table has no header. The reader retains its first row there.
         Data.Rows.Prepend (Row'(1, Data.Columns));
         --  Given every coefficient row, when replayed, then its bound holds.
         for R of Data.Rows loop
            declare
               function N (I : Positive) return Long_Float is
                 (Finite_Number (Field (R, I), R.Line));
               C : constant R5.Coefficients_Result :=
                 R5.Region5_Thermal_Coefficients
                   (Convert (Number (Field (R, 2), R.Line),
                             Nan, Pos_Inf, Neg_Inf),
                    Convert (Number (Field (R, 3), R.Line),
                             Nan, Pos_Inf, Neg_Inf));
            begin
               if Field (R, 4) /= "-" then
                  Assert (not C.Ok, "coefficient error");
                  Assert ((if C.Failure.Kind = Invalid_Input then
                    "InvalidInput:" else "OutOfRange:") &
                    C.Failure.Name.all = Field (R, 4), "error kind and name");
                  Errors := Errors + 1;
               else
                  Assert (C.Ok, "coefficient value");
                  for I in 1 .. 3 loop
                     Assert (abs (Long_Float (C.Value (I)) - N (3 * I + 2))
                       <= N (3 * I + 3) * N (3 * I + 4) * Eps,
                       "coefficient fixture bound, line" & R.Line'Image);
                  end loop;
                  Assert (C.Value (1) > 0.0 and C.Value (2) > 0.0,
                          "positive alpha and kappa");
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Assert (Count = 20 and Errors = 10, "all coefficient rows");
      end Replay_Coefficients;

      function Solve (P, X : Real; H : Boolean)
        return R5.Core.Values.State_Result;
      function Solve (P, X : Real; H : Boolean)
        return R5.Core.Values.State_Result is
        (if H then R5.Region5_Ph (P, X) else R5.Region5_Ps (P, X));

      procedure Check_Region5 (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Check_Region5 (Nan, Pos_Inf, Neg_Inf : Real) is
         type Points is array (Positive range <>) of Real;
         Ps : constant Points := [1.0e-6, 0.5, 30.0, 50.0, 50.0];
         Ts : constant Points := [1073.15, 1500.0, 2000.0, 1073.15, 2273.15];
         Eps : constant Long_Float := 2.0 ** (1 - Real'Machine_Mantissa);
      begin
         --  Given range points, when evaluated, then energy is conserved.
         for I in Ps'Range loop
            declare
               St : constant R5.Core.Values.State :=
                 R5.Region5 (Ps (I), Ts (I)).Value;
               Energy : constant Long_Float := Long_Float (St.U) +
                 1000.0 * Long_Float (St.P) * Long_Float (St.V);
            begin
               Assert (abs (Long_Float (St.H) - Energy) <=
                 Long_Float'Max (1.0e-12, 8.0 * Eps) * abs Energy, "energy");
               Assert (St.Cp > St.Cv and St.Cv > 0.0, "stable heat capacity");
               Assert (abs (Long_Float (St.Rho) * Long_Float (St.V) - 1.0)
                 <= 8.0 * Eps, "reciprocal density");
               Assert (St.P = Ps (I) and St.T = Ts (I), "inputs kept");
            end;
         end loop;
         --  Given invalid inputs, when checked, then p precedes t.
         Assert (R5.Region5 (Nan, Nan).Failure.Name.all = "p", "nan p");
         Assert (R5.Region5 (51.0, Nan).Failure.Kind = Out_Of_Range,
                 "range p first");
         for T of Points'[1073.0, 2273.16] loop
            Assert (R5.Region5 (1.0, T).Failure.Name.all = "t", "t range");
         end loop;
         for P of Points'[0.0, -1.0, Pos_Inf, Neg_Inf] loop
            Assert (R5.Region5 (P, 1500.0).Failure.Kind = Invalid_Input,
                    "invalid p");
         end loop;
         Assert (R5.Region5 (1.0, Nan).Failure.Name.all = "t", "nan t");
         for T of Points'[1073.15, 2273.15] loop
            Assert (R5.Region5 (50.0, T).Ok and
                    R5.Region5 (1.0e-6, T).Ok, "rounded bounds");
         end loop;
      end Check_Region5;

      procedure Check_Inverse;
      procedure Check_Inverse is
         type Points is array (Positive range <>) of Real;
         Ps : constant Points := [0.001, 0.5, 5.0, 30.0, 50.0];
         Ts : constant Points := [1200.0, 1500.0, 2000.0];
         Eps : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);
      begin
         --  Given interior states, when inverted, then T and adjacency hold.
         for P of Ps loop
            for T of Ts loop
               declare
                  St : constant R5.Core.Values.State :=
                    R5.Region5 (P, T).Value;
               begin
                  for H in Boolean loop
                     declare
                        X : constant Real := (if H then St.H else St.S);
                        Got : constant R5.Core.Values.State :=
                          Solve (P, X, H).Value;
                        Next : constant R5.Core.Values.State :=
                          R5.Region5 (P, Real'Adjacent (Got.T, Real'Last))
                            .Value;
                     begin
                        Assert (abs (Got.T - T) <=
                          Real'Max (1.0e-9, 32.0 * Eps * T), "round trip");
                        if Wide then
                           Assert ((if H then Got.H else Got.S) <= X and
                             (if H then Next.H else Next.S) > X,
                             "adjacent lower root");
                        end if;
                     end;
                  end loop;
               end;
            end loop;
            if Wide then
               --  Given exact endpoints, when inverted, then limits hold.
               for T of Points'[1073.15, 2273.15] loop
                  declare
                     St : constant R5.Core.Values.State :=
                       R5.Region5 (P, T).Value;
                  begin
                     for H in Boolean loop
                        declare
                           X : constant Real := (if H then St.H else St.S);
                           Outside : constant Real := Real'Adjacent
                             (X, (if T < 1500.0 then Real'First
                                  else Real'Last));
                        begin
                           Assert (Solve (P, X, H).Value.T = T, "endpoint");
                           Assert (Solve (P, Outside, H).Failure.Kind =
                             Out_Of_Range, "adjacent outside endpoint");
                        end;
                     end loop;
                  end;
               end loop;
            end if;
         end loop;
      end Check_Inverse;

      procedure Check_Coefficient_Properties;
      procedure Check_Coefficient_Properties is
         type Points is array (Positive range <>) of Real;
         Ts : constant Points := [1073.15, 1500.0, 2000.0, 2273.15];
         Data : constant Fixture_Reader.Table :=
           Fixture_Reader.Read ("tests/fixtures/values.tsv");
         Count : Natural := 0;
      begin
         --  Given dilute steam, when evaluated, then ideal gas limits hold.
         for T of Ts loop
            declare
               C : constant R5.Coefficients :=
                 R5.Region5_Thermal_Coefficients (0.001, T).Value;
            begin
               Assert (abs (T * C (1) - 1.0) < 1.0e-3, "dilute alpha");
               Assert (abs (0.001 * C (2) - 1.0) < 1.0e-3, "dilute kappa");
            end;
         end loop;
         --  Given release states, when evaluated, then cp-cv and roots hold.
         for R of Data.Rows loop
            if Fixture_Reader.Field (R, 1) = "region5.h" and then
              Fixture_Reader.Field (R, 8) /= "-"
            then
               declare
                  P : constant Real := Real (Fixture_Reader.Finite_Number
                    (Fixture_Reader.Field (R, 2), R.Line));
                  T : constant Real := Real (Fixture_Reader.Finite_Number
                    (Fixture_Reader.Field (R, 3), R.Line));
                  St : constant R5.Core.Values.State :=
                    R5.Region5 (P, T).Value;
                  C : constant R5.Coefficients :=
                    R5.Region5_Thermal_Coefficients (P, T).Value;
                  Rhs : constant Long_Float := 1000.0 * Long_Float (T) *
                    Long_Float (St.V) * Long_Float (C (1)) *
                    Long_Float (C (1)) / Long_Float (C (2));
                  Eps : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);
               begin
                  Assert (abs (Long_Float (St.Cp) - Long_Float (St.Cv) - Rhs)
                    < (if Wide then 1.0e-9 else 1.0e-5) * abs Rhs,
                    "heat capacity identity");
                  Assert (abs (R5.Region5_Ph (P, St.H).Value.T - T)
                    <= Real'Max (1.0e-9, 32.0 * Eps * T), "release ph");
                  Assert (abs (R5.Region5_Ps (P, St.S).Value.T - T)
                    <= Real'Max (1.0e-9, 32.0 * Eps * T), "release ps");
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count = 3, "three release states");
      end Check_Coefficient_Properties;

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
         Replay_Inverse (Nan, Pos_Inf, Neg_Inf);
         Replay_Coefficients (Nan, Pos_Inf, Neg_Inf);
         Check_Region5 (Nan, Pos_Inf, Neg_Inf);
         Check_Inverse;
         Check_Coefficient_Properties;
         Check_Conductivity (Nan);
      end Run;
   end Checks;

   package Float_Checks is new Checks (Float);
   package Double_Checks is new Checks (Long_Float);
   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Check_Rounding;
   procedure Check_Rounding is
      package Small is new Ricemath_Steam.Generic_Region5 (Float);
      package Wide is new Ricemath_Steam.Generic_Region5 (Long_Float);
      A : constant Small.Core.Values.State :=
        Small.Region5 (30.0, 1500.0).Value;
      B : constant Wide.Core.Values.State :=
        Wide.Region5 (30.0, 1500.0).Value;
   begin
      --  Given exact inputs, when f32 is used, then rounding is done once.
      Assert (A.H = Float (B.H) and A.W = Float (B.W), "round once");
      --  Given subnormal p, when derivatives overflow, then No_Value holds.
      Assert (Wide.Region5_Thermal_Coefficients
        (Double_Bits (1), 1500.0).Failure.Kind = No_Value, "subnormal p");
   end Check_Rounding;

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Rounding;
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
      return AUnit.Format ("Regions 1, 2, 5 and conductivity");
   end Name;
end Region_Tests;
