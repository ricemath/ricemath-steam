with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_B23;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Surface;

package body Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Steam;

   package Surface is new Generic_Surface (Long_Float);
   package B23 is new Generic_B23 (Long_Float);
   package R4 is new Generic_Region4 (Long_Float);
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

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Reference_Rows'Access, "reference rows");
      Register_Routine (T, B23_Forms'Access, "b23 forms");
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
