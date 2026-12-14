with Ricemath_Steam.Errors;

generic
   type Real is digits <>;
package Ricemath_Steam.Generic_State
  with SPARK_Mode => Off  --  float arithmetic is outside SPARK proof
is

   type State is record
      P   : Real;  --  Pressure, MPa.
      T   : Real;  --  Temperature, K.
      Rho : Real;  --  Density, kg/m^3.
      V   : Real;  --  Specific volume, m^3/kg.
      U   : Real;  --  Specific internal energy, kJ/kg.
      H   : Real;  --  Specific enthalpy, kJ/kg.
      S   : Real;  --  Specific entropy, kJ/(kg K).
      Cp  : Real;  --  Isobaric heat capacity, kJ/(kg K).
      Cv  : Real;  --  Isochoric heat capacity, kJ/(kg K).
      W   : Real;  --  Speed of sound, m/s.
   end record;

   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;
         when False =>
            Failure : Errors.Error;
      end case;
   end record;

   type State_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : State;
         when False =>
            Failure : Errors.Error;
      end case;
   end record;

end Ricemath_Steam.Generic_State;
