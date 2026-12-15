--  Root package: the version, the batch kernel name and the plain
--  enumerations of the Rust crate.
package Ricemath_Steam
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";
   --  Equals the version of Cargo.toml.

   Batch_Kernel : constant String := "scalar";
   --  The active lane kernel name.

   type Region is (One, Two, Three, Five);
   --  The IAPWS-IF97 region of a pressure and a temperature.

   type Error_Kind is (Invalid_Input, Out_Of_Range, No_Value);
   --  The variants of the Rust Error enum.

end Ricemath_Steam;
