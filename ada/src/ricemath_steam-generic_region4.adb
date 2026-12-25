with Ricemath_Steam.Errors;
with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Saturation_Texts;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
package body Ricemath_Steam.Generic_Region4 is
   use Core;
   use Ricemath_Steam.Core_Texts;
   use Ricemath_Steam.Saturation_Texts;
   package Floats is new Generic_Float (Real);
   package Wide1 is new Generic_Region1 (Long_Float);
   package Wide2 is new Generic_Region2 (Long_Float);
   N : constant array (1 .. 10) of Long_Float :=
     [0.116_705_214_527_67e4, -0.724_213_167_032_06e6,
      -0.170_738_469_400_92e2, 0.120_208_247_024_70e5,
      -0.323_255_503_223_33e7, 0.149_151_086_135_30e2,
      -0.482_326_573_615_91e4, 0.405_113_405_420_57e6,
      -0.238_555_575_678_49, 0.650_175_348_447_98e3];
   function Pressure (T : Long_Float) return Long_Float is
      Th : constant Long_Float := T + N (9) / (T - N (10));
      A : constant Long_Float := (Th + N (1)) * Th + N (2);
      B : constant Long_Float := (N (3) * Th + N (4)) * Th + N (5);
      C : constant Long_Float := (N (6) * Th + N (7)) * Th + N (8);
      X : constant Long_Float :=
        2.0 * C / (-B + Floats.Sqrt (B * B - 4.0 * A * C));
      X2 : constant Long_Float := X * X;
   begin
      return X2 * X2;
   end Pressure;
   function Temperature (P : Long_Float) return Long_Float;
   function Temperature (P : Long_Float) return Long_Float is
      Beta : constant Long_Float := Floats.Sqrt (Floats.Sqrt (P));
      E : constant Long_Float := (Beta + N (3)) * Beta + N (6);
      F : constant Long_Float := (N (1) * Beta + N (4)) * Beta + N (7);
      G : constant Long_Float := (N (2) * Beta + N (5)) * Beta + N (8);
      D : constant Long_Float :=
        2.0 * G / (-F - Floats.Sqrt (F * F - 4.0 * E * G));
      Big : constant Long_Float := N (10) + D;
      Small : constant Long_Float := N (9) + N (10) * D;
   begin
      return 2.0 * Small / (Big + Floats.Sqrt (Big * Big - 4.0 * Small));
   end Temperature;
   --  Double-double operations keep the decimal slope near the critical point.
   type Dd is record
      Hi, Lo : Long_Float;
   end record;
   function Fast (A, B : Long_Float) return Dd;
   function "+" (X, Y : Dd) return Dd; function "-" (X, Y : Dd) return Dd;
   function "*" (X, Y : Dd) return Dd; function "/" (X, Y : Dd) return Dd;
   function Root (X : Dd) return Dd;
   function Decimal (X : Long_Float) return Dd;
   function Fast (A, B : Long_Float) return Dd is
      S : constant Long_Float := A + B;
   begin
      return (S, B - (S - A));
   end Fast;
   function "+" (X, Y : Dd) return Dd is
      S : constant Long_Float := X.Hi + Y.Hi;
      V : constant Long_Float := S - X.Hi;
      E : constant Long_Float := (X.Hi - (S - V)) + (Y.Hi - V);
   begin
      return Fast (S, E + X.Lo + Y.Lo);
   end "+";
   function "-" (X, Y : Dd) return Dd is (X + Dd'(-Y.Hi, -Y.Lo));
   function "*" (X, Y : Dd) return Dd is
      --  Dekker split gives the exact product residual without an FMA API.
      Sx : constant Long_Float := 134_217_729.0 * X.Hi;
      Sy : constant Long_Float := 134_217_729.0 * Y.Hi;
      Xh : constant Long_Float := Sx - (Sx - X.Hi);
      Yh : constant Long_Float := Sy - (Sy - Y.Hi);
      Xl : constant Long_Float := X.Hi - Xh;
      Yl : constant Long_Float := Y.Hi - Yh;
      P : constant Long_Float := X.Hi * Y.Hi;
      E : constant Long_Float :=
        ((Xh * Yh - P) + Xh * Yl + Xl * Yh) + Xl * Yl;
   begin
      return Fast (P, E + (X.Hi * Y.Lo + X.Lo * Y.Hi));
   end "*";
   function "/" (X, Y : Dd) return Dd is
      Q1 : constant Long_Float := X.Hi / Y.Hi;
      R1 : constant Dd := X - Y * Dd'(Q1, 0.0);
      Q2 : constant Long_Float := R1.Hi / Y.Hi;
      R2 : constant Dd := R1 - Y * Dd'(Q2, 0.0);
   begin
      return Fast (Q1, Q2) + Dd'(R2.Hi / Y.Hi, 0.0);
   end "/";
   function Root (X : Dd) return Dd is
      S : constant Long_Float := Floats.Sqrt (X.Hi);
      R : constant Dd := X - Dd'(S, 0.0) * Dd'(S, 0.0);
   begin
      return Fast (S, R.Hi / (2.0 * S));
   end Root;
   function Decimal (X : Long_Float) return Dd is
      Scale : Long_Float := 1.0;
   begin
      while abs X * Scale < 1.0e13 loop
         Scale := Scale * 10.0;
      end loop;
      return Dd'(Long_Float'Rounding (X * Scale), 0.0) / Dd'(Scale, 0.0);
   end Decimal;
   function Slope (T : Long_Float) return Long_Float;
   function Slope (T : Long_Float) return Long_Float is
      Th : constant Long_Float := T + N (9) / (T - N (10));
      Thp : constant Long_Float := 1.0 - N (9) / ((T - N (10)) * (T - N (10)));
      A : constant Long_Float := (Th + N (1)) * Th + N (2);
      B : constant Long_Float := (N (3) * Th + N (4)) * Th + N (5);
      Ap : constant Long_Float := (2.0 * Th + N (1)) * Thp;
      Bp : constant Long_Float := (2.0 * N (3) * Th + N (4)) * Thp;
      Cp : constant Long_Float := (2.0 * N (6) * Th + N (7)) * Thp;
      Beta : constant Long_Float := Floats.Sqrt (Floats.Sqrt (Pressure (T)));
      Betap : constant Long_Float :=
        -(Ap * Beta * Beta + Bp * Beta + Cp) / (2.0 * A * Beta + B);
   begin
      if T <= 595.0 then
         return 4.0 * Beta * Beta * Beta * Betap;
      end if;
      declare
         Ns : array (N'Range) of Dd;
         One : constant Dd := (1.0, 0.0);
         Two : constant Dd := (2.0, 0.0);
         Four : constant Dd := (4.0, 0.0);
      begin
         for I in Ns'Range loop
            Ns (I) := Decimal (N (I));
         end loop;
         declare
            D : constant Dd := Dd'(T, 0.0) - Ns (10);
            Th : constant Dd := Dd'(T, 0.0) + Ns (9) / D;
            Thp : constant Dd := One - Ns (9) / (D * D);
            A : constant Dd := (Th + Ns (1)) * Th + Ns (2);
            B : constant Dd := (Ns (3) * Th + Ns (4)) * Th + Ns (5);
            C : constant Dd := (Ns (6) * Th + Ns (7)) * Th + Ns (8);
            Rt : constant Dd := Root (B * B - Four * A * C);
            Bt : constant Dd := Two * C / (Rt - B);
            Num : constant Dd := ((Two * Th + Ns (1)) * Bt +
              (Two * Ns (3) * Th + Ns (4))) * Bt +
              (Two * Ns (6) * Th + Ns (7));
            Result : constant Dd := Four * (Bt * Bt * Bt) * Num * Thp / Rt;
         begin
            return Result.Hi;
         end;
      end;
   end Slope;
   function Saturation_Pressure (T : Real) return Values.Real_Result is
      C : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, T4'Access, T, 273.15, 647.096, False);
   begin
      return (if C.Ok then Value (Pressure (Long_Float (T))) else C);
   end Saturation_Pressure;
   function Saturation_Temperature (P : Real) return Values.Real_Result is
      C : constant Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P4'Access, P, 0.000_611_212, 22.064, False);
   begin
      return (if C.Ok then Value (Temperature (Long_Float (P))) else C);
   end Saturation_Temperature;
   function Saturation_Pressure_Slope (T : Real) return Values.Real_Result is
      C : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, T4'Access, T, 273.15, 647.096, False);
   begin
      return (if C.Ok then Value (Slope (Long_Float (T))) else C);
   end Saturation_Pressure_Slope;
   function Saturation_Temperature_Slope (P : Real)
      return Values.Real_Result
   is
      C : constant Values.Real_Result := Check (P_Name'Access,
        Positive_Reason'Access, P4'Access, P, 0.000_611_212, 22.064, False);
      T : Long_Float;
   begin
      if not C.Ok then
         return C;
      end if;
      T := Temperature (Long_Float (P));
      if T < 273.15 or T > 647.096 then
         return (Ok => False, Failure => Errors.Out_Of_Range_Error
           (T_Name'Access, T4'Access));
      end if;
      return Value (1.0 / Slope (T));
   end Saturation_Temperature_Slope;
   function Vaporization_Enthalpy (T : Real) return Values.Real_Result is
      C : constant Values.Real_Result := Check (T_Name'Access,
        Positive_Reason'Access, R1_T_Range'Access, T, 273.15, 623.15, False);
      P : Long_Float;
      V : Wide2.Core.Values.State_Result;
      L : Wide1.Core.Values.State_Result;
   begin
      if not C.Ok then
         return C;
      end if;
      P := Pressure (Long_Float (T));
      V := Wide2.Core.From_Gibbs
        (P, Long_Float (T), Wide2.Gibbs_At (P, Long_Float (T)));
      if not V.Ok then
         return (Ok => False, Failure => V.Failure);
      end if;
      L := Wide1.Core.From_Gibbs
        (P, Long_Float (T), Wide1.Gibbs_At (P, Long_Float (T)));
      return (if L.Ok then Value (V.Value.H - L.Value.H)
              else (Ok => False, Failure => L.Failure));
   end Vaporization_Enthalpy;

   T_Limit : constant Uncertain.Limit_Array :=
     [(Name => T_Name'Access, Lo => 273.15, Hi => 647.096)];
   P_Limit : constant Uncertain.Limit_Array :=
     [(Name => P_Name'Access, Lo => 0.000_611_212, Hi => 22.064)];

   function Saturation_Pressure (T : Uncertain.Measured)
      return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Saturation_Pressure (Uncertain.To_Real (T.Value));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([T], T_Limit, Plain.Value,
         [1 => Slope (T.Value), others => 0.0]);
   end Saturation_Pressure;

   function Saturation_Temperature (P : Uncertain.Measured)
      return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Saturation_Temperature (Uncertain.To_Real (P.Value));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([P], P_Limit, Plain.Value,
         [1 => 1.0 / Slope (Temperature (P.Value)),
          others => 0.0]);
   end Saturation_Temperature;

   function Saturation_Pressure_Slope (T : Uncertain.Measured)
      return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Saturation_Pressure_Slope (Uncertain.To_Real (T.Value));
      function F (X : Long_Float) return Long_Float is (Slope (X));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([T], T_Limit, Plain.Value,
         [1 => Uncertain.Derivative (F'Access, T.Value), others => 0.0]);
   end Saturation_Pressure_Slope;

   function Saturation_Temperature_Slope (P : Uncertain.Measured)
      return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Saturation_Temperature_Slope (Uncertain.To_Real (P.Value));
      function F (X : Long_Float) return Long_Float is
        (1.0 / Slope (Temperature (X)));
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([P], P_Limit, Plain.Value,
         [1 => Uncertain.Derivative (F'Access, P.Value), others => 0.0]);
   end Saturation_Temperature_Slope;

   function Vaporization_Enthalpy (T : Uncertain.Measured)
      return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        Vaporization_Enthalpy (Uncertain.To_Real (T.Value));
      function F (X : Long_Float) return Long_Float;
      function F (X : Long_Float) return Long_Float is
         P : constant Long_Float := Pressure (X);
         V : constant Wide2.Core.Values.State_Result :=
           Wide2.Core.From_Gibbs (P, X, Wide2.Gibbs_At (P, X));
         L : constant Wide1.Core.Values.State_Result :=
           Wide1.Core.From_Gibbs (P, X, Wide1.Gibbs_At (P, X));
      begin
         return V.Value.H - L.Value.H;
      end F;
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return Uncertain.Propagate
        ([T], T_Limit, Plain.Value,
         [1 => Uncertain.Derivative (F'Access, T.Value), others => 0.0]);
   end Vaporization_Enthalpy;
end Ricemath_Steam.Generic_Region4;
