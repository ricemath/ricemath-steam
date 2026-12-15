with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Float;

package body Ricemath_Steam.Generic_Region5 is
   use Core;
   use Errors;
   package Floats is new Ricemath_Steam.Generic_Float (Real);
   package Wide is new Ricemath_Steam.Generic_Core (Long_Float);
   P_Range : aliased constant String := "p <= 50 MPa";
   T_Range : aliased constant String := "1073.15 K <= t <= 2273.15 K";
   H_Name : aliased constant String := "h";
   S_Name : aliased constant String := "s";
   Finite_Reason : aliased constant String := "must be finite";
   Root_Reason : aliased constant String :=
     "temperature root did not converge";
   Gas_R : constant Long_Float := 0.461_526;
   Ideal : constant Term_Table :=
     [(0, 0, -0.131_799_836_742_01e2),
      (0, 1, 0.685_408_416_344_34e1),
      (0, -3, -0.248_051_489_334_66e-1),
      (0, -2, 0.369_015_349_803_33),
      (0, -1, -0.311_613_182_139_25e1),
      (0, 2, -0.329_616_265_389_17)];
   Residual : constant Term_Table :=
     [(1, 1, 0.157_364_048_552_59e-2),
      (1, 2, 0.901_537_616_739_44e-3),
      (1, 3, -0.502_700_776_776_48e-2),
      (2, 3, 0.224_400_374_094_85e-5),
      (2, 9, -0.411_632_754_534_71e-5),
      (3, 7, 0.379_194_548_229_55e-7)];

   function Gibbs_At (P, T : Long_Float) return Point is
      Pi  : constant Long_Float := P / 1.0;
      Tau : constant Long_Float := 1000.0 / T;
      D   : constant Derivs := Series (Residual, Pi, Tau);
      I   : constant Sums_Result := Sums (Ideal, Tau);
   begin
      return (Pi => Pi, Tau => Tau, D =>
        (G => Floats.Log (Pi) + I.S0 + D.F,
         Gp => 1.0 / Pi + D.Fx, Gpp => D.Fxx - 1.0 / (Pi * Pi),
         Gt => I.S1 + D.Fy, Gtt => I.S2 + D.Fyy, Gpt => D.Fxy));
   end Gibbs_At;

   function Check_P (P : Real) return Values.Real_Result is
     (Check (Core_Texts.P_Name'Access, Core_Texts.Positive_Reason'Access,
             P_Range'Access, P, 0.0, 50.0, False));

   function Check_T (T : Real) return Values.Real_Result is
     (Check (Core_Texts.T_Name'Access, Core_Texts.Positive_Reason'Access,
             T_Range'Access, T, 1073.15, 2273.15, False));

   function Eval (P, T : Long_Float) return Values.State_Result is
     (From_Gibbs (P, T, Gibbs_At (P, T)));

   function Region5 (P, T : Real) return Values.State_Result is
      Pc : constant Values.Real_Result := Check_P (P);
   begin
      if not Pc.Ok then
         return (Ok => False, Failure => Pc.Failure);
      end if;
      declare
         Tc : constant Values.Real_Result := Check_T (T);
      begin
         if not Tc.Ok then
            return (Ok => False, Failure => Tc.Failure);
         end if;
         return Eval (Long_Float (P), Long_Float (T));
      end;
   end Region5;

   function Region5_Thermal_Coefficients
     (P, T : Real) return Coefficients_Result
   is
      Pc : constant Values.Real_Result := Check_P (P);
   begin
      if not Pc.Ok then
         return (Ok => False, Failure => Pc.Failure);
      end if;
      declare
         Tc : constant Values.Real_Result := Check_T (T);
      begin
         if not Tc.Ok then
            return (Ok => False, Failure => Tc.Failure);
         end if;
      end;
      declare
         Pv : constant Long_Float := Long_Float (P);
         Tv : constant Long_Float := Long_Float (T);
         Pt : constant Point := Gibbs_At (Pv, Tv);
         G : Gibbs renames Pt.D;
         Alpha : constant Long_Float := (1.0 - Pt.Tau * G.Gpt / G.Gp) / Tv;
         Kappa : constant Long_Float := -(Pt.Pi * G.Gpp / G.Gp) / Pv;
         V : constant Long_Float :=
           (Gas_R * Tv) * (Pt.Pi * G.Gp) / (Pv * 1000.0);
         Cp : constant Long_Float := -(Gas_R * ((Pt.Tau * Pt.Tau) * G.Gtt));
         Mu : constant Long_Float := 1000.0 * V * (Tv * Alpha - 1.0) / Cp;
         A : constant Values.Real_Result := Value (Alpha);
         K : constant Values.Real_Result := Value (Kappa);
         M : constant Values.Real_Result := Value (Mu);
      begin
         if not A.Ok then
            return (Ok => False, Failure => A.Failure);
         elsif not K.Ok then
            return (Ok => False, Failure => K.Failure);
         elsif not M.Ok then
            return (Ok => False, Failure => M.Failure);
         end if;
         return (Ok => True, Value => [A.Value, K.Value, M.Value]);
      end;
   end Region5_Thermal_Coefficients;

   function Property_At
     (P, T : Long_Float; Enthalpy : Boolean) return Wide.Values.Real_Result;
   function Property_At
     (P, T : Long_Float; Enthalpy : Boolean) return Wide.Values.Real_Result
   is
      Pt : constant Point := Gibbs_At (P, T);
      Wp : constant Wide.Point :=
        (Pt.Pi, Pt.Tau, (Pt.D.G, Pt.D.Gp, Pt.D.Gpp,
                        Pt.D.Gt, Pt.D.Gtt, Pt.D.Gpt));
      St : constant Wide.Values.State_Result := Wide.From_Gibbs (P, T, Wp);
   begin
      if not St.Ok then
         return (Ok => False, Failure => St.Failure);
      end if;
      return (Ok => True, Value => (if Enthalpy then St.Value.H
                                   else St.Value.S));
   end Property_At;

   function Inverse
     (P, X : Real; Enthalpy : Boolean) return Values.State_Result;
   function Inverse
     (P, X : Real; Enthalpy : Boolean) return Values.State_Result
   is
      Pc : constant Values.Real_Result := Check_P (P);
      Name : constant Text := (if Enthalpy then H_Name'Access
                               else S_Name'Access);
      Lo : Long_Float := 1073.15;
      Hi : Long_Float := 2273.15;
      Target : constant Long_Float := Long_Float (X);
   begin
      if not Pc.Ok then
         return (Ok => False, Failure => Pc.Failure);
      end if;
      if not Floats.Is_Finite (X) then
         return (Ok => False, Failure =>
           Invalid_Input_Error (Name, Finite_Reason'Access));
      end if;
      declare
         Pv : constant Long_Float := Long_Float (P);
         Low : constant Wide.Values.Real_Result :=
           Property_At (Pv, Lo, Enthalpy);
         High : constant Wide.Values.Real_Result :=
           Property_At (Pv, Hi, Enthalpy);
      begin
         if not Low.Ok then
            return (Ok => False, Failure => Low.Failure);
         elsif not High.Ok then
            return (Ok => False, Failure => High.Failure);
         end if;
         if Target < Low.Value or else Target > High.Value then
            return (Ok => False, Failure =>
              Out_Of_Range_Error (Name, T_Range'Access));
         elsif Target <= Low.Value then
            return Eval (Pv, Lo);
         elsif Target >= High.Value then
            return Eval (Pv, Hi);
         end if;
         for K in 1 .. 200 loop
            declare
               Mid : constant Long_Float := Lo + (Hi - Lo) * 0.5;
               Y : Wide.Values.Real_Result;
            begin
               if Mid <= Lo or else Mid >= Hi then
                  return Eval (Pv, Lo);
               end if;
               Y := Property_At (Pv, Mid, Enthalpy);
               if not Y.Ok then
                  return (Ok => False, Failure => Y.Failure);
               end if;
               if Y.Value <= Target then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
      end;
      return (Ok => False, Failure => No_Value_Error (Root_Reason'Access));
   end Inverse;

   function Region5_Ph (P, H : Real) return Values.State_Result is
     (Inverse (P, H, True));
   function Region5_Ps (P, S : Real) return Values.State_Result is
     (Inverse (P, S, False));
end Ricemath_Steam.Generic_Region5;
