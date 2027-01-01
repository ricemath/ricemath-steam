with Ada.Text_IO;
with Ricemath_Steam.C_API;
procedure C_API_Replay is
   package C renames Ricemath_Steam.C_API;
begin
   pragma Assert (C.Function_Count > 0);
   Ada.Text_IO.Put_Line ("Ada C API replay passed");
end C_API_Replay;
