with Ada.Strings.Equal_Case_Insensitive;
with Ricemath_Steam.Pairs_Texts;
with Ricemath_Steam.Generic_Viscosity;
with Ricemath_Steam.Generic_Surface;
with Ricemath_Steam.Generic_Conductivity_Critical;
package body Ricemath_Steam.Generic_By_Name is
   use Pairs_Texts;
   package Visc is new Ricemath_Steam.Generic_Viscosity (Real);
   package Surf is new Ricemath_Steam.Generic_Surface (Real);
   package Cond is new Ricemath_Steam.Generic_Conductivity_Critical (Real);
   subtype Sel_Values is Pairs.Sel.Core.Values.Real_Result;

   function State_From
     (Input1 : Property; Value1 : Real;
      Input2 : Property; Value2 : Real) return State_Result
   is
      function Is_Pair (A, B : Property) return Boolean is
        ((Input1 = A and then Input2 = B)
         or else (Input1 = B and then Input2 = A));
      function Ordered (A : Property) return Real is
        (if Input1 = A then Value1 else Value2);
   begin
      if Is_Pair (Pressure, Temperature) then
         return Pairs.Sel.State_Pt (Ordered (Pressure),
                                    Ordered (Temperature));
      elsif Is_Pair (Pressure, Enthalpy) then
         return Pairs.Sel.State_Ph (Ordered (Pressure),
                                    Ordered (Enthalpy));
      elsif Is_Pair (Pressure, Entropy) then
         return Pairs.Sel.State_Ps (Ordered (Pressure),
                                    Ordered (Entropy));
      elsif Is_Pair (Pressure, Quality) then
         return Pairs.State_Px (Ordered (Pressure), Ordered (Quality));
      elsif Is_Pair (Temperature, Quality) then
         return Pairs.State_Tx (Ordered (Temperature), Ordered (Quality));
      elsif Is_Pair (Temperature, Entropy) then
         return Pairs.State_Ts (Ordered (Temperature), Ordered (Entropy));
      elsif Is_Pair (Temperature, Volume) then
         return Pairs.State_Tv (Ordered (Temperature), Ordered (Volume));
      elsif Is_Pair (Temperature, Density) then
         return Pairs.State_Trho (Ordered (Temperature),
                                  Ordered (Density));
      elsif Is_Pair (Pressure, Volume) then
         return Pairs.State_Pv (Ordered (Pressure), Ordered (Volume));
      elsif Is_Pair (Enthalpy, Entropy) then
         return Pairs.State_Hs (Ordered (Enthalpy), Ordered (Entropy));
      end if;
      return (False, Errors.Invalid_Input_Error
        (Input_Name'Access, Pair_Reason'Access));
   end State_From;

   pragma Annotate (Gnatcheck, Exempt_On,
     "Metrics_Cyclomatic_Complexity",
     "Keep the existing dispatch order and accepted property aliases.");
   function Property_Of
     (Output : Property;
      Input1 : Property; Value1 : Real;
      Input2 : Property; Value2 : Real) return Value_Result
   is
      St : constant State_Result :=
        State_From (Input1, Value1, Input2, Value2);

      function Wet return Boolean;
      function Wet return Boolean is
         X : Sel_Values;
      begin
         if Input1 = Quality or else Input2 = Quality then
            return True;
         end if;
         X := Pairs.Sel.Quality_Ph (St.Value.P, St.Value.H);
         return X.Ok and then Long_Float (X.Value) > 0.0
           and then Long_Float (X.Value) < 1.0;
      end Wet;

      function Wrap (R : Visc.Core.Values.Real_Result)
        return Value_Result is
        (if R.Ok then (True, Long_Float (R.Value))
         else (False, R.Failure));
      function Wrap (R : Cond.Core.Values.Real_Result)
        return Value_Result is
        (if R.Ok then (True, Long_Float (R.Value))
         else (False, R.Failure));
      function Wrap (R : Surf.Core.Values.Real_Result)
        return Value_Result is
        (if R.Ok then (True, Long_Float (R.Value))
         else (False, R.Failure));

      function Quality_Of return Value_Result;
      function Quality_Of return Value_Result is
         X : Sel_Values;
         function Is_Pair (A, B : Property) return Boolean is
           ((Input1 = A and then Input2 = B)
            or else (Input1 = B and then Input2 = A));
      begin
         if Input1 = Quality then
            return (True, Long_Float (Value1));
         elsif Input2 = Quality then
            return (True, Long_Float (Value2));
         elsif Is_Pair (Pressure, Enthalpy) then
            X := Pairs.Sel.Quality_Ph (St.Value.P, St.Value.H);
         elsif Is_Pair (Pressure, Entropy) then
            X := Pairs.Sel.Quality_Ps (St.Value.P, St.Value.S);
         else
            return (False, Errors.No_Value_Error
              (No_Quality_Reason'Access));
         end if;
         if not X.Ok then
            return (False, X.Failure);
         elsif Long_Float (X.Value) > 0.0
           and then Long_Float (X.Value) < 1.0
         then
            return (True, Long_Float (X.Value));
         end if;
         return (False, Errors.No_Value_Error (Single_Reason'Access));
      end Quality_Of;

      Wet_Error : constant Value_Result :=
        (False, Errors.No_Value_Error (Wet_Reason'Access));
      Mu : Visc.Core.Values.Real_Result;
      Lam : Cond.Core.Values.Real_Result;
   begin
      if not St.Ok then
         return (False, St.Failure);
      end if;
      case Output is
         when Temperature => return (True, Long_Float (St.Value.T));
         when Pressure => return (True, Long_Float (St.Value.P));
         when Enthalpy => return (True, Long_Float (St.Value.H));
         when Entropy => return (True, Long_Float (St.Value.S));
         when Volume => return (True, Long_Float (St.Value.V));
         when Density => return (True, Long_Float (St.Value.Rho));
         when Internal_Energy => return (True, Long_Float (St.Value.U));
         when Cp => return (True, Long_Float (St.Value.Cp));
         when Cv => return (True, Long_Float (St.Value.Cv));
         when Speed_Of_Sound => return (True, Long_Float (St.Value.W));
         when Quality => return Quality_Of;
         when Viscosity =>
            if Wet then
               return Wet_Error;
            end if;
            return Wrap (Visc.Viscosity (St.Value.Rho, St.Value.T));
         when Thermal_Conductivity =>
            if Wet then
               return Wet_Error;
            end if;
            return Wrap (Cond.Thermal_Conductivity_Rho_T
                           (St.Value.Rho, St.Value.T));
         when Surface_Tension =>
            return Wrap (Surf.Surface_Tension (St.Value.T));
         when Prandtl_Number =>
            if Wet then
               return Wet_Error;
            end if;
            Mu := Visc.Viscosity (St.Value.Rho, St.Value.T);
            if not Mu.Ok then
               return (False, Mu.Failure);
            end if;
            Lam := Cond.Thermal_Conductivity_Rho_T
              (St.Value.Rho, St.Value.T);
            if not Lam.Ok then
               return (False, Lam.Failure);
            end if;
            return (True, Long_Float (St.Value.Cp) * 1000.0
                    * Long_Float (Mu.Value) / Long_Float (Lam.Value));
      end case;
   end Property_Of;
   pragma Annotate (Gnatcheck, Exempt_Off,
     "Metrics_Cyclomatic_Complexity",
     "Keep the existing dispatch order and accepted property aliases.");

   type Parsed (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Property;
         when False => Failure : Errors.Error;
      end case;
   end record;

   function Parse (Name : String; Which : Errors.Text) return Parsed;
   pragma Annotate (Gnatcheck, Exempt_On,
     "Metrics_Cyclomatic_Complexity",
     "Keep the existing dispatch order and accepted property aliases.");
   function Parse (Name : String; Which : Errors.Text) return Parsed is
      function Is_Name (S : String) return Boolean is
        (Ada.Strings.Equal_Case_Insensitive (Name, S));
   begin
      if Is_Name ("temperature") or else Is_Name ("T") then
         return (True, Temperature);
      elsif Is_Name ("pressure") or else Is_Name ("P") then
         return (True, Pressure);
      elsif Is_Name ("enthalpy") or else Is_Name ("H") then
         return (True, Enthalpy);
      elsif Is_Name ("entropy") or else Is_Name ("S") then
         return (True, Entropy);
      elsif Is_Name ("volume") then
         return (True, Volume);
      elsif Is_Name ("density") or else Is_Name ("D") then
         return (True, Density);
      elsif Is_Name ("internal_energy") or else Is_Name ("internalenergy")
        or else Is_Name ("U")
      then
         return (True, Internal_Energy);
      elsif Is_Name ("cp") or else Is_Name ("C") then
         return (True, Cp);
      elsif Is_Name ("cv") or else Is_Name ("O") then
         return (True, Cv);
      elsif Is_Name ("speed_of_sound") or else Is_Name ("speedofsound")
        or else Is_Name ("A")
      then
         return (True, Speed_Of_Sound);
      elsif Is_Name ("quality") or else Is_Name ("Q") then
         return (True, Quality);
      elsif Is_Name ("viscosity") or else Is_Name ("V") then
         return (True, Viscosity);
      elsif Is_Name ("thermal_conductivity") or else Is_Name ("conductivity")
        or else Is_Name ("L")
      then
         return (True, Thermal_Conductivity);
      elsif Is_Name ("surface_tension") or else Is_Name ("surfacetension")
        or else Is_Name ("I")
      then
         return (True, Surface_Tension);
      elsif Is_Name ("prandtl") or else Is_Name ("prandtl_number") then
         return (True, Prandtl_Number);
      end if;
      return (False, Errors.Invalid_Input_Error
        (Which, Names_Reason'Access));
   end Parse;
   pragma Annotate (Gnatcheck, Exempt_Off,
     "Metrics_Cyclomatic_Complexity",
     "Keep the existing dispatch order and accepted property aliases.");

   function Property_Text
     (Output : String;
      Input1 : String; Value1 : Real;
      Input2 : String; Value2 : Real) return Value_Result
   is
      O : constant Parsed := Parse (Output, Output_Name'Access);
      A : constant Parsed := Parse (Input1, Input1_Name'Access);
      B : constant Parsed := Parse (Input2, Input2_Name'Access);
   begin
      if not O.Ok then
         return (False, O.Failure);
      elsif not A.Ok then
         return (False, A.Failure);
      elsif not B.Ok then
         return (False, B.Failure);
      end if;
      return Property_Of (O.Value, A.Value, Value1, B.Value, Value2);
   end Property_Text;
end Ricemath_Steam.Generic_By_Name;
