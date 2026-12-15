with Ada.Long_Float_Text_IO;
with Ricemath_Steam.Errors;
with Ricemath_Steam.Generic_B23;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_Surface;
with Ricemath_Steam.Generic_Viscosity;

package body Example_Report is

   package B23 is new Ricemath_Steam.Generic_B23 (Long_Float);
   package Sat is new Ricemath_Steam.Generic_Region4 (Long_Float);
   package Pick is new Ricemath_Steam.Generic_Select (Long_Float);
   package Tension is new Ricemath_Steam.Generic_Surface (Long_Float);
   package Thick is new Ricemath_Steam.Generic_Viscosity (Long_Float);

   function Num (X : Long_Float) return String;

   function Num (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Num;

   function Report return String is
      LF : constant Character := Character'Val (10);
      P  : constant B23.Values.Real_Result := B23.B23_Pressure (623.15);
      Ps : constant Sat.Core.Values.Real_Result :=
        Sat.Saturation_Pressure (373.15);
      Zone : constant Pick.Region_Result := Pick.Region_Of (3.0, 300.0);
      St : constant Tension.Core.Values.Real_Result :=
        Tension.Surface_Tension (300.0);
      Mu : constant Thick.Core.Values.Real_Result :=
        Thick.Viscosity (998.0, 300.0);
      Bad : constant Sat.Core.Values.Real_Result :=
        Sat.Saturation_Pressure (-1.0);
   begin
      return "B23 pressure: " & Num (P.Value) & " MPa" & LF
        & "Saturation pressure at 373.15 K: " & Num (Ps.Value) & " MPa" & LF
        & "Region at 3 MPa and 300 K: " & Pick.Region'Image (Zone.Value) & LF
        & "Surface tension at 300 K: " & Num (St.Value) & " N/m" & LF
        & "Viscosity at 998 kg/m3 and 300 K: " & Num (Mu.Value * 1.0e6) & " uPa s" & LF
        & "Error: " & Ricemath_Steam.Errors.Message (Bad.Failure) & LF;
   end Report;

end Example_Report;
