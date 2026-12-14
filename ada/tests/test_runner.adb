with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with Steam_Suite;

procedure Test_Runner is
   function Run is new AUnit.Run.Test_Runner_With_Status (Steam_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   AUnit.Reporter.Text.Set_Use_ANSI_Colors (Reporter, False);
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
