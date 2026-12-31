with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Steam.Generic_State;
with Ricemath_Steam.Generic_B23;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region2_Metastable;
with Ricemath_Steam.Generic_Region3;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Region5;
with Ricemath_Steam.Generic_Viscosity;
with Ricemath_Steam.Generic_Conductivity;
with Ricemath_Steam.Generic_Conductivity_Critical;
with Ricemath_Steam.Generic_Dielectric;
with Ricemath_Steam.Generic_Ionization;
with Ricemath_Steam.Generic_Refractive;
with Ricemath_Steam.Generic_Surface;
with Ricemath_Steam.Generic_State_Pairs;
with Ricemath_Steam.Errors;
package body Ricemath_Steam.Generic_Bulk is
   package B is new Generic_B23 (Real);
   package S is new Generic_Select (Real);
   package R1 is new Generic_Region1 (Real);
   package R2 is new Generic_Region2 (Real);
   package RM is new Generic_Region2_Metastable (Real);
   package R3 is new Generic_Region3 (Real);
   package R4 is new Generic_Region4 (Real);
   package R5 is new Generic_Region5 (Real);
   package V is new Generic_Viscosity (Real);
   package K is new Generic_Conductivity (Real);
   package KC is new Generic_Conductivity_Critical (Real);
   package D is new Generic_Dielectric (Real);
   package I is new Generic_Ionization (Real);
   package RF is new Generic_Refractive (Real);
   package SF is new Generic_Surface (Real);
   package P is new Generic_State_Pairs (Real);
   function Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   Nan : constant Real := Real (Bits (16#7FF8_0000_0000_0000#));
   function Function_Count return Natural is (45);
   function Function_Id (Name : String) return Integer is
   begin
      for Id in 0 .. Function_Count - 1 loop
         declare
            function Matches return Boolean;
            function Matches return Boolean is
            begin
               case Id is
                  when 0 => return Name = "b23_pressure";
                  when 1 => return Name = "b23_temperature";
                  when 2 => return Name = "saturation_pressure";
                  when 3 => return Name = "saturation_temperature";
                  when 4 => return Name = "saturation_pressure_slope";
                  when 5 => return Name = "saturation_temperature_slope";
                  when 6 => return Name = "vaporization_enthalpy";
                  when 7 => return Name = "surface_tension";
                  when 8 => return Name = "viscosity";
                  when 9 => return Name = "thermal_conductivity_background";
                  when 10 => return Name = "thermal_conductivity";
                  when 11 => return Name = "thermal_conductivity_rho_t";
                  when 12 => return Name = "dielectric_constant";
                  when 13 => return Name = "refractive_index";
                  when 14 => return Name = "ionization_" & "pkw";
                  when 15 => return Name = "ionization_" & "pkw_pt";
                  when 16 => return Name = "ionization_" & "pkw_saturated_liquid";
                  when 17 => return Name = "neutral_ph";
                  when 18 => return Name = "region5_thermal_coefficients";
                  when 19 => return Name = "thermal_coefficients_pt";
                  when 20 => return Name = "quality_ph";
                  when 21 => return Name = "quality_ps";
                  when 22 => return Name = "wet_properties_px";
                  when 23 => return Name = "region1";
                  when 24 => return Name = "region2";
                  when 25 => return Name = "region2_metastable";
                  when 26 => return Name = "region3";
                  when 27 => return Name = "region3_pt";
                  when 28 => return Name = "region5";
                  when 29 => return Name = "region5_ph";
                  when 30 => return Name = "region5_ps";
                  when 31 => return Name = "saturated_liquid_region3";
                  when 32 => return Name = "saturated_vapor_region3";
                  when 33 => return Name = "state_pt";
                  when 34 => return Name = "saturated_liquid";
                  when 35 => return Name = "saturated_vapor";
                  when 36 => return Name = "state_ph";
                  when 37 => return Name = "state_ps";
                  when 38 => return Name = "state_px";
                  when 39 => return Name = "state_tx";
                  when 40 => return Name = "state_ts";
                  when 41 => return Name = "state_tv";
                  when 42 => return Name = "state_trho";
                  when 43 => return Name = "state_pv";
                  when 44 => return Name = "state_hs";
                  when others => return False;
               end case;
            end Matches;
         begin
            if Matches then
               return Id;
            end if;
         end;
      end loop;
      return -4;
   end Function_Id;
   function Function_Shape (Id : Integer) return Shape is
   begin
      case Id is
         when 0 => return (1, 1);
         when 1 => return (1, 1);
         when 2 => return (1, 1);
         when 3 => return (1, 1);
         when 4 => return (1, 1);
         when 5 => return (1, 1);
         when 6 => return (1, 1);
         when 7 => return (1, 1);
         when 8 => return (2, 1);
         when 9 => return (2, 1);
         when 10 => return (2, 1);
         when 11 => return (2, 1);
         when 12 => return (2, 1);
         when 13 => return (3, 1);
         when 14 => return (2, 1);
         when 15 => return (2, 1);
         when 16 => return (1, 1);
         when 17 => return (2, 1);
         when 18 => return (2, 3);
         when 19 => return (2, 3);
         when 20 => return (2, 1);
         when 21 => return (2, 1);
         when 22 => return (2, 4);
         when 23 => return (2, 10);
         when 24 => return (2, 10);
         when 25 => return (2, 10);
         when 26 => return (2, 10);
         when 27 => return (2, 10);
         when 28 => return (2, 10);
         when 29 => return (2, 10);
         when 30 => return (2, 10);
         when 31 => return (1, 10);
         when 32 => return (1, 10);
         when 33 => return (2, 10);
         when 34 => return (1, 10);
         when 35 => return (1, 10);
         when 36 => return (2, 10);
         when 37 => return (2, 10);
         when 38 => return (2, 10);
         when 39 => return (2, 10);
         when 40 => return (2, 10);
         when 41 => return (2, 10);
         when 42 => return (2, 10);
         when 43 => return (2, 10);
         when 44 => return (2, 10);
         when others => return (0, 0);
      end case;
   end Function_Shape;
   type Flat is record
      Values : Vector (1 .. 10) := [others => 0.0];
      Status : Integer := 0;
   end record;
   function Error_Status (E : Errors.Error) return Integer is
     (case E.Kind is
         when Invalid_Input => 1,
         when Out_Of_Range => 2,
         when No_Value => 3);
   generic
      with package Values is new Ricemath_Steam.Generic_State (Real);
   function Flatten_State (R : Values.State_Result) return Flat;
   function Flatten_State (R : Values.State_Result) return Flat is
   begin
      if not R.Ok then
         return ([others => Nan], Error_Status (R.Failure));
      end if;
      return ([R.Value.P, R.Value.T, R.Value.Rho, R.Value.V,
               R.Value.U, R.Value.H, R.Value.S, R.Value.Cp,
               R.Value.Cv, R.Value.W], 0);
   end Flatten_State;
   generic
      with package Values is new Ricemath_Steam.Generic_State (Real);
   function Flatten_Real (R : Values.Real_Result) return Flat;
   function Flatten_Real (R : Values.Real_Result) return Flat is
   begin
      if not R.Ok then
         return ([others => Nan], Error_Status (R.Failure));
      end if;
      return ([1 => R.Value, others => 0.0], 0);
   end Flatten_Real;
   function FS_R1 is new Flatten_State (R1.Core.Values);
   function FS_R2 is new Flatten_State (R2.Core.Values);
   function FS_RM is new Flatten_State (RM.Core.Values);
   function FS_R3 is new Flatten_State (R3.Core.Values);
   function FS_R5 is new Flatten_State (R5.Core.Values);
   function FS_S is new Flatten_State (S.Core.Values);
   function FS_P is new Flatten_State (P.Sel.Core.Values);
   function FR_B is new Flatten_Real (B.Values);
   function FR_R4 is new Flatten_Real (R4.Core.Values);
   function FR_SF is new Flatten_Real (SF.Core.Values);
   function FR_V is new Flatten_Real (V.Core.Values);
   function FR_K is new Flatten_Real (K.Core.Values);
   function FR_KC is new Flatten_Real (KC.Core.Values);
   function FR_D is new Flatten_Real (D.Core.Values);
   function FR_RF is new Flatten_Real (RF.Core.Values);
   function FR_S is new Flatten_Real (S.Core.Values);
   function FR_I is new Flatten_Real (I.Sel.Core.Values);
   function Small_Row (Id : Integer; A : Vector) return Flat;
   function Small_Row (Id : Integer; A : Vector) return Flat is
   begin
      case Id is
         when 0 => return FR_B (B.B23_Pressure (A (1)));
         when 1 => return FR_B (B.B23_Temperature (A (1)));
         when 2 => return FR_R4 (R4.Saturation_Pressure (A (1)));
         when 3 => return FR_R4 (R4.Saturation_Temperature (A (1)));
         when 4 => return FR_R4 (R4.Saturation_Pressure_Slope (A (1)));
         when 5 => return FR_R4 (R4.Saturation_Temperature_Slope (A (1)));
         when 6 => return FR_R4 (R4.Vaporization_Enthalpy (A (1)));
         when 7 => return FR_SF (SF.Surface_Tension (A (1)));
         when others => return ([others => Nan], 3);
      end case;
   end Small_Row;
   function Scalar_Row (Id : Integer; A : Vector) return Flat;
   function Scalar_Row (Id : Integer; A : Vector) return Flat is
   begin
      case Id is
         when 0 .. 7 => return Small_Row (Id, A);
         when 8 => return FR_V (V.Viscosity (A (1), A (2)));
         when 9 => return FR_K (K.Thermal_Conductivity_Background (A (1), A (2)));
         when 11 => return FR_KC (KC.Thermal_Conductivity_Rho_T (A (1), A (2)));
         when 12 => return FR_D (D.Dielectric_Constant (A (1), A (2)));
         when 13 => return FR_RF (RF.Refractive_Index (A (1), A (2), A (3)));
         when 14 => return FR_I (I.Pkw (A (1), A (2)));
         when 15 => return FR_I (I.Pkw_Pt (A (1), A (2)));
         when 16 => return FR_I (I.Pkw_Saturated_Liquid (A (1)));
         when 17 => return FR_I (I.Neutral_Ph (A (1), A (2)));
         when 20 => return FR_S (S.Quality_Ph (A (1), A (2)));
         when 21 => return FR_S (S.Quality_Ps (A (1), A (2)));
         when others => return FR_KC (KC.At_Pt (A (1), A (2)));
      end case;
   end Scalar_Row;
   function Region_Row (Id : Integer; A : Vector) return Flat;
   function Region_Row (Id : Integer; A : Vector) return Flat is
   begin
      case Id is
         when 23 => return FS_R1 (R1.Region1 (A (1), A (2)));
         when 24 => return FS_R2 (R2.Region2 (A (1), A (2)));
         when 25 => return FS_RM (RM.Region2_Metastable (A (1), A (2)));
         when 26 => return FS_R3 (R3.Region3 (A (1), A (2)));
         when 27 => return FS_R3 (R3.Region3_Pt (A (1), A (2)));
         when 28 => return FS_R5 (R5.Region5 (A (1), A (2)));
         when 29 => return FS_R5 (R5.Region5_Ph (A (1), A (2)));
         when 30 => return FS_R5 (R5.Region5_Ps (A (1), A (2)));
         when 31 => return FS_R3 (R3.Saturated_Liquid_Region3 (A (1)));
         when 32 => return FS_R3 (R3.Saturated_Vapor_Region3 (A (1)));
         when others => return ([others => Nan], 3);
      end case;
   end Region_Row;
   function State_Row (Id : Integer; A : Vector) return Flat;
   function State_Row (Id : Integer; A : Vector) return Flat is
   begin
      case Id is
         when 23 .. 32 => return Region_Row (Id, A);
         when 33 => return FS_S (S.State_Pt (A (1), A (2)));
         when 34 => return FS_S (S.Saturated_Liquid (A (1)));
         when 35 => return FS_S (S.Saturated_Vapor (A (1)));
         when 36 => return FS_S (S.State_Ph (A (1), A (2)));
         when 37 => return FS_S (S.State_Ps (A (1), A (2)));
         when 38 => return FS_P (P.State_Px (A (1), A (2)));
         when 39 => return FS_P (P.State_Tx (A (1), A (2)));
         when 40 => return FS_P (P.State_Ts (A (1), A (2)));
         when 41 => return FS_P (P.State_Tv (A (1), A (2)));
         when 42 => return FS_P (P.State_Trho (A (1), A (2)));
         when 43 => return FS_P (P.State_Pv (A (1), A (2)));
         when 44 => return FS_P (P.State_Hs (A (1), A (2)));
         when others => return ([others => Nan], 3);
      end case;
   end State_Row;
   function Evaluate (Id : Integer; A : Vector) return Flat;
   function Evaluate (Id : Integer; A : Vector) return Flat is
      Answer : Flat;
   begin
      if Id >= 23 then
         return State_Row (Id, A);
      elsif Id = 18 then
         declare
            R : constant R5.Coefficients_Result :=
              R5.Region5_Thermal_Coefficients (A (1), A (2));
         begin
            if not R.Ok then
               return ([others => Nan], Error_Status (R.Failure));
            end if;
            Answer.Values (1 .. 3) := Vector (R.Value);
         end;
      elsif Id = 19 then
         declare
            R : constant S.Thermal_Result :=
              S.Thermal_Coefficients_Pt (A (1), A (2));
         begin
            if not R.Ok then
               return ([others => Nan], Error_Status (R.Failure));
            end if;
            Answer.Values (1 .. 3) := Vector (R.Value);
         end;
      elsif Id = 22 then
         declare
            R : constant S.Wet_Result :=
              S.Wet_Properties_Px (A (1), A (2));
         begin
            if not R.Ok then
               return ([others => Nan], Error_Status (R.Failure));
            end if;
            Answer.Values (1 .. 4) := Vector (R.Value);
         end;
      else
         return Scalar_Row (Id, A);
      end if;
      return Answer;
   end Evaluate;
   procedure Call_Batch
     (Id : Integer; X : Inputs; Y : Outputs;
      Row_Status : in out Status_Vector; Code : out Integer)
   is
      Sh : constant Shape := Function_Shape (Id);
      A : Vector (1 .. 3) := [others => 0.0];
   begin
      Code := -1;
      if Sh.N_Inputs = 0 then
         return;
      end if;
      Code := -3;
      if X'Length /= Sh.N_Inputs or else Y'Length /= Sh.N_Outputs then
         return;
      end if;
      for Col of X loop
         if Col = null then
            Code := -2;
            return;
         elsif Col'Length /= 1 and then Col'Length /= Row_Status'Length then
            return;
         end if;
      end loop;
      for Col of Y loop
         if Col /= null and then Col'Length /= Row_Status'Length then
            return;
         end if;
      end loop;
      for Row in 0 .. Row_Status'Length - 1 loop
         for Col in X'Range loop
            A (Col - X'First + 1) := X (Col)
              (X (Col)'First + (if X (Col)'Length = 1 then 0 else Row));
         end loop;
         declare
            R : constant Flat := Evaluate (Id, A);
         begin
            Row_Status (Row_Status'First + Row) := R.Status;
            for Col in Y'Range loop
               if Y (Col) /= null then
                  Y (Col) (Y (Col)'First + Row) :=
                    R.Values (Col - Y'First + 1);
               end if;
            end loop;
         end;
      end loop;
      Code := 0;
   end Call_Batch;
end Ricemath_Steam.Generic_Bulk;
