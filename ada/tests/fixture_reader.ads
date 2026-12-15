with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
package Fixture_Reader with SPARK_Mode => Off is
   --  Test I/O and containers are outside SPARK proof.
   package Strings is new Ada.Containers.Indefinite_Vectors
     (Positive, String);
   type Row is record
      Line : Positive;
      Fields : Strings.Vector;
   end record;
   package Row_Lists is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Strings.Vector;
      Rows : Row_Lists.Vector;
   end record;
   Fixture_Error : exception;
   function Split
     (Line : String; Separator : Character := ASCII.HT)
      return Strings.Vector;
   --  Split fixture fields, including empty fields.
   function Parse (Text : String) return Table;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Natural;
   function Field (Data : Row; Index : Positive) return String;
   type Number_Kind is
     (Missing, Finite, Not_A_Number, Plus_Infinity, Minus_Infinity);
   type Numeric (Kind : Number_Kind := Missing) is record
      case Kind is
         when Finite => Value : Long_Float;
         when others => null;
      end case;
   end record;
   function Number (Text : String; Line : Positive) return Numeric;
   --  Classify special values without arithmetic on NaN or infinities.
   function Finite_Number (Text : String; Line : Positive) return Long_Float;
   --  Required numeric columns reject missing and nonfinite values.
end Fixture_Reader;
