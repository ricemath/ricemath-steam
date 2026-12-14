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
end Fixture_Support;
