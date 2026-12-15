with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Surface;
with Ricemath_Steam.Generic_Viscosity;

package body Transport_Tests is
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
      package Surface is new Ricemath_Steam.Generic_Surface (Real);
      package Viscous is new Ricemath_Steam.Generic_Viscosity (Real);
      package Replay is new Fixture_Replay (Real);
      type Points is array (Positive range <>) of Real;
      function V (X : Long_Float) return Real is (Real (X));
      procedure Check_Replay (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Surface_Properties;
      procedure Viscosity_Properties;
      procedure Check_Inputs (Nan, Pos_Inf, Neg_Inf : Real);
      procedure Surface_Error
        (T : Real; Kind : Error_Kind; Reason : String);
      procedure Viscosity_Error
        (Rho, T : Real; Kind : Error_Kind; Name, Reason : String);

      procedure Check_Replay (Nan, Pos_Inf, Neg_Inf : Real) is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read
           (if Real'Machine_Mantissa = 53 then "tests/fixtures/values.tsv"
            else "tests/fixtures/values_f32.tsv");
         Mu : Boolean := False;
         Counts : Replay.Report;
         function Input (N : Fixture_Reader.Numeric) return Real is
           (case N.Kind is
               when Fixture_Reader.Finite => V (N.Value),
               when Fixture_Reader.Not_A_Number => Nan,
               when Fixture_Reader.Plus_Infinity => Pos_Inf,
               when Fixture_Reader.Minus_Infinity => Neg_Inf,
               when Fixture_Reader.Missing => 0.0);
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result;
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result
         is
         begin
            Assert (Field = "", "scalar fixture");
            if Mu then
               declare
                  R : constant Viscous.Core.Values.Real_Result :=
                    Viscous.Viscosity (Input (Args (1)), Input (Args (2)));
               begin
                  return (if R.Ok then (Ok => True, Value => R.Value)
                    else (Ok => False, Failure => R.Failure));
               end;
            end if;
            declare
               R : constant Surface.Core.Values.Real_Result :=
                 Surface.Surface_Tension (Input (Args (1)));
            begin
               return (if R.Ok then (Ok => True, Value => R.Value)
                 else (Ok => False, Failure => R.Failure));
            end;
         end Evaluate;
      begin
         --  Given every fixture row, when replayed, then O, T and P pass.
         for I in 1 .. 2 loop
            Mu := I = 2;
            Replay.Run (Data, (if Mu then "viscosity" else "surface_tension"),
              Evaluate'Access, Counts);
            Assert (Counts.Rows = (if Mu then 95 else 19)
              and Counts.Error_Rows = (if Mu then 11 else 7)
              and Counts.T_Rows = (if Real'Machine_Mantissa /= 53 then 0
                                   elsif Mu then 11 else 2),
              "all transport fixture rows replayed");
         end loop;
      end Check_Replay;

      procedure Surface_Error
        (T : Real; Kind : Error_Kind; Reason : String)
      is
         R : constant Surface.Core.Values.Real_Result :=
           Surface.Surface_Tension (T);
      begin
         Assert (not R.Ok and then R.Failure.Kind = Kind, "surface kind");
         Assert (R.Failure.Name.all = "t", "surface input name");
         Assert (R.Failure.Reason.all = Reason, "surface reason");
      end Surface_Error;

      procedure Viscosity_Error
        (Rho, T : Real; Kind : Error_Kind; Name, Reason : String)
      is
         R : constant Viscous.Core.Values.Real_Result :=
           Viscous.Viscosity (Rho, T);
      begin
         Assert (not R.Ok and then R.Failure.Kind = Kind, "viscosity kind");
         Assert (R.Failure.Name.all = Name, "viscosity input name");
         Assert (R.Failure.Reason.all = Reason, "viscosity reason");
      end Viscosity_Error;

      procedure Surface_Properties is
         Previous : Real := Surface.Surface_Tension (V (273.15)).Value;
         Critical : constant Real :=
           Surface.Surface_Tension (V (647.096)).Value;
      begin
         --  Given Tc, when evaluated, then sigma is exactly positive zero.
         Assert (Critical = 0.0 and then
           Real'Copy_Sign (1.0, Critical) = 1.0, "positive zero at Tc");
         --  Given rising T, when evaluated, then sigma decreases and is > 0.
         for I in 1 .. 374 loop
            declare
               T : constant Long_Float :=
                 273.15 + (647.0 - 273.15) * Long_Float (I) / 374.0;
               R : constant Surface.Core.Values.Real_Result :=
                 Surface.Surface_Tension (V (T));
            begin
               Assert (R.Ok and then R.Value > 0.0
                 and then R.Value < Previous, "surface decreases");
               Previous := R.Value;
            end;
         end loop;
         Assert (abs (Long_Float
           (Surface.Surface_Tension (V (373.15)).Value) - 0.058_91)
           <= 5.0e-6, "boiling surface tension");
      end Surface_Properties;

      procedure Viscosity_Properties is
         Previous : Real := 0.0;
         Densities : constant Points := [0.0, 1.0, 500.0, 1000.0];
         Temps : constant Points := [300.0, 600.0, 900.0];
      begin
         --  Given dilute gas, when T rises, then viscosity rises.
         for I in 3 .. 11 loop
            declare
               R : constant Viscous.Core.Values.Real_Result :=
                 Viscous.Viscosity (0.0, Real (I * 100));
            begin
               Assert (R.Ok and then R.Value > Previous, "dilute gas rises");
               Previous := R.Value;
            end;
         end loop;
         --  Given the Rust grid, when evaluated, then mu is finite and > 0.
         for Rho of Densities loop
            for T of Temps loop
               declare
                  R : constant Viscous.Core.Values.Real_Result :=
                    Viscous.Viscosity (Rho, T);
               begin
                  Assert (R.Ok and then R.Value > 0.0
                    and then R.Value <= Real'Last, "positive finite grid");
               end;
            end loop;
         end loop;
      end Viscosity_Properties;

      procedure Check_Inputs (Nan, Pos_Inf, Neg_Inf : Real) is
         Bad : constant Points := [Nan, Pos_Inf, Neg_Inf, -1.0, -0.0, 0.0];
         Outside : constant Points := [1.0, 273.0, V (647.1)];
         Bounds : constant Points := [V (273.15), V (1173.15)];
         Positive : constant String := "must be finite and greater than 0";
         Surface_Range : constant String := "273.15 <= t <= 647.096 K";
         Mu_Range : constant String := "273.15 K <= t <= 1173.15 K";
      begin
         --  Given bad inputs, when checked, then kind, name and text agree.
         for T of Bad loop
            Surface_Error (T, Invalid_Input, Positive);
            Viscosity_Error (0.0, T, Invalid_Input, "t", Positive);
         end loop;
         for I in 1 .. 4 loop
            Viscosity_Error (Bad (I), Nan, Invalid_Input, "rho",
              "must be finite and at least 0");
         end loop;
         for T of Outside loop
            Surface_Error (T, Out_Of_Range, Surface_Range);
         end loop;
         Viscosity_Error (0.0, 1200.0, Out_Of_Range, "t", Mu_Range);
         for T of Bounds loop
            Assert (Viscous.Viscosity (0.0, T).Ok, "rounded mu bound");
            Assert (Viscous.Viscosity (-0.0, T).Ok, "negative zero density");
         end loop;
         Assert (Surface.Surface_Tension (V (273.15)).Ok, "surface low bound");
         Surface_Error (Real'Adjacent (V (273.15), 0.0),
           Out_Of_Range, Surface_Range);
         Surface_Error (Real'Adjacent (V (647.096), Real'Last),
           Out_Of_Range, Surface_Range);
         Viscosity_Error (0.0, Real'Adjacent (V (273.15), 0.0),
           Out_Of_Range, "t", Mu_Range);
         Viscosity_Error (0.0, Real'Adjacent (V (1173.15), Real'Last),
           Out_Of_Range, "t", Mu_Range);
      end Check_Inputs;

      procedure Run (Nan, Pos_Inf, Neg_Inf : Real) is
      begin
         Check_Replay (Nan, Pos_Inf, Neg_Inf);
         Surface_Properties;
         Viscosity_Properties;
         Check_Inputs (Nan, Pos_Inf, Neg_Inf);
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
      package Surface is new Ricemath_Steam.Generic_Surface (Long_Float);
      package Viscous is new Ricemath_Steam.Generic_Viscosity (Long_Float);
      R : constant Viscous.Core.Values.Real_Result :=
        Viscous.Viscosity (Long_Float'Last, 300.0);
      Bounds : constant array (1 .. 2) of Long_Float :=
        [Long_Float (Float'Adjacent (Float (Long_Float'(273.15)), 0.0)),
         Long_Float (Float'Adjacent
           (Float (Long_Float'(647.096)), Float'Last))];
   begin
      --  Given extreme density, when evaluated, then No_Value is returned.
      Assert (not R.Ok and then R.Failure.Kind = No_Value,
        "extreme density gives an error value");
      Assert (Errors.Message (R.Failure) =
        "no value: the result is not a finite value of the type",
        "No_Value text matches Rust");
      --  Given widened f32 neighbors, when checked, then t is out of range.
      for X of Bounds loop
         declare
            S : constant Surface.Core.Values.Real_Result :=
              Surface.Surface_Tension (X);
         begin
            Assert (not S.Ok and then S.Failure.Kind = Out_Of_Range
              and then S.Failure.Name.all = "t", "widened bound neighbors");
         end;
      end loop;
      Double_Checks.Run
        (Double_Bits (16#7FF8_0000_0000_0000#),
         Double_Bits (16#7FF0_0000_0000_0000#),
         Double_Bits (16#FFF0_0000_0000_0000#));
   end Run_Double;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Run_Float'Access, "transport f32 replay and checks");
      Register_Routine
        (T, Run_Double'Access, "transport f64 replay and checks");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("surface tension and viscosity");
   end Name;
end Transport_Tests;
