with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Conductivity_Critical;
with Ricemath_Steam.Generic_Dielectric;
with Ricemath_Steam.Generic_Refractive;
with Ricemath_Steam.Generic_Region2_Metastable;

package body Fluid_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;

   function Float_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   function Double_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   generic
      type Real is digits <>;
      Nan : Real;
   package Checks is
      procedure Run;
   end Checks;

   package body Checks is
      package Diel is new Ricemath_Steam.Generic_Dielectric (Real);
      package Refr is new Ricemath_Steam.Generic_Refractive (Real);
      package Meta is new Ricemath_Steam.Generic_Region2_Metastable (Real);
      package Cond is new
        Ricemath_Steam.Generic_Conductivity_Critical (Real);
      package Replay is new Fixture_Replay (Real);

      type Table4_Row is record
         T, Molar, Eps : Long_Float;
      end record;
      type Table4_Rows is array (1 .. 10) of Table4_Row;
      --  Release R8-97 Table 4 as printed (also in tests/dielectric.rs).
      Table4 : constant Table4_Rows :=
        [(240.0, 54.337_01, 104.349_82), (300.0, 55.317_35, 77.747_35),
         (300.0, 55.561_48, 78.112_69), (300.0, 68.692_65, 103.696_32),
         (650.0, 2.246_92, 1.267_15), (650.0, 40.310_90, 17.717_33),
         (650.0, 52.586_36, 26.621_32), (870.0, 1.452_75, 1.127_21),
         (870.0, 20.989_27, 4.982_81), (870.0, 45.013_76, 15.097_46)];

      procedure Check_Error
        (E : Errors.Error; Kind : Error_Kind; Name : String);
      procedure Check_Error
        (E : Errors.Error; Kind : Error_Kind; Name : String) is
      begin
         Assert (E.Kind = Kind, "error kind");
         Assert (E.Name.all = Name, "error input name " & E.Name.all);
      end Check_Error;

      procedure Dielectric_Table;
      procedure Dielectric_Table is
         Tol : constant Long_Float :=
           (if Real'Machine_Mantissa = 53 then 3.0e-5 else 2.0e-3);
      begin
         --  Given release Table 4, when evaluated, then eps agrees.
         for R of Table4 loop
            declare
               V : constant Diel.Core.Values.Real_Result :=
                 Diel.Dielectric_Constant
                   (Real (R.T), Real (R.Molar * 18.015_268));
            begin
               Assert (V.Ok and then
                 abs (Long_Float (V.Value) - R.Eps) <= Tol,
                 "dielectric constant of Table 4");
            end;
         end loop;
         --  Given vacuum density, when evaluated, then eps is 1.
         Assert (abs (Long_Float (Diel.Dielectric_Constant (500.0, 0.0).Value)
                      - 1.0) < 1.0e-6, "vacuum gives 1");
         --  Given invalid input, when evaluated, then the error names it.
         Check_Error (Diel.Dielectric_Constant (Nan, 1.0).Failure,
           Invalid_Input, "t");
         Check_Error (Diel.Dielectric_Constant (300.0, -1.0).Failure,
           Invalid_Input, "rho");
         Check_Error (Diel.Dielectric_Constant (237.0, 1.0).Failure,
           Out_Of_Range, "t");
         Check_Error (Diel.Dielectric_Constant (300.0, 1301.0).Failure,
           Out_Of_Range, "rho");
      end Dielectric_Table;

      procedure Refractive_Checks;
      procedure Refractive_Checks is
         V : constant Refr.Core.Values.Real_Result :=
           Refr.Refractive_Index (273.15, 999.84, 0.589);
      begin
         --  Given release Table 3 (0 C, 0.1 MPa, 0.589 um), then n agrees.
         Assert (V.Ok and then abs (Long_Float (V.Value) - 1.334_344)
                 <= 2.0e-5, "refractive index of Table 3");
         Assert (abs (Long_Float (Refr.Refractive_Index
                 (300.0, 0.0, 0.589).Value) - 1.0) < 1.0e-6, "vacuum gives 1");
         Check_Error (Refr.Refractive_Index (300.0, 1.0, Nan).Failure,
           Invalid_Input, "wavelength");
         Check_Error (Refr.Refractive_Index (300.0, 1.0, 1.2).Failure,
           Out_Of_Range, "wavelength");
         Check_Error (Refr.Refractive_Index (260.0, 1.0, 0.589).Failure,
           Out_Of_Range, "t");
         Check_Error (Refr.Refractive_Index (300.0, -1.0, 0.589).Failure,
           Invalid_Input, "rho");
      end Refractive_Checks;

      procedure Conductivity_Rows;
      procedure Conductivity_Rows is
         --  The Float test reads the rows of the f32 inputs (see the generator).
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read
           (if Real'Machine_Mantissa = 53
            then "tests/data/conductivity_critical.tsv"
            else "tests/data/conductivity_critical_f32.tsv");
         Count : Natural := 0;
         Rel : constant Long_Float :=
           (if Real'Machine_Mantissa = 53 then 1.0e-8 else 1.0e-5);
      begin
         --  Given the generator rows, when evaluated, then they agree.
         for R of Data.Rows loop
            if Fixture_Reader.Field (R, 1) = "thermal_conductivity_rho_t"
              and then Fixture_Reader.Field (R, 4) = "-"
            then
               declare
                  Rho : constant Long_Float :=
                    Fixture_Reader.Finite_Number
                      (Fixture_Reader.Field (R, 2), R.Line);
                  T : constant Long_Float :=
                    Fixture_Reader.Finite_Number
                      (Fixture_Reader.Field (R, 3), R.Line);
                  Want : constant Long_Float :=
                    Fixture_Reader.Finite_Number
                      (Fixture_Reader.Field (R, 5), R.Line);
                  Got : constant Cond.Core.Values.Real_Result :=
                    Cond.Thermal_Conductivity_Rho_T (Real (Rho), Real (T));
               begin
                  Assert (Got.Ok and then
                    abs (Long_Float (Got.Value) - Want) <= Rel * abs Want,
                    "conductivity row" & R.Line'Image);
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count >= 4, "conductivity rows replayed");
         Check_Error (Cond.Thermal_Conductivity_Rho_T (Nan, 700.0).Failure,
           Invalid_Input, "rho");
         Check_Error (Cond.Thermal_Conductivity_Rho_T (0.0, 700.0).Failure,
           Invalid_Input, "rho");
         Check_Error (Cond.Thermal_Conductivity_Rho_T (300.0, Nan).Failure,
           Invalid_Input, "t");
         Check_Error (Cond.Thermal_Conductivity_Rho_T (300.0, 600.0).Failure,
           Out_Of_Range, "t");
      end Conductivity_Rows;

      procedure Metastable_Rows;
      procedure Metastable_Rows is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read
           (if Real'Machine_Mantissa = 53
            then "tests/data/region2_metastable.tsv"
            else "tests/data/region2_metastable_f32.tsv");
         Counts : Replay.Report;
         function Input (N : Fixture_Reader.Numeric) return Real is
           (case N.Kind is
               when Fixture_Reader.Finite => Real (N.Value),
               when others => Nan);
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result;
         function Evaluate
           (Args : Replay.Arguments; Field : String)
            return Replay.Values.Real_Result
         is
            R : constant Meta.Core.Values.State_Result :=
              Meta.Region2_Metastable (Input (Args (1)), Input (Args (2)));
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            end if;
            return (Ok => True, Value =>
              (if Field = "v" then R.Value.V
               elsif Field = "rho" then R.Value.Rho
               elsif Field = "u" then R.Value.U
               elsif Field = "h" then R.Value.H
               elsif Field = "s" then R.Value.S
               elsif Field = "cp" then R.Value.Cp
               elsif Field = "cv" then R.Value.Cv
               else R.Value.W));
         end Evaluate;
      begin
         --  Given the generator rows, when replayed, then all agree.
         Replay.Run (Data, "region2_metastable", Evaluate'Access, Counts);
         Assert (Counts.Rows >= 100, "metastable rows replayed");
         --  Given invalid input, when evaluated, then the error names it.
         Check_Error (Meta.Region2_Metastable (Nan, 450.0).Failure,
           Invalid_Input, "p");
         Check_Error (Meta.Region2_Metastable (0.0006, 450.0).Failure,
           Out_Of_Range, "p");
         Check_Error (Meta.Region2_Metastable (1.0, Nan).Failure,
           Invalid_Input, "t");
         Check_Error (Meta.Region2_Metastable (1.0, 300.0).Failure,
           Out_Of_Range, "t");
         Check_Error (Meta.Region2_Metastable (1.0, 454.0).Failure,
           Out_Of_Range, "t");
      end Metastable_Rows;

      procedure Run is
      begin
         Dielectric_Table;
         Refractive_Checks;
         Conductivity_Rows;
         Metastable_Rows;
      end Run;
   end Checks;

   package Float_Checks is new Checks (Float, Float_Bits (16#7FC0_0000#));
   package Double_Checks is new Checks
     (Long_Float, Double_Bits (16#7FF8_0000_0000_0000#));

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Run;
   end Run_Float;

   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Double (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Double_Checks.Run;
   end Run_Double;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run_Float'Access, "fluid f32");
      Register_Routine (T, Run_Double'Access, "fluid f64");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("dielectric, refractive, metastable, rho-t");
   end Name;
end Fluid_Tests;
