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

   type Gibbs is record
      G, Gp, Gpp, Gt, Gtt, Gpt : Long_Float;
   end record;
   type Gibbs_Point is record
      Pi, Tau : Long_Float;
      D : Gibbs;
   end record;
   --  Shared f64 derivatives avoid copies between generic instances.

   type Measured is record
      Value   : Long_Float;  --  Nominal value.
      Std_Dev : Long_Float;  --  Standard deviation; 0 is an exact input.
   end record;
   --  One input with an uncertainty. Plain calls need no Measured.

   type Error_Kind is (Invalid_Input, Out_Of_Range, No_Value);
   --  The variants of the Rust Error enum.

end Ricemath_Steam;
