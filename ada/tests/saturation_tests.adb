with Ada.Unchecked_Conversion;
with Ada.Strings.Fixed;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Steam.Generic_Region3;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
package body Saturation_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;
   function Bits32 is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   function Bits64 is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   generic
      type Real is digits <>;
   procedure Checks (Nan, Inf, Neg_Inf : Real);
   procedure Checks (Nan, Inf, Neg_Inf : Real) is
      use Fixture_Reader;
      package R3 is new Generic_Region3 (Real);
      package R4 is new Generic_Region4 (Real);
      package R1 is new Generic_Region1 (Real);
      package R2 is new Generic_Region2 (Real);
      Wide : constant Boolean := Real'Machine_Mantissa = 53;
      Eps : constant Long_Float := 2.0 ** (1 - Real'Machine_Mantissa);
      function Arg (R : Row; I : Positive) return Real;
      function Arg (R : Row; I : Positive) return Real is
         N : constant Numeric := Number (Field (R, I), R.Line);
      begin
         return (case N.Kind is
           when Finite => Real (N.Value), when Not_A_Number => Nan,
           when Plus_Infinity => Inf, when Minus_Infinity => Neg_Inf,
           when Missing => 0.0);
      end Arg;
      procedure Replay (File, Name : String; Rows, Errors : Natural);
      procedure Replay (File, Name : String; Rows, Errors : Natural) is
         Data : constant Table := Read
           (File & (if Wide then ".tsv" else "_f32.tsv"));
         Count, Bad : Natural := 0;
         Short : constant Boolean := Column (Data, "error") = 3;
         Ec : constant Positive := (if Short then 3 else 4);
      begin
         --  Given generated rows, when evaluated, then O, T and errors hold.
         for R of Data.Rows loop
            declare
               Key : constant String := Field (R, 1);
               Dot : constant Natural := Ada.Strings.Fixed.Index (Key, ".");
               Fn : constant String := Key (1 .. (if Dot = 0 then
                 Key'Last else Dot - 1));
               F : constant String := (if Dot = 0 then "" else
                 Key (Dot + 1 .. Key'Last));
               S : R3.Core.Values.State_Result;
               V : R4.Core.Values.Real_Result;
               Y, O, Bound : Long_Float;
               function N (I : Positive) return Long_Float is
                 (Finite_Number (Field (R, I), R.Line));
            begin
               if Fn = Name then
                  Count := Count + 1;
                  if Fn = "region3" then
                     S := R3.Region3 (Arg (R, 2), Arg (R, 3));
                  elsif Fn = "region3_pt" then
                     S := R3.Region3_Pt (Arg (R, 2), Arg (R, 3));
                  elsif Fn = "saturated_liquid_region3" then
                     S := R3.Saturated_Liquid_Region3 (Arg (R, 2));
                  elsif Fn = "saturated_vapor_region3" then
                     S := R3.Saturated_Vapor_Region3 (Arg (R, 2));
                  elsif Fn = "saturation_pressure" then
                     V := R4.Saturation_Pressure (Arg (R, 2));
                  elsif Fn = "saturation_temperature" then
                     V := R4.Saturation_Temperature (Arg (R, 2));
                  elsif Fn = "saturation_pressure_slope" then
                     V := R4.Saturation_Pressure_Slope (Arg (R, 2));
                  elsif Fn = "saturation_temperature_slope" then
                     V := R4.Saturation_Temperature_Slope (Arg (R, 2));
                  else
                     V := R4.Vaporization_Enthalpy (Arg (R, 2));
                  end if;
                  if Dot > 0 or Fn = "region3" or Fn = "region3_pt"
                    or Short
                  then
                     V := (if S.Ok then (Ok => True, Value =>
                       (if F = "p" then S.Value.P elsif F = "v" then
                        S.Value.V elsif F = "rho" then S.Value.Rho
                        elsif F = "u" then S.Value.U elsif F = "h" then
                        S.Value.H elsif F = "s" then S.Value.S
                        elsif F = "cp" then S.Value.Cp elsif F = "cv" then
                        S.Value.Cv else S.Value.W)) else
                       (Ok => False, Failure => S.Failure));
                  end if;
                  if Field (R, Ec) /= "-" then
                     Bad := Bad + 1;
                     Assert (not V.Ok, Key & R.Line'Image & " error");
                     Assert ((case V.Failure.Kind is
                       when Invalid_Input => "InvalidInput:",
                       when Out_Of_Range => "OutOfRange:",
                       when No_Value => "NoValue") &
                       (if V.Failure.Kind = No_Value then "" else
                        V.Failure.Name.all) = Field (R, Ec), "error name");
                  else
                     Assert (V.Ok, Key & R.Line'Image & " valid");
                     Y := Long_Float (V.Value);
                     O := N (Ec + 1);
                     Bound := N (Ec + 2) * N (Ec + 3) * Eps;
                     Assert (abs (Y - O) <= Bound,
                       Key & R.Line'Image & " bounds" &
                       Long_Float'Image (abs (Y - O) / Bound));
                     if not Short and then Field (R, 8) /= "-" then
                        Assert (abs (Y - N (8)) <= Bound + N (9), "route T");
                     end if;
                  end if;
               end if;
            end;
         end loop;
         Assert (Count = Rows and Bad = Errors, Name & " row counts");
      end Replay;
      procedure Properties;
      procedure Properties is
         Last_P : Real := 0.0;
         Last_L : Real := 1000.0;
         Last_V : Real := 0.0;
         Last_Dh : Real := 3000.0;
         Tol : constant Long_Float := (if Wide then 1.0e-11 else 2.0e-6);
      begin
         --  Given rising density, when evaluated, then pressure rises.
         for I in 0 .. 3 loop
            declare
               S : constant R3.Core.Values.State :=
                 R3.Region3 (Real (100 + 200 * I), 700.0).Value;
            begin
               Assert (S.P > Last_P, "pressure rises"); Last_P := S.P;
               Assert (abs (Long_Float (S.H) - Long_Float (S.U) -
                 1000.0 * Long_Float (S.P) * Long_Float (S.V)) <=
                 Tol * Long_Float (S.H), "energy identity");
               Assert (S.Cp > S.Cv and S.Cv > 0.0, "heat capacities");
            end;
         end loop;
         --  Given rising t, when phase roots are solved, then trends hold.
         for I in 0 .. 47 loop
            declare
               T : constant Real := Real (623.15 + Long_Float (I) * 0.5);
               L : constant R3.Core.Values.State :=
                 R3.Saturated_Liquid_Region3 (T).Value;
               V : constant R3.Core.Values.State :=
                 R3.Saturated_Vapor_Region3 (T).Value;
            begin
               Assert (L.Rho > 322.0 and V.Rho < 322.0, "phase order");
               Assert (L.Rho < Last_L and V.Rho > Last_V and
                 V.H - L.H < Last_Dh, "phase trends");
               Last_L := L.Rho; Last_V := V.Rho; Last_Dh := V.H - L.H;
            end;
         end loop;
         --  Given line temperatures, when inverted, then t is recovered.
         for I in 0 .. 7 loop
            declare
               T : constant Real := Real (273.15 + Long_Float (I) * 50.0);
               P : constant Real := R4.Saturation_Pressure (T).Value;
               Back : constant Real := R4.Saturation_Temperature (P).Value;
            begin
               Assert (abs (Long_Float (Back - T)) <= Tol *
                 Long_Float (T), "saturation round trip");
            end;
         end loop;
         Assert (R3.Region3 (500.0, 623.15).Ok and
           R3.Region3 (500.0, 863.15).Ok, "rounded bounds");
         Assert (R3.Region3_Pt (101.0, Nan).Failure.Name.all = "p",
           "p range before t nan");
         Assert (R4.Saturation_Temperature (0.0006).Failure.Kind =
           Out_Of_Range, "below lower end");
         declare
            T : constant Real := 623.15;
            P : constant Long_Float := R4.Pressure (Long_Float (T));
            L : constant R3.Core.Values.State :=
              R3.Saturated_Liquid_Region3 (T).Value;
            V : constant R3.Core.Values.State :=
              R3.Saturated_Vapor_Region3 (T).Value;
            A : constant R1.Core.Values.State :=
              R1.Region1 (Real (P), T).Value;
            B : constant R2.Core.Values.State :=
              R2.Region2 (Real (P), T).Value;
         begin
            Assert (abs (L.Rho - A.Rho) <= 2.0e-4 * A.Rho and
              abs (V.Rho - B.Rho) <= 2.0e-4 * B.Rho, "region join");
         end;
      end Properties;
   begin
      Replay ("tests/fixtures/values", "region3", 784, 96);
      Replay ("tests/fixtures/values", "saturation_pressure", 24, 7);
      Replay ("tests/fixtures/values", "saturation_temperature", 22, 7);
      Replay ("tests/data/region3_pt",
              "region3_pt", 197, 22);
      Replay ("tests/data/saturation_region3",
              "saturated_liquid_region3", 44, 4);
      Replay ("tests/data/saturation_region3",
              "saturated_vapor_region3", 44, 4);
      Replay ("tests/data/saturation_slope",
              "saturation_pressure_slope", 35, 5);
      Replay ("tests/data/saturation_slope",
              "saturation_temperature_slope", 35, 5);
      Replay ("tests/data/saturation_slope",
              "vaporization_enthalpy", 13, 5);
      Properties;
   end Checks;
   procedure F32 is new Checks (Float);
   procedure F64 is new Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F32 (Bits32 (16#7FC0_0000#), Bits32 (16#7F80_0000#),
           Bits32 (16#FF80_0000#));
      F64 (Bits64 (16#7FF8_0000_0000_0000#), Bits64 (16#7FF0_0000_0000_0000#),
           Bits64 (16#FFF0_0000_0000_0000#));
   end Run;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run'Access, "Region 3 and 4 replay and properties");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Saturation and dense fluid");
   end Name;
end Saturation_Tests;
