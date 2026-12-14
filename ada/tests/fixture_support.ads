with Ada.Strings.Unbounded;
with Ada.Containers.Indefinite_Vectors;

package Fixture_Support
  with SPARK_Mode => Off  --  Test parsing uses IEEE special values.
is
   package Fields is new Ada.Containers.Indefinite_Vectors
     (Positive, String);
   package Row_Lists is new Ada.Containers.Indefinite_Vectors
     (Positive, Fields.Vector, Fields."=");
   type Table is record
      Columns : Fields.Vector;
      Rows : Row_Lists.Vector;
   end record;
   Fixture_Error : exception;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Natural;
   type Optional_Number (Present : Boolean := False) is record
      case Present is
         when True => Value : Long_Float;
         when False => null;
      end case;
   end record;
   function Number (Text : String) return Optional_Number;
   type Argument_Array is array (Positive range <>) of Long_Float;
   type Evaluation (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Long_Float;
         when False => Error : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;
   type Report is record
      Rows, Error_Rows, T_Rows : Natural := 0;
   end record;
   generic
      type Real is digits <>;
      with function Evaluate
        (Args : Argument_Array; Field : String) return Evaluation;
   procedure Replay (Data : Table; Key : String; Stats : out Report);
end Fixture_Support;
