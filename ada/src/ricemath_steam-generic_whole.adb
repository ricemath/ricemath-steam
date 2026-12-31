with Ricemath_Steam.Generic_Region3;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Viscosity;
with Ricemath_Steam.Generic_Conductivity;
with Ricemath_Steam.Generic_Conductivity_Critical;
with Ricemath_Steam.Core_Texts;
package body Ricemath_Steam.Generic_Whole is
   use type Sel.Region;
   package R3 is new Generic_Region3 (Real);
   package R4 is new Generic_Region4 (Real);
   package V is new Generic_Viscosity (Real);
   package K is new Generic_Conductivity (Real);
   package KC is new Generic_Conductivity_Critical (Real);
   Reason : aliased constant String :=
     "region3 below 647.096 K needs the density, use region3";
   function Steam_State (P, T : Real) return Result is
      Reg : constant Sel.Region_Result := Sel.Region_Of (P, T);
      St : Sel.Core.Values.State_Result;
      Answer : Whole_State;
   begin
      if not Reg.Ok then
         return (False, Reg.Failure);
      end if;
      if Reg.Value = Sel.Three then
         if Long_Float (T) < 647.096 then
            return (False, Errors.Out_Of_Range_Error
              (Core_Texts.T_Name'Access, Reason'Access));
         end if;
         declare
            R : constant R3.Core.Values.State_Result := R3.Region3_Pt (P, T);
         begin
            if not R.Ok then
               return (False, R.Failure);
            end if;
            St := (True, (R.Value.P, R.Value.T, R.Value.Rho, R.Value.V,
                          R.Value.U, R.Value.H, R.Value.S, R.Value.Cp,
                          R.Value.Cv, R.Value.W));
         end;
      else
         St := Sel.State_Pt (P, T);
      end if;
      if not St.Ok then
         return (False, St.Failure);
      end if;
      Answer.State := St.Value;
      Answer.Region_Of := Reg.Value;
      Answer.Phase_Of := Liquid;
      if Long_Float (P) > 22.064 and then Long_Float (T) > 647.096 then
         Answer.Phase_Of := Supercritical;
      elsif Long_Float (T) >= 647.096 then
         Answer.Phase_Of := Vapor;
      end if;
      if Long_Float (P) <= 22.064 then
         declare
            R : constant R4.Core.Values.Real_Result :=
              R4.Saturation_Temperature (P);
         begin
            if R.Ok then
               Answer.Saturation_Temperature := (True, R.Value);
               Answer.Difference_To_Saturation :=
                 (True, Real (Long_Float (T) - Long_Float (R.Value)));
            end if;
         end;
      end if;
      if Long_Float (T) < 647.096 then
         declare
            R : constant R4.Core.Values.Real_Result :=
              R4.Saturation_Pressure (T);
         begin
            if R.Ok then
               Answer.Saturation_Pressure := (True, R.Value);
               if P < R.Value then
                  Answer.Phase_Of := Vapor;
               end if;
            end if;
         end;
      end if;
      declare
         Mu : constant V.Core.Values.Real_Result :=
           V.Viscosity (St.Value.Rho, St.Value.T);
      begin
         if not Mu.Ok then
            return (False, Mu.Failure);
         end if;
         Answer.Viscosity := Mu.Value;
      end;
      if Reg.Value = Sel.Three then
         declare
            R : constant KC.Core.Values.Real_Result :=
              KC.Thermal_Conductivity_Rho_T (St.Value.Rho, St.Value.T);
         begin
            if R.Ok then
               Answer.Thermal_Conductivity := (True, R.Value);
            end if;
         end;
      else
         declare
            R : constant K.Core.Values.Real_Result :=
              K.Thermal_Conductivity_Background (St.Value.Rho, St.Value.T);
         begin
            if R.Ok then
               Answer.Thermal_Conductivity := (True, R.Value);
            end if;
         end;
      end if;
      return (True, Answer);
   end Steam_State;
end Ricemath_Steam.Generic_Whole;
