with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Measured is
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   function Propagate
     (Inputs : Measured_Array; Limits : Limit_Array; Nominal : Real;
      Slope : Gradient) return Result
   is
      Sum  : Long_Float := 0.0;
      Out_Item : Output;
   begin
      for I in Inputs'Range loop
         if not (Inputs (I).Std_Dev >= 0.0
                 and then Inputs (I).Std_Dev <= Long_Float'Last)
         then
            return (Ok => False, Failure => Errors.Invalid_Input_Error
              (Core_Texts.Std_Name'Access, Core_Texts.Std_Reason'Access));
         end if;
      end loop;
      for I in Inputs'Range loop
         Sum := Sum + (Slope (I) * Inputs (I).Std_Dev) ** 2;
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
            X : constant Long_Float := Inputs (I).Value;
            U : constant Long_Float := Inputs (I).Std_Dev;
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

   function Propagate_Vector
     (Inputs : Measured_Array; Limits : Limit_Array; Count : Natural;
      Nominal : Real_Vector; Slopes : Slope_Table) return Vector_Result
   is
      Items : Output_Array;
   begin
      for K in 1 .. Count loop
         declare
            R : constant Result :=
              Propagate (Inputs, Limits, Nominal (K), Slopes (K));
         begin
            if not R.Ok then
               return (Ok => False, Failure => R.Failure);
            end if;
            Items (K) := R.Item;
         end;
      end loop;
      return (Ok => True, Count => Count, Items => Items);
   end Propagate_Vector;

   function Unavailable_Vector
     (Count : Natural; Reason : Errors.Text) return Vector_Result
   is
      Items : Output_Array;
   begin
      for K in 1 .. Count loop
         Items (K) := Unavailable_Output (Reason);
      end loop;
      return (Ok => True, Count => Count, Items => Items);
   end Unavailable_Vector;

   function To_Real (X : Long_Float) return Real is
     (if X > Long_Float (Real'Last) then Real'Last
      elsif X < Long_Float (Real'First) then Real'First
      else Real (X));

   function Derivative
     (F : not null access function (X : Long_Float) return Long_Float;
      X : Long_Float) return Long_Float
   is
      H : constant Long_Float := 1.0e-4 * (if abs X > 1.0 then abs X else 1.0);
   begin
      return (8.0 * (F (X + H) - F (X - H))
              - (F (X + 2.0 * H) - F (X - 2.0 * H))) / (12.0 * H);
   end Derivative;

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
