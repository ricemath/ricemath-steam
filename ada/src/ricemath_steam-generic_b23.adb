with Ricemath_Steam.B23_Texts;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_B23 is
   use Ricemath_Steam.Errors;
   use Ricemath_Steam.B23_Texts;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   N1 : constant Long_Float := 0.348_051_856_289_69e3;
   N2 : constant Long_Float := -0.116_718_598_799_75e1;
   N3 : constant Long_Float := 0.101_929_700_393_26e-2;
   N4 : constant Long_Float := 0.572_544_598_627_46e3;
   N5 : constant Long_Float := 0.139_188_397_788_70e2;

   function Check
     (Name : Text; X : Real; Lo, Hi : Long_Float; Range_Text : Text)
      return Values.Real_Result;
   function Value (X : Long_Float) return Values.Real_Result;

   function Check
     (Name : Text; X : Real; Lo, Hi : Long_Float; Range_Text : Text)
      return Values.Real_Result
   is
   begin
      if not Floats.Is_Finite (X) or else X <= 0.0 then
         return (Ok => False, Failure =>
           Invalid_Input_Error (Name, Invalid_Reason'Access));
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
         return (Ok => False, Failure =>
           No_Value_Error (No_Value_Reason'Access));
      end if;
      declare
         Rounded : constant Real := Real (X);
      begin
         if not Floats.Is_Finite (Rounded) then
            return (Ok => False, Failure =>
              No_Value_Error (No_Value_Reason'Access));
         end if;
         return (Ok => True, Value => Rounded);
      end;
   end Value;

   function Pressure (T : Long_Float) return Long_Float is
     ((N3 * T + N2) * T + N1);

   function B23_Pressure (T : Real) return Values.Real_Result is
      Checked : constant Values.Real_Result :=
        Check (T_Name'Access, T, 623.15, 863.15, T_Range'Access);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Value (Pressure (Long_Float (T)));
   end B23_Pressure;

   function B23_Temperature (P : Real) return Values.Real_Result is
      Checked : constant Values.Real_Result :=
        Check (P_Name'Access, P, 16.529_164_3, 100.0, P_Range'Access);
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      return Value (N4 + Floats.Sqrt ((Long_Float (P) - N5) / N3));
   end B23_Temperature;

   T_Limit : constant Uncertain.Limit_Array :=
     [(Name => T_Name'Access, Lo => 623.15, Hi => 863.15)];
   P_Limit : constant Uncertain.Limit_Array :=
     [(Name => P_Name'Access, Lo => 16.529_164_3, Hi => 100.0)];

   function B23_Pressure (T : Uncertain.Measured) return Uncertain.Result is
      Plain : constant Values.Real_Result :=
        B23_Pressure (Uncertain.To_Real (T.Value));
      Slope : Uncertain.Gradient := [others => 0.0];
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      Slope (1) := 2.0 * N3 * T.Value + N2;
      return Uncertain.Propagate ([T], T_Limit, Plain.Value, Slope);
   end B23_Pressure;

   function B23_Temperature (P : Uncertain.Measured) return Uncertain.Result
   is
      Plain : constant Values.Real_Result :=
        B23_Temperature (Uncertain.To_Real (P.Value));
      Slope : Uncertain.Gradient := [others => 0.0];
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      Slope (1) := 0.5 / (N3 * Floats.Sqrt ((P.Value - N5) / N3));
      return Uncertain.Propagate ([P], P_Limit, Plain.Value, Slope);
   end B23_Temperature;
end Ricemath_Steam.Generic_B23;
