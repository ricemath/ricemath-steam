with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_State_Uncertain;

package body State_Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;
   use Ada.Numerics.Long_Elementary_Functions;

   package U is new Generic_State_Uncertain (Long_Float);
   package M renames U.Uncertain;
   package UF is new Generic_State_Uncertain (Float);
   package R1 is new Generic_Region1 (Long_Float);
   package R1F is new Generic_Region1 (Float);
   package Sel is new Generic_Select (Long_Float);
   use type M.Note_Kind;

   Reference : constant String := "tests/data/uncertain_reference.tsv";
   Names : constant array (1 .. 20) of access constant String :=
     [new String'("state_pt"), new String'("region1"),
      new String'("region2"), new String'("region2_metastable"),
      new String'("region3"), new String'("region3_pt"),
      new String'("region5"), new String'("region5_ph"),
      new String'("region5_ps"), new String'("saturated_liquid"),
      new String'("saturated_vapor"), new String'("saturated_liquid_region3"),
      new String'("saturated_vapor_region3"), new String'("quality_ph"),
      new String'("quality_ps"), new String'("wet_properties_px"),
      new String'("conductivity_background"),
      new String'("state_ph"), new String'("state_ps"),
      new String'("thermal_coefficients_pt")];

   function Near (A, B : Long_Float; Tol : Long_Float) return Boolean is
     (abs (A - B) <= Tol * abs B + 1.0e-300);

   function Single (R : M.Result) return U.Vector_Result;
   function Single (R : M.Result) return U.Vector_Result is
     (if R.Ok then (Ok => True, Count => 1, Items => [1 => R.Item,
                                                      others => <>])
      else (Ok => False, Failure => R.Failure));

   function Call (Name : String; A, B : Long_Float; Std : Long_Float)
     return U.Vector_Result;
   function Call (Name : String; A, B : Long_Float; Std : Long_Float)
     return U.Vector_Result
   is
      Ma : constant M.Measured := (Value => A, Std_Dev => Std);
      Mb : constant M.Measured := (Value => B, Std_Dev => Std);
   begin
      if Name = "state_pt" then return U.State_Pt (Ma, Mb);
      elsif Name = "state_ph" then return U.State_Ph (Ma, Mb);
      elsif Name = "state_ps" then return U.State_Ps (Ma, Mb);
      elsif Name = "thermal_coefficients_pt" then
         return U.Thermal_Coefficients_Pt (Ma, Mb);
      elsif Name = "region1" then return U.Region1 (Ma, Mb);
      elsif Name = "region2" then return U.Region2 (Ma, Mb);
      elsif Name = "region2_metastable" then
         return U.Region2_Metastable (Ma, Mb);
      elsif Name = "region3" then return U.Region3 (Ma, Mb);
      elsif Name = "region3_pt" then return U.Region3_Pt (Ma, Mb);
      elsif Name = "region5" then return U.Region5 (Ma, Mb);
      elsif Name = "region5_ph" then return U.Region5_Ph (Ma, Mb);
      elsif Name = "region5_ps" then return U.Region5_Ps (Ma, Mb);
      elsif Name = "saturated_liquid" then return U.Saturated_Liquid (Ma);
      elsif Name = "saturated_vapor" then return U.Saturated_Vapor (Ma);
      elsif Name = "saturated_liquid_region3" then
         return U.Saturated_Liquid_Region3 (Ma);
      elsif Name = "saturated_vapor_region3" then
         return U.Saturated_Vapor_Region3 (Ma);
      elsif Name = "quality_ph" then return Single (U.Quality_Ph (Ma, Mb));
      elsif Name = "quality_ps" then return Single (U.Quality_Ps (Ma, Mb));
      elsif Name = "wet_properties_px" then
         return U.Wet_Properties_Px (Ma, Mb);
      else
         return Single (U.Thermal_Conductivity_Background (Ma, Mb));
      end if;
   end Call;

   --  Rows "name <TAB> a,b <TAB> index <TAB> value <TAB> gradient...".
   procedure Check_Name (Name : String);
   procedure Check_Name (Name : String) is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
            Cut : array (1 .. 8) of Natural := [others => 0];
            K : Natural := 0;
         begin
            for I in L'Range loop
               if L (I) = ASCII.HT and then K < 8 then
                  K := K + 1;
                  Cut (K) := I;
               end if;
            end loop;
            if K >= 4 and then L (L'First) /= '#'
              and then L (L'First .. Cut (1) - 1) = Name
            then
               declare
                  Inp : constant String := L (Cut (1) + 1 .. Cut (2) - 1);
                  Comma : Natural := 0;
                  Index : constant Natural :=
                    Natural'Value (L (Cut (2) + 1 .. Cut (3) - 1));
                  Val : constant Long_Float :=
                    Long_Float'Value (L (Cut (3) + 1 .. Cut (4) - 1));
                  Ends : constant Natural := (if K >= 5 then Cut (5) - 1
                                              else L'Last);
                  G1 : constant Long_Float :=
                    Long_Float'Value (L (Cut (4) + 1 .. Ends));
                  G2 : constant Long_Float :=
                    (if K >= 5
                     then Long_Float'Value (L (Cut (5) + 1 .. L'Last))
                     else 0.0);
               begin
                  for I in Inp'Range loop
                     if Inp (I) = ',' then
                        Comma := I;
                     end if;
                  end loop;
                  declare
                     A : constant Long_Float :=
                       Long_Float'Value
                         (Inp (Inp'First .. (if Comma = 0 then Inp'Last
                                             else Comma - 1)));
                     B : constant Long_Float :=
                       (if Comma = 0 then 0.0
                        else Long_Float'Value (Inp (Comma + 1 .. Inp'Last)));
                     R : constant U.Vector_Result := Call (Name, A, B, 1.0);
                     O : M.Output;
                  begin
                     Assert (R.Ok, Name & " ok");
                     O := R.Items (Index + 1);
                     Assert (Near (Long_Float (M.Value (O)), Val, 1.0e-9),
                             Name & " value" & Index'Image);
                     Assert (Near (M.Slope (O, 1), G1, 1.0e-9),
                             Name & Index'Image & M.Slope (O, 1)'Image
                             & G1'Image & Inp);
                     if K >= 5 then
                        Assert (Near (M.Slope (O, 2), G2, 1.0e-9),
                                Name & Index'Image & M.Slope (O, 2)'Image
                                & G2'Image & Inp);
                     end if;
                     Assert (Near (Long_Float (M.Std_Dev (O)),
                                   Sqrt (G1 * G1 + G2 * G2), 1.0e-9),
                             Name & " std_dev");
                     Seen := Seen + 1;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen > 0, Name & " has reference rows");
   end Check_Name;

   procedure Reference_Rows (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reference_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for N of Names loop
         Check_Name (N.all);
      end loop;
   end Reference_Rows;

   procedure Plain_Bits (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Plain_Bits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Plain : constant R1.Core.Values.State_Result := R1.Region1 (3.0, 300.0);
      Unc : constant U.Vector_Result :=
        U.Region1 ((3.0, 0.1), (300.0, 0.5));
      Q : constant Sel.Core.Values.Real_Result := Sel.Quality_Ph (1.0, 1500.0);
      Qu : constant U.Result :=
        U.Quality_Ph ((1.0, 0.0), (1500.0, 0.0));
   begin
      Assert (Plain.Ok and Unc.Ok and Q.Ok and Qu.Ok, "ok");
      Assert (Unc.Count = 10, "ten outputs");
      Assert (M.Value (Unc.Items (3)) = Plain.Value.Rho, "rho bits");
      Assert (M.Value (Unc.Items (6)) = Plain.Value.H, "h bits");
      Assert (M.Value (Unc.Items (10)) = Plain.Value.W, "w bits");
      Assert (M.Value (Qu.Item) = Q.Value, "quality bits");
      declare
         Fp : constant R1F.Core.Values.State_Result :=
           R1F.Region1 (3.0, 300.0);
         Fu : constant UF.Vector_Result :=
           UF.Region1 ((3.0, 0.1), (300.0, 0.5));
      begin
         Assert (Fp.Ok and Fu.Ok, "f32 ok");
         Assert (UF.Uncertain.Value (Fu.Items (6)) = Fp.Value.H,
                 "f32 h bits");
         Assert (UF.Uncertain.Std_Dev (Fu.Items (6)) > 0.0, "f32 std_dev");
      end;
   end Plain_Bits;

   procedure Errors_And_Notes (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Errors_And_Notes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant U.Vector_Result :=
        U.Region1 ((Value => 200.0, Std_Dev => 0.0), (300.0, 0.0));
      Plain : constant R1.Core.Values.State_Result :=
        R1.Region1 (200.0, 300.0);
      Near_T : constant U.Vector_Result :=
        U.Region1 ((3.0, 0.0), (274.0, 1.0));
      Seam : constant U.Vector_Result :=
        U.Region1 ((3.0, 0.0), (273.15, 0.0));
      Neg : constant U.Vector_Result :=
        U.Region1 ((3.0, -1.0), (300.0, 0.0));
   begin
      Assert (not Bad.Ok and not Plain.Ok, "range error as plain");
      Assert (Bad.Failure.Kind'Image = Plain.Failure.Kind'Image, "same error");
      Assert (Near_T.Ok, "near-limit result is complete");
      Assert (M.Kind (Near_T.Items (6)) = M.Near_Limit
              and then M.Note_Input (Near_T.Items (6)) = "t",
              "near_limit t");
      Assert (Seam.Ok and then M.Kind (Seam.Items (1)) = M.Unavailable,
              "unavailable at the range edge");
      Assert (not Neg.Ok, "negative std_dev");
   end Errors_And_Notes;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Reference_Rows'Access, "state reference rows");
      Register_Routine (T, Plain_Bits'Access, "state plain bits");
      Register_Routine (T, Errors_And_Notes'Access, "state errors and notes");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("State uncertain forms");
   end Name;
end State_Uncertain_Tests;
