with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Steam.Generic_State;

package body Constant_Tests is

   use AUnit.Assertions;

   Prefix : constant String := "version = """;

   function Version_In (Path : String) return String;
   --  The version in the first "version" line of a file, or "".

   function Cargo_Version return String;

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Version_In (Path : String) return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            First : constant Positive := Line'First;
            Last  : constant Natural := First + Prefix'Length - 1;
         begin
            if Line'Length > Prefix'Length and then Line (First .. Last)
              = Prefix
            then
               Ada.Text_IO.Close (File);
               return Line (Last + 1 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   exception
      when Ada.Text_IO.Name_Error =>
         return "";
   end Version_In;

   function Cargo_Version return String is
      Here : constant String := Version_In ("Cargo.toml");
      Up   : constant String := Version_In ("../Cargo.toml");
   begin
      return (if Here /= "" then Here else Up);
   end Cargo_Version;

   generic
      type Real is digits <>;
   procedure Check_Constants;

   procedure Check_Constants is
      package State_Types is new Ricemath_Steam.Generic_State (Real);
      use Ricemath_Steam;
      S : constant State_Types.State :=
        (others => Real (Cargo_Version'Length));
      R : constant State_Types.State_Result := (Ok => True, Value => S);
   begin
      Assert (Version = Cargo_Version, "Version equals Cargo.toml");
      Assert (Cargo_Version'Length > 0, "Cargo.toml version found");
      Assert (Batch_Kernel = "scalar", "batch kernel name");
      Assert (R.Value.W = Real (Cargo_Version'Length), "state record holds ten fields");
   end Check_Constants;

   procedure Check_Float is new Check_Constants (Float);
   procedure Check_Long_Float is new Check_Constants (Long_Float);

   procedure Run_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
   end Run_Float;

   procedure Run_Long_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Long_Float;
   end Run_Long_Float;

   overriding procedure Register_Tests (T : in out Float_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Run_Float'Access, "constants for Float");
   end Register_Tests;

   overriding function Name (T : Float_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Constants, Float");
   end Name;

   overriding procedure Register_Tests (T : in out Long_Float_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Run_Long_Float'Access, "constants for Long_Float");
   end Register_Tests;

   overriding function Name
     (T : Long_Float_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Constants, Long_Float");
   end Name;

end Constant_Tests;
