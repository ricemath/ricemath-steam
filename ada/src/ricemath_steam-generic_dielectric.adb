with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Fluid_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Dielectric is
   use Core;
   package Floats is new Ricemath_Steam.Generic_Float (Real);

   Tc       : constant Long_Float := 647.096;
   Molar    : constant Long_Float := 0.018_015_268;
   Avogadro : constant Long_Float := 6.022_136_7e23;
   Boltz    : constant Long_Float := 1.380_658e-23;
   Alpha    : constant Long_Float := 1.636e-40;
   Mu       : constant Long_Float := 6.138e-30;
   Light    : constant Long_Float := 299_792_458.0;
   Pi       : constant Long_Float := 3.141_592_653_589_793_238_5;

   type Row is record
      N, I, J : Long_Float;
   end record;
   type Rows is array (1 .. 11) of Row;
   Table : constant Rows :=
     [(0.978_224_486_826, 1.0, 0.25),
      (-0.957_771_379_375, 1.0, 1.0),
      (0.237_511_794_148, 1.0, 2.5),
      (0.714_692_244_396, 2.0, 1.5),
      (-0.298_217_036_956, 3.0, 1.5),
      (-0.108_863_472_196, 3.0, 2.5),
      (0.949_327_488_264e-1, 4.0, 2.0),
      (-0.980_469_816_509e-2, 5.0, 2.0),
      (0.165_167_634_970e-4, 6.0, 5.0),
      (0.937_359_795_772e-4, 7.0, 0.5),
      (-0.123_179_218_720e-9, 10.0, 10.0)];
   N12 : constant Long_Float := 0.196_096_504_426e-2;

   function Epsilon (T, Rho : Long_Float) return Long_Float;
   function Epsilon (T, Rho : Long_Float) return Long_Float is
      Eps0  : constant Long_Float := 1.0 / (4.0e-7 * Pi * Light * Light);
      Rho_C : constant Long_Float := 322.0 / Molar;
      Mol   : constant Long_Float := Rho / Molar;
      Dlt   : constant Long_Float := Mol / Rho_C;
      Tau   : constant Long_Float := Tc / T;
      G     : Long_Float := 1.0;
   begin
      for R of Table loop
         G := G + R.N * Floats.Pow (Dlt, R.I) * Floats.Pow (Tau, R.J);
      end loop;
      G := G + N12 * Dlt * Floats.Pow (T / 228.0 - 1.0, -1.2);
      declare
         A : constant Long_Float :=
           Avogadro * Mu * Mu * Mol * G / (Eps0 * Boltz * T);
         B : constant Long_Float := Avogadro * Alpha * Mol / (3.0 * Eps0);
         Root : constant Long_Float :=
           Floats.Sqrt (9.0 + 2.0 * A + 18.0 * B + A * A + 10.0 * A * B
                        + 9.0 * B * B);
      begin
         return (1.0 + A + 5.0 * B + Root) / (4.0 - 4.0 * B);
      end;
   end Epsilon;

   function Dielectric_Constant (T, Rho : Real)
     return Values.Real_Result
   is
      Tk : constant Values.Real_Result :=
        Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
               Fluid_Texts.Dielectric_T_Range'Access, T, 238.0, 873.0,
               False);
      Rk : constant Values.Real_Result :=
        Check (Core_Texts.Rho_Name'Access, Core_Texts.Zero_Ok_Reason'Access,
               Fluid_Texts.Dielectric_Rho_Range'Access, Rho, 0.0, 1300.0,
               True);
   begin
      if not Tk.Ok then
         return Tk;
      end if;
      if not Rk.Ok then
         return Rk;
      end if;
      return Value (Epsilon (Long_Float (Tk.Value), Long_Float (Rk.Value)));
   end Dielectric_Constant;

   Limits : constant Uncertain.Limit_Array :=
     [(Name => Core_Texts.T_Name'Access, Lo => 238.0, Hi => 873.0),
      (Name => Core_Texts.Rho_Name'Access, Lo => 0.0, Hi => 1300.0)];

   function Dielectric_Constant (T, Rho : Uncertain.Measured)
     return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Dielectric_Constant
          (Uncertain.To_Real (T.Value), Uncertain.To_Real (Rho.Value));
      function By_T (X : Long_Float) return Long_Float is
        (Epsilon (X, Rho.Value));
      function By_Rho (X : Long_Float) return Long_Float is
        (Epsilon (T.Value, X));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([T, Rho], Limits, Plain.Value,
         [1 => Uncertain.Derivative (By_T'Access, T.Value),
          2 => Uncertain.Derivative (By_Rho'Access, Rho.Value),
          others => 0.0]);
   end Dielectric_Constant;
end Ricemath_Steam.Generic_Dielectric;
