with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_B23;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Steam.Generic_Dielectric;
with Ricemath_Steam.Generic_Measured;
with Ricemath_Steam.Generic_Refractive;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Viscosity;
with Ricemath_Steam.Generic_Surface;

package body Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;
   use Ada.Numerics.Long_Elementary_Functions;

   package Surface is new Generic_Surface (Long_Float);
   package B23 is new Generic_B23 (Long_Float);
   package R4 is new Generic_Region4 (Long_Float);
   package Visc is new Generic_Viscosity (Long_Float);
   package Diel is new Generic_Dielectric (Long_Float);
   package Refr is new Generic_Refractive (Long_Float);
   package M renames Surface.Uncertain;
   use type M.Note_Kind;

   Why : aliased constant String := "jump seam";
   function Two return Long_Float is (2.0);
   pragma No_Inline (Two);
   Reference : constant String := "tests/data/uncertain_reference.tsv";
   Inf : constant Long_Float := Long_Float'Last * Two;
   Nan : constant Long_Float := Inf - Inf;

   function Near (A, B : Long_Float) return Boolean is
     (abs (A - B) <= 1.0e-9 * abs B + 1.0e-300);

   type Summary is record
      Ok : Boolean;
      Value, Std, Slope : Long_Float;
   end record;

   --  Rows "name <TAB> x <TAB> index <TAB> value <TAB> gradient" of one name.
   procedure Check_Reference
     (Name : String; Call : not null access function (X : Long_Float)
      return Summary);
   procedure Check_Reference
     (Name : String; Call : not null access function (X : Long_Float)
      return Summary)
   is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
            Cut : array (1 .. 4) of Natural := [others => 0];
            K : Natural := 0;
         begin
            for I in L'Range loop
               if L (I) = ASCII.HT and then K < 4 then
                  K := K + 1;
                  Cut (K) := I;
               end if;
            end loop;
            if K = 4 and then L (L'First) /= '#'
              and then L (L'First .. Cut (1) - 1) = Name
            then
               declare
                  X : constant Long_Float :=
                    Long_Float'Value (L (Cut (1) + 1 .. Cut (2) - 1));
                  V : constant Long_Float :=
                    Long_Float'Value (L (Cut (3) + 1 .. Cut (4) - 1));
                  G : constant Long_Float :=
                    Long_Float'Value (L (Cut (4) + 1 .. L'Last));
                  R : constant Summary := Call (X);
               begin
                  Assert (R.Ok, Name & " ok");
                  Assert (Near (R.Value, V), Name & " value");
                  Assert (Near (R.Slope, G), Name & " gradient");
                  Assert (Near (R.Std, abs G), Name & " std_dev");
                  Seen := Seen + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen > 0, Name & " has reference rows");
   end Check_Reference;

   function Sum (R : M.Result) return Summary is
     (if R.Ok then (True, Long_Float (M.Value (R.Item)),
                    Long_Float (M.Std_Dev (R.Item)), M.Slope (R.Item, 1))
      else (False, 0.0, 0.0, 0.0));
   function Sum (R : R4.Uncertain.Result) return Summary is
     (if R.Ok then (True, Long_Float (R4.Uncertain.Value (R.Item)),
                    Long_Float (R4.Uncertain.Std_Dev (R.Item)),
                    R4.Uncertain.Slope (R.Item, 1))
      else (False, 0.0, 0.0, 0.0));

   function Tension (X : Long_Float) return Summary is
     (Sum (Surface.Surface_Tension ((Value => X, Std_Dev => 1.0))));
   function Pressure (X : Long_Float) return Summary is
     (Sum (R4.Saturation_Pressure ((Value => X, Std_Dev => 1.0))));
   function Temperature (X : Long_Float) return Summary is
     (Sum (R4.Saturation_Temperature ((Value => X, Std_Dev => 1.0))));

   procedure Reference_Rows (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reference_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Reference ("surface_tension", Tension'Access);
      Check_Reference ("saturation_pressure", Pressure'Access);
      Check_Reference ("saturation_temperature", Temperature'Access);
   end Reference_Rows;

   procedure B23_Forms (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure B23_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Pp : constant B23.Values.Real_Result := B23.B23_Pressure (700.0);
      Pu : constant B23.Uncertain.Result :=
        B23.B23_Pressure ((Value => 700.0, Std_Dev => 0.5));
      Tp : constant B23.Values.Real_Result := B23.B23_Temperature (50.0);
      Tu : constant B23.Uncertain.Result :=
        B23.B23_Temperature ((Value => 50.0, Std_Dev => 0.5));
      Edge : constant B23.Uncertain.Result :=
        B23.B23_Pressure ((Value => 625.0, Std_Dev => 2.0));
      Out_Of : constant B23.Uncertain.Result :=
        B23.B23_Pressure ((Value => 900.0, Std_Dev => 0.0));
      H : constant Long_Float := 1.0e-4;
   begin
      Assert (Pp.Ok and Pu.Ok and Tp.Ok and Tu.Ok, "b23 ok");
      Assert (B23.Uncertain.Value (Pu.Item) = Pp.Value, "b23 p bits");
      Assert (B23.Uncertain.Value (Tu.Item) = Tp.Value, "b23 t bits");
      Assert (Near (B23.Uncertain.Slope (Pu.Item, 1),
        (B23.Pressure (700.0 + H) - B23.Pressure (700.0 - H)) / (2.0 * H)),
        "b23 p gradient");
      Assert (Near (B23.Uncertain.Std_Dev (Tu.Item),
        0.5 * B23.Uncertain.Slope (Tu.Item, 1)), "b23 t std_dev");
      Assert (B23.Uncertain.Slope (Tu.Item, 1) > 0.0, "b23 t slope");
      Assert (Edge.Ok and then
        B23.Uncertain.Image (Edge.Item) = "near_limit: t", "b23 near_limit");
      Assert (not Out_Of.Ok, "b23 out of range");
   end B23_Forms;

   procedure Plain_Literals (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Plain_Literals (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Surface.Core.Values.Real_Result :=
        Surface.Surface_Tension (373.15);
      B : constant M.Result :=
        Surface.Surface_Tension ((Value => 373.15, Std_Dev => 0.5));
      C : constant R4.Core.Values.Real_Result :=
        R4.Saturation_Pressure (373.15);
      D : constant R4.Core.Values.Real_Result :=
        R4.Saturation_Temperature (0.1);
   begin
      Assert (A.Ok and B.Ok and C.Ok and D.Ok, "plain literals compile");
      Assert (M.Value (B.Item) = A.Value, "same bits as the plain result");
      Assert (M.Image (B.Item) = "", "no note");
   end Plain_Literals;

   procedure Exact_Input (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Exact_Input (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant M.Result :=
        Surface.Surface_Tension ((Value => 400.0, Std_Dev => 0.0));
   begin
      Assert (R.Ok and then M.Std_Dev (R.Item) = 0.0, "exact gives 0");
   end Exact_Input;

   procedure Bad_Std_Dev (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Bad_Std_Dev (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant array (1 .. 3) of Long_Float :=
        [-1.0, Inf, Nan];
   begin
      for U of Bad loop
         declare
            R : constant M.Result :=
              Surface.Surface_Tension ((Value => 400.0, Std_Dev => U));
         begin
            Assert (not R.Ok, "bad std_dev is an error");
            Assert (Errors.Message (R.Failure) =
                    "invalid input std_dev: must be finite and at least 0",
                    "names std_dev");
         end;
      end loop;
   end Bad_Std_Dev;

   procedure Limits (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Limits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Near_Edge : constant M.Result :=
        Surface.Surface_Tension ((Value => 640.0, Std_Dev => 5.0));
      Outside : constant M.Result :=
        Surface.Surface_Tension ((Value => 700.0, Std_Dev => 0.0));
      Plain : constant Surface.Core.Values.Real_Result :=
        Surface.Surface_Tension (700.0);
   begin
      Assert (Near_Edge.Ok, "near_limit is a success");
      Assert (M.Kind (Near_Edge.Item) = M.Near_Limit, "near_limit kind");
      Assert (M.Image (Near_Edge.Item) = "near_limit: t", "names the input");
      Assert (not Outside.Ok and not Plain.Ok, "outside is an error");
      Assert (Errors.Message (Outside.Failure)
              = Errors.Message (Plain.Failure), "same error as plain");
   end Limits;

   procedure Unavailable (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Unavailable (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O : constant M.Output := M.Unavailable_Output (Why'Access);
      Raised : Boolean := False;
   begin
      begin
         declare
            V : constant Long_Float := M.Value (O);
         begin
            Assert (V /= V, "unreachable");
         end;
      exception
         when Constraint_Error => Raised := True;
      end;
      Assert (Raised, "Value of unavailable raises");
      Assert (M.Image (O) = "unavailable: jump seam", "image");
      Assert (Ada.Strings.Fixed.Index (M.Image (O), "jump") > 0, "reason");
   end Unavailable;

   type Vector is array (1 .. 3) of Long_Float;
   type Many is record
      Ok  : Boolean := False;
      Bits : Boolean := False;
      Value, Std : Long_Float := 0.0;
      Slope : Vector := [others => 0.0];
   end record;

   generic
      with package U is new Ricemath_Steam.Generic_Measured (Long_Float);
   function Pack (R : U.Result; Plain : Long_Float) return Many;
   function Pack (R : U.Result; Plain : Long_Float) return Many is
     (if R.Ok then
        (True, U.Value (R.Item) = Plain, Long_Float (U.Value (R.Item)),
         Long_Float (U.Std_Dev (R.Item)),
         [U.Slope (R.Item, 1), U.Slope (R.Item, 2), U.Slope (R.Item, 3)])
      else (others => <>));
   function Pack_V is new Pack (Visc.Uncertain);
   function Pack_D is new Pack (Diel.Uncertain);
   function Pack_R is new Pack (Refr.Uncertain);
   function Pack_S is new Pack (R4.Uncertain);

   function Call (Name : String; X : Vector) return Many;
   function Call (Name : String; X : Vector) return Many is
      One : constant Long_Float := 1.0;
   begin
      if Name = "viscosity" then
         declare
            P : constant Visc.Core.Values.Real_Result :=
              Visc.Viscosity (X (1), X (2));
         begin
            return Pack_V (Visc.Viscosity
              ((X (1), One), (X (2), One)), P.Value);
         end;
      elsif Name = "dielectric_constant" then
         declare
            P : constant Diel.Core.Values.Real_Result :=
              Diel.Dielectric_Constant (X (1), X (2));
         begin
            return Pack_D (Diel.Dielectric_Constant
              ((X (1), One), (X (2), One)), P.Value);
         end;
      elsif Name = "refractive_index" then
         declare
            P : constant Refr.Core.Values.Real_Result :=
              Refr.Refractive_Index (X (1), X (2), X (3));
         begin
            return Pack_R (Refr.Refractive_Index
              ((X (1), One), (X (2), One), (X (3), One)), P.Value);
         end;
      elsif Name = "saturation_pressure_slope" then
         declare
            P : constant R4.Core.Values.Real_Result :=
              R4.Saturation_Pressure_Slope (X (1));
         begin
            return Pack_S (R4.Saturation_Pressure_Slope ((X (1), One)),
                         P.Value);
         end;
      elsif Name = "saturation_temperature_slope" then
         declare
            P : constant R4.Core.Values.Real_Result :=
              R4.Saturation_Temperature_Slope (X (1));
         begin
            return Pack_S (R4.Saturation_Temperature_Slope ((X (1), One)),
                         P.Value);
         end;
      else
         declare
            P : constant R4.Core.Values.Real_Result :=
              R4.Vaporization_Enthalpy (X (1));
         begin
            return Pack_S (R4.Vaporization_Enthalpy ((X (1), One)), P.Value);
         end;
      end if;
   end Call;

   function Name_Of (I : Positive) return String is
     (case I is
         when 1 => "viscosity",
         when 2 => "dielectric_constant",
         when 3 => "refractive_index",
         when 4 => "saturation_pressure_slope",
         when 5 => "saturation_temperature_slope",
         when others => "vaporization_enthalpy");

   procedure Multi_Reference (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Multi_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Reference);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
            Cut : array (1 .. 3) of Natural := [others => 0];
            K : Natural := 0;
         begin
            for I in L'Range loop
               if L (I) = ASCII.HT and then K < 3 then
                  K := K + 1;
                  Cut (K) := I;
               end if;
            end loop;
            for Index in 1 .. 6 loop
               declare
                  N : constant String := Name_Of (Index);
               begin
                  if K = 3 and then L (L'First) /= '#'
                    and then L (L'First .. Cut (1) - 1) = N
                  then
                     declare
                        In_Text : constant String := L (Cut (1) + 1 .. Cut (2)
                          - 1);
                        Rest    : constant String := L (Cut (3) + 1 .. L'Last);
                        X : Vector := [others => 0.0];
                        G : Vector := [others => 0.0];
                        Count : Natural := 1;
                        Start : Natural := In_Text'First;
                        Total : Long_Float := 0.0;
                     begin
                        for I in In_Text'Range loop
                           if In_Text (I) = ',' then
                              X (Count) := Long_Float'Value (In_Text (Start ..
                                I - 1));
                              Count := Count + 1;
                              Start := I + 1;
                           end if;
                        end loop;
                        X (Count) := Long_Float'Value (In_Text (Start ..
                          In_Text'Last));
                        declare
                           Tab : Natural := 0;
                           Gs  : Natural := 0;
                           Nth : Natural := 0;
                           Ref : Long_Float;
                        begin
                           for I in Rest'Range loop
                              if Rest (I) = ASCII.HT then
                                 Nth := Nth + 1;
                                 if Nth = 1 then
                                    Ref := Long_Float'Value (Rest (Rest'First
                                      .. I - 1));
                                    Tab := I;
                                 else
                                    Gs := Gs + 1;
                                    G (Gs) := Long_Float'Value (Rest (Tab + 1
                                      .. I - 1));
                                    Tab := I;
                                 end if;
                              end if;
                           end loop;
                           Gs := Gs + 1;
                           G (Gs) := Long_Float'Value (Rest (Tab + 1 ..
                             Rest'Last));
                           Assert (Gs = Count, N & " gradient columns");
                           declare
                              R : constant Many := Call (N, X);
                           begin
                              Assert (R.Ok, N & " ok");
                              Assert (R.Bits, N & " same bits as plain");
                              Assert (Near (R.Value, Ref), N & " value");
                              for I in 1 .. Count loop
                                 Assert (Near (R.Slope (I), G (I)),
                                         N & " gradient" & I'Image);
                                 Total := Total + G (I) * G (I);
                              end loop;
                              Assert (Near (R.Std, Sqrt (Total)),
                                      N & " std_dev");
                           end;
                           Seen := Seen + 1;
                        end;
                     end;
                  end if;
               end;
            end loop;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 12, "all reference rows of the new forms ran");
   end Multi_Reference;

   procedure New_Limits (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure New_Limits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Edge : constant Visc.Uncertain.Result :=
        Visc.Viscosity ((Value => 998.0, Std_Dev => 1.0),
                        (Value => 274.0, Std_Dev => 1.0));
      Out_Of : constant Diel.Uncertain.Result :=
        Diel.Dielectric_Constant ((Value => 100.0, Std_Dev => 0.0),
                                  (Value => 997.0, Std_Dev => 0.0));
      Plain : constant Diel.Core.Values.Real_Result :=
        Diel.Dielectric_Constant (100.0, 997.0);
      Bad : constant Refr.Uncertain.Result :=
        Refr.Refractive_Index ((Value => 300.0, Std_Dev => -1.0),
                               (Value => 997.0, Std_Dev => 0.0),
                               (Value => 0.589, Std_Dev => 0.0));
   begin
      Assert (Edge.Ok and then
        Visc.Uncertain.Image (Edge.Item) = "near_limit: t", "visc near_limit");
      Assert (not Out_Of.Ok and not Plain.Ok, "dielectric out of range");
      Assert (Errors.Message (Out_Of.Failure) = Errors.Message (Plain.Failure),
              "same error as plain");
      Assert (not Bad.Ok, "refractive bad std_dev");
   end New_Limits;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Reference_Rows'Access, "reference rows");
      Register_Routine (T, B23_Forms'Access, "b23 forms");
      Register_Routine (T, Multi_Reference'Access, "new reference rows");
      Register_Routine (T, New_Limits'Access, "new forms limits");
      Register_Routine (T, Plain_Literals'Access, "plain literals");
      Register_Routine (T, Exact_Input'Access, "exact input");
      Register_Routine (T, Bad_Std_Dev'Access, "bad std_dev");
      Register_Routine (T, Limits'Access, "near_limit and range");
      Register_Routine (T, Unavailable'Access, "unavailable output");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("measured inputs");
   end Name;
end Uncertain_Tests;
