with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Core is
   use Ricemath_Steam.Errors;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   Gas_R : constant Long_Float := 0.461_526;

   function No_Value_Failure return Errors.Error is
     (No_Value_Error (Core_Texts.No_Value_Reason'Access));

   function Check
     (Name, Reason, Range_Text : Errors.Text; X : Real;
      Lo, Hi : Long_Float; Zero_Ok : Boolean) return Values.Real_Result
   is
      Bad : constant Boolean := (if Zero_Ok then X < 0.0 else X <= 0.0);
   begin
      if not Floats.Is_Finite (X) or else Bad then
         return (Ok => False, Failure => Invalid_Input_Error (Name, Reason));
      end if;
      if X < Real (Lo) or else X > Real (Hi) then
         return (Ok => False, Failure =>
           Out_Of_Range_Error (Name, Range_Text));
      end if;
      return (Ok => True, Value => X);
   end Check;

   function Value (X : Long_Float) return Values.Real_Result is
   begin
      if X < Long_Float (Real'First) or else X > Long_Float (Real'Last) then
         return (Ok => False, Failure => No_Value_Failure);
      end if;
      declare
         Rounded : constant Real := Real (X);
      begin
         if not Floats.Is_Finite (Rounded) then
            return (Ok => False, Failure => No_Value_Failure);
         end if;
         return (Ok => True, Value => Rounded);
      end;
   end Value;

   function Powi (X : Long_Float; N : Integer) return Long_Float is
      Base : Long_Float := X;
      E    : Natural := abs N;
      Acc  : Long_Float := 1.0;
   begin
      while E > 0 loop
         if E mod 2 = 1 then
            Acc := Acc * Base;
         end if;
         E := E / 2;
         if E > 0 then
            Base := Base * Base;
         end if;
      end loop;
      return (if N < 0 then 1.0 / Acc else Acc);
   end Powi;

   function Sums (Terms : Term_Table; Y : Long_Float) return Sums_Result is
      R : Sums_Result := (0.0, 0.0, 0.0);
   begin
      for T of Terms loop
         R.S0 := R.S0 + T.N * Powi (Y, T.J);
         if T.J /= 0 then
            R.S1 := R.S1 + T.N * Long_Float (T.J) * Powi (Y, T.J - 1);
            if T.J /= 1 then
               R.S2 := R.S2 +
                 T.N * Long_Float (T.J * (T.J - 1)) * Powi (Y, T.J - 2);
            end if;
         end if;
      end loop;
      return R;
   end Sums;

   function Series (Table : Term_Table; X, Y : Long_Float) return Derivs is
      A0, A1, A2, B0, B1, C0 : Long_Float := 0.0;
      Pos  : Integer := Table'Last;
      Prev : Integer := 0;
      Have : Boolean := False;
   begin
      while Pos >= Table'First loop
         declare
            I     : constant Integer := Table (Pos).I;
            Start : Integer := Pos;
         begin
            while Start > Table'First and then Table (Start - 1).I = I loop
               Start := Start - 1;
            end loop;
            declare
               S  : constant Sums_Result := Sums (Table (Start .. Pos), Y);
               Fi : constant Long_Float := Long_Float (I);
            begin
               if Have then
                  declare
                     K : constant Long_Float := Powi (X, Prev - I);
                  begin
                     A0 := A0 * K;
                     A1 := A1 * K;
                     A2 := A2 * K;
                     B0 := B0 * K;
                     B1 := B1 * K;
                     C0 := C0 * K;
                  end;
               end if;
               A0 := A0 + S.S0;
               B0 := B0 + S.S1;
               C0 := C0 + S.S2;
               A1 := A1 + Fi * S.S0;
               B1 := B1 + Fi * S.S1;
               A2 := A2 + Long_Float (I * (I - 1)) * S.S0;
            end;
            Prev := I;
            Have := True;
            Pos := Start - 1;
         end;
      end loop;
      declare
         P0 : constant Long_Float := Powi (X, Prev);
         P1 : constant Long_Float := Powi (X, Prev - 1);
         P2 : constant Long_Float := Powi (X, Prev - 2);
      begin
         return (F => A0 * P0, Fx => A1 * P1, Fxx => A2 * P2,
                 Fy => B0 * P0, Fyy => C0 * P0, Fxy => B1 * P1);
      end;
   end Series;

   function From_Gibbs
     (P, T : Long_Float; Pt : Point) return Values.State_Result
   is
      D   : Gibbs renames Pt.D;
      Rt  : constant Long_Float := Gas_R * T;
      V   : constant Long_Float := Rt * (Pt.Pi * D.Gp) / (P * 1000.0);
      Tt  : constant Long_Float := Pt.Tau * Pt.Tau;
      A   : constant Long_Float := D.Gp - Pt.Tau * D.Gpt;
      Arg : constant Long_Float :=
        1000.0 * Rt * (D.Gp * D.Gp) / (A * A / (Tt * D.Gtt) - D.Gpp);
      Rho, U, H, S, Cp, Cv, W : Values.Real_Result;
      P_R, T_R, V_R : Values.Real_Result;
   begin
      if Arg < 0.0 then
         return (Ok => False, Failure => No_Value_Failure);
      end if;
      P_R := Value (P);
      T_R := Value (T);
      Rho := Value (1.0 / V);
      V_R := Value (V);
      U := Value (Rt * (Pt.Tau * D.Gt - Pt.Pi * D.Gp));
      H := Value (Rt * (Pt.Tau * D.Gt));
      S := Value (Gas_R * (Pt.Tau * D.Gt - D.G));
      Cp := Value (-(Gas_R * (Tt * D.Gtt)));
      Cv := Value (Gas_R * (A * A / D.Gpp - Tt * D.Gtt));
      W := Value (Floats.Sqrt (Arg));
      if not (P_R.Ok and T_R.Ok and Rho.Ok and V_R.Ok and U.Ok and H.Ok
              and S.Ok and Cp.Ok and Cv.Ok and W.Ok)
      then
         return (Ok => False, Failure => No_Value_Failure);
      end if;
      return (Ok => True, Value =>
        (P => P_R.Value, T => T_R.Value, Rho => Rho.Value, V => V_R.Value,
         U => U.Value, H => H.Value, S => S.Value, Cp => Cp.Value,
         Cv => Cv.Value, W => W.Value));
   end From_Gibbs;
end Ricemath_Steam.Generic_Core;
