with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Measured is
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   Std_Name : aliased constant String := "std_dev";
   Std_Reason : aliased constant String :=
     "must be finite and at least 0";

   function Propagate
     (Inputs : Measured_Array; Limits : Limit_Array; Nominal : Real;
      Slope : Gradient) return Result
   is
      Sum  : Long_Float := 0.0;
      Out_Item : Output;
   begin
      for I in Inputs'Range loop
         if not Floats.Is_Finite (Inputs (I).Std_Dev)
           or else Inputs (I).Std_Dev < 0.0
         then
            return (Ok => False, Failure => Errors.Invalid_Input_Error
              (Std_Name'Access, Std_Reason'Access));
         end if;
      end loop;
      for I in Inputs'Range loop
         Sum := Sum + (Slope (I) * Long_Float (Inputs (I).Std_Dev)) ** 2;
      end loop;
      declare
         Spread : constant Long_Float := Floats.Sqrt (Sum);
      begin
         if Spread > Long_Float (Real'Last) or else Spread /= Spread then
            return (Ok => False, Failure => Errors.No_Value_Error
              (Errors.Default_Reason'Access));
         end if;
         Out_Item.Nominal := Nominal;
         Out_Item.Spread := Real (Spread);
         Out_Item.Slopes := Slope;
      end;
      for I in Inputs'Range loop
         declare
            X : constant Long_Float := Long_Float (Inputs (I).Value);
            U : constant Long_Float := Long_Float (Inputs (I).Std_Dev);
         begin
            if U > 0.0
              and then (X - 2.0 * U < Limits (I).Lo
                        or else X + 2.0 * U > Limits (I).Hi)
            then
               Out_Item.Kind := Near_Limit;
               Out_Item.Text := Limits (I).Name;
               exit;
            end if;
         end;
      end loop;
      return (Ok => True, Item => Out_Item);
   end Propagate;

   function Value (O : Output) return Real is
   begin
      if O.Kind = Unavailable then
         raise Constraint_Error with "output is unavailable: " & O.Text.all;
      end if;
      return O.Nominal;
   end Value;

   function Std_Dev (O : Output) return Real is
   begin
      if O.Kind = Unavailable then
         raise Constraint_Error with "output is unavailable: " & O.Text.all;
      end if;
      return O.Spread;
   end Std_Dev;

   function Slope (O : Output; I : Positive) return Long_Float is
   begin
      if O.Kind = Unavailable then
         raise Constraint_Error with "output is unavailable: " & O.Text.all;
      end if;
      return O.Slopes (I);
   end Slope;

   function Kind (O : Output) return Note_Kind is (O.Kind);

   function Note_Input (O : Output) return String is
     (if O.Kind = Near_Limit then O.Text.all else "");

   function Image (O : Output) return String is
     (case O.Kind is
         when None => "",
         when Near_Limit => "near_limit: " & O.Text.all,
         when Unavailable => "unavailable: " & O.Text.all);

   function Unavailable_Output (Reason : Errors.Text) return Output is
     ((Kind => Unavailable, Text => Reason, others => <>));
end Ricemath_Steam.Generic_Measured;
