with Ricemath_Steam.Errors;
with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Generic_Conductivity;
with Ricemath_Steam.Generic_Conductivity_Critical;
with Ricemath_Steam.Generic_Region1;
with Ricemath_Steam.Generic_Region2;
with Ricemath_Steam.Generic_Region2_Metastable;
with Ricemath_Steam.Generic_Region3;
with Ricemath_Steam.Generic_Region4;
with Ricemath_Steam.Generic_Region5;
with Ricemath_Steam.Generic_Select;
with Ricemath_Steam.Generic_State;

package body Ricemath_Steam.Generic_State_Uncertain is
   use Core_Texts;

   H_Name : aliased constant String := "h";
   S_Name : aliased constant String := "s";
   X_Name : aliased constant String := "x";
   Gradient_Reason : aliased constant String :=
     "gradient point outside the range";
   Big : constant Long_Float := Long_Float'Last;

   package R1 is new Generic_Region1 (Real);
   package R2 is new Generic_Region2 (Real);
   package RM is new Generic_Region2_Metastable (Real);
   package R3 is new Generic_Region3 (Real);
   package R5 is new Generic_Region5 (Real);
   package SL is new Generic_Select (Real);
   package KB is new Generic_Conductivity (Real);
   package KC is new Generic_Conductivity_Critical (Real);
   package W1 is new Generic_Region1 (Long_Float);
   package W2 is new Generic_Region2 (Long_Float);
   package WM is new Generic_Region2_Metastable (Long_Float);
   package W3 is new Generic_Region3 (Long_Float);
   package W4 is new Generic_Region4 (Long_Float);
   package W5 is new Generic_Region5 (Long_Float);
   package WS is new Generic_Select (Long_Float);
   package WB is new Generic_Conductivity (Long_Float);
   package WC is new Generic_Conductivity_Critical (Long_Float);

   subtype In_Vec is Uncertain.Gradient;
   type Long_Vector is array (1 .. Uncertain.Max_Outputs) of Long_Float;
   type Flat (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Count : Natural := 0;
            V : Long_Vector := [others => 0.0];
         when False =>
            Failure : Errors.Error;
      end case;
   end record;
   --  The outputs of one plain call as Long_Float; Real values keep bits.

   generic
      type Num is digits <>;
      with package V is new Ricemath_Steam.Generic_State (Num);
   function Flat_State (S : V.State_Result) return Flat;
   function Flat_State (S : V.State_Result) return Flat is
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return (Ok => True, Count => 10,
              V => [Long_Float (S.Value.P), Long_Float (S.Value.T),
                    Long_Float (S.Value.Rho), Long_Float (S.Value.V),
                    Long_Float (S.Value.U), Long_Float (S.Value.H),
                    Long_Float (S.Value.S), Long_Float (S.Value.Cp),
                    Long_Float (S.Value.Cv), Long_Float (S.Value.W)]);
   end Flat_State;

   generic
      type Num is digits <>;
      with package V is new Ricemath_Steam.Generic_State (Num);
   function Flat_Real (S : V.Real_Result) return Flat;
   function Flat_Real (S : V.Real_Result) return Flat is
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return (Ok => True, Count => 1,
              V => [1 => Long_Float (S.Value), others => 0.0]);
   end Flat_Real;

   function F1 is new Flat_State (Real, R1.Core.Values);
   function F2 is new Flat_State (Real, R2.Core.Values);
   function FM is new Flat_State (Real, RM.Core.Values);
   function F3 is new Flat_State (Real, R3.Core.Values);
   function F5 is new Flat_State (Real, R5.Core.Values);
   function FS is new Flat_State (Real, SL.Core.Values);
   function G1 is new Flat_State (Long_Float, W1.Core.Values);
   function G2 is new Flat_State (Long_Float, W2.Core.Values);
   function GM is new Flat_State (Long_Float, WM.Core.Values);
   function G3 is new Flat_State (Long_Float, W3.Core.Values);
   function G5 is new Flat_State (Long_Float, W5.Core.Values);
   function GS is new Flat_State (Long_Float, WS.Core.Values);
   function Q is new Flat_Real (Real, SL.Core.Values);
   function QW is new Flat_Real (Long_Float, WS.Core.Values);
   function KBF is new Flat_Real (Real, KB.Core.Values);
   function KBW is new Flat_Real (Long_Float, WB.Core.Values);
   function KCF is new Flat_Real (Real, KC.Core.Values);
   function KCW is new Flat_Real (Long_Float, WC.Core.Values);

   function Thc (S : SL.Thermal_Result) return Flat is
     (if S.Ok then (Ok => True, Count => 3,
        V => [Long_Float (S.Value (1)), Long_Float (S.Value (2)),
              Long_Float (S.Value (3)), others => 0.0])
      else (Ok => False, Failure => S.Failure));
   function Thc_W (S : WS.Thermal_Result) return Flat is
     (if S.Ok then (Ok => True, Count => 3,
        V => [S.Value (1), S.Value (2), S.Value (3), others => 0.0])
      else (Ok => False, Failure => S.Failure));

   function Wet (S : SL.Wet_Result) return Flat is
     (if S.Ok then (Ok => True, Count => 4,
        V => [Long_Float (S.Value (1)), Long_Float (S.Value (2)),
              Long_Float (S.Value (3)), Long_Float (S.Value (4)),
              others => 0.0])
      else (Ok => False, Failure => S.Failure));
   function Wet_W (S : WS.Wet_Result) return Flat is
     (if S.Ok then (Ok => True, Count => 4,
        V => [S.Value (1), S.Value (2), S.Value (3), S.Value (4),
              others => 0.0])
      else (Ok => False, Failure => S.Failure));
   function Coef (S : R5.Coefficients_Result) return Flat is
     (if S.Ok then (Ok => True, Count => 3,
        V => [Long_Float (S.Value (1)), Long_Float (S.Value (2)),
              Long_Float (S.Value (3)), others => 0.0])
      else (Ok => False, Failure => S.Failure));
   function Coef_W (S : W5.Coefficients_Result) return Flat is
     (if S.Ok then (Ok => True, Count => 3,
        V => [S.Value (1), S.Value (2), S.Value (3), others => 0.0])
      else (Ok => False, Failure => S.Failure));

   procedure Five
     (Wide : not null access function (X : In_Vec) return Flat;
      X0 : In_Vec; I : Positive; H : Long_Float; Count : Natural;
      Slope : out Long_Vector; Good : out Boolean);
   procedure Five
     (Wide : not null access function (X : In_Vec) return Flat;
      X0 : In_Vec; I : Positive; H : Long_Float; Count : Natural;
      Slope : out Long_Vector; Good : out Boolean)
   is
      Off : constant array (1 .. 4) of Long_Float :=
        [-2.0 * H, -H, H, 2.0 * H];
      Pt : array (1 .. 4) of Flat;
   begin
      Slope := [others => 0.0];
      Good := False;
      for J in Pt'Range loop
         declare
            X : In_Vec := X0;
         begin
            X (I) := X0 (I) + Off (J);
            Pt (J) := Wide (X);
         end;
         if not Pt (J).Ok then
            return;
         end if;
      end loop;
      for K in 1 .. Count loop
         Slope (K) := (8.0 * (Pt (3).V (K) - Pt (2).V (K))
                       - (Pt (4).V (K) - Pt (1).V (K))) / (12.0 * H);
      end loop;
      Good := True;
   end Five;

   procedure Jacobian
     (Wide : not null access function (X : In_Vec) return Flat;
      X0 : In_Vec; N, Count : Natural; Rel : Long_Float;
      Slopes : out Uncertain.Slope_Table; Good : out Boolean);
   procedure Jacobian
     (Wide : not null access function (X : In_Vec) return Flat;
      X0 : In_Vec; N, Count : Natural; Rel : Long_Float;
      Slopes : out Uncertain.Slope_Table; Good : out Boolean)
   is
   begin
      Slopes := [others => [others => 0.0]];
      Good := True;
      for I in 1 .. N loop
         declare
            H : Long_Float :=
              Rel * (if abs X0 (I) > 1.0 then abs X0 (I) else 1.0);
            Coarse, Mid, Fine : Long_Vector;
            Step : Boolean;
         begin
            --  Near the edge of the range the step shrinks until it fits.
            for Try in 1 .. 12 loop
               Five (Wide, X0, I, 2.0 * H, Count, Coarse, Step);
               if Step then
                  Five (Wide, X0, I, H, Count, Mid, Step);
               end if;
               if Step then
                  Five (Wide, X0, I, H / 2.0, Count, Fine, Step);
               end if;
               exit when Step;
               H := H / 4.0;
            end loop;
            if not Step then
               Good := False;
               return;
            end if;
            for K in 1 .. Count loop
               --  Romberg: the five-point rule has the error h**4, one
               --  step removes h**4 and the next removes h**6.
               Slopes (K) (I) :=
                 (64.0 * ((16.0 * Fine (K) - Mid (K)) / 15.0)
                  - (16.0 * Mid (K) - Coarse (K)) / 15.0) / 63.0;
            end loop;
         end;
      end loop;
   end Jacobian;

   function Nominals (Plain : Flat) return Uncertain.Real_Vector;
   function Nominals (Plain : Flat) return Uncertain.Real_Vector is
      Result : Uncertain.Real_Vector := [others => 0.0];
   begin
      for K in 1 .. Plain.Count loop
         Result (K) := Uncertain.To_Real (Plain.V (K));
      end loop;
      return Result;
   end Nominals;

   function Values_Of (Inputs : Uncertain.Measured_Array) return In_Vec;
   function Values_Of (Inputs : Uncertain.Measured_Array) return In_Vec is
      X0 : In_Vec := [others => 0.0];
   begin
      for I in Inputs'Range loop
         X0 (I) := Inputs (I).Value;
      end loop;
      return X0;
   end Values_Of;

   function Run
     (Inputs : Uncertain.Measured_Array; Limits : Uncertain.Limit_Array;
      Plain : Flat;
      Wide : not null access function (X : In_Vec) return Flat;
      Rel : Long_Float := 3.0e-3) return Uncertain.Vector_Result;
   function Run
     (Inputs : Uncertain.Measured_Array; Limits : Uncertain.Limit_Array;
      Plain : Flat;
      Wide : not null access function (X : In_Vec) return Flat;
      Rel : Long_Float := 3.0e-3) return Uncertain.Vector_Result
   is
      Slopes : Uncertain.Slope_Table;
      Good : Boolean;
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      Jacobian (Wide, Values_Of (Inputs), Inputs'Length, Plain.Count, Rel,
                Slopes, Good);
      if not Good then
         return Uncertain.Unavailable_Vector
           (Plain.Count, Gradient_Reason'Access);
      end if;
      return Uncertain.Propagate_Vector
        (Inputs, Limits, Plain.Count, Nominals (Plain), Slopes);
   end Run;

   --  Saturated region 3: rho solves p (rho, t) = p_sat (t), so the total
   --  derivative in t uses the slope of p_sat and the (rho, t) form.
   function Run_Sat
     (T : Measured; Limits : Uncertain.Limit_Array; Plain : Flat)
      return Uncertain.Vector_Result;
   function Run_Sat
     (T : Measured; Limits : Uncertain.Limit_Array; Plain : Flat)
      return Uncertain.Vector_Result
   is
      function Forward (X : In_Vec) return Flat;
      function Forward (X : In_Vec) return Flat is
        (G3 (W3.Region3 (X (1), X (2))));
      Jac : Uncertain.Slope_Table;
      Good : Boolean;
      Xs : In_Vec := [Plain.V (3), T.Value, 0.0];
      Slopes : Uncertain.Slope_Table := [others => [others => 0.0]];
      Dp : constant W4.Core.Values.Real_Result :=
        W4.Saturation_Pressure_Slope (T.Value);
      Rho_T : Long_Float;
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      Jacobian (Forward'Access, Xs, 2, Plain.Count, 2.0e-4, Jac, Good);
      if Good and then Jac (1) (1) /= 0.0 then
         --  One Newton step removes the rounding of the bisection.
         Xs (1) := Xs (1) - (Forward (Xs).V (1) - W4.Pressure (T.Value))
           / Jac (1) (1);
         Jacobian (Forward'Access, Xs, 2, Plain.Count, 2.0e-4, Jac, Good);
      end if;
      if not Good or else not Dp.Ok or else Jac (1) (1) = 0.0 then
         return Uncertain.Unavailable_Vector
           (Plain.Count, Gradient_Reason'Access);
      end if;
      Rho_T := (Dp.Value - Jac (1) (2)) / Jac (1) (1);
      for K in 1 .. Plain.Count loop
         Slopes (K) (1) := Jac (K) (1) * Rho_T + Jac (K) (2);
      end loop;
      Slopes (1) (1) := Dp.Value;
      Slopes (2) (1) := 1.0;
      return Uncertain.Propagate_Vector
        ([T], Limits, Plain.Count, Nominals (Plain), Slopes);
   end Run_Sat;

   --  A call that solves for one forward variable (rho of region 3 from p
   --  and t, or t of region 5 from p and h or s): the gradient comes from
   --  the smooth forward form and the implicit function rule. Unknown is the
   --  forward variable that is solved for, Con the output that equals the
   --  constraint input Ci, and Fixed the forward variable that is input Fi.
   function Run_Implicit
     (Inputs : Uncertain.Measured_Array; Limits : Uncertain.Limit_Array;
      Plain : Flat;
      Forward : not null access function (X : In_Vec) return Flat;
      X0 : In_Vec; Unknown, Con, Ci, Fi : Positive; Rel : Long_Float)
      return Uncertain.Vector_Result;
   function Run_Implicit
     (Inputs : Uncertain.Measured_Array; Limits : Uncertain.Limit_Array;
      Plain : Flat;
      Forward : not null access function (X : In_Vec) return Flat;
      X0 : In_Vec; Unknown, Con, Ci, Fi : Positive; Rel : Long_Float)
      return Uncertain.Vector_Result
   is
      Slopes : Uncertain.Slope_Table := [others => [others => 0.0]];
      Jac : Uncertain.Slope_Table;
      Good : Boolean;
      Xs : In_Vec := X0;
      At_X : Flat;
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      Jacobian (Forward, Xs, 2, Plain.Count, Rel, Jac, Good);
      --  One Newton step removes the rounding of the solver of the plain call.
      At_X := Forward (Xs);
      if Good and then At_X.Ok and then Jac (Con) (Unknown) /= 0.0 then
         Xs (Unknown) := Xs (Unknown)
           - (At_X.V (Con) - Inputs (Ci).Value) / Jac (Con) (Unknown);
         Jacobian (Forward, Xs, 2, Plain.Count, Rel, Jac, Good);
      end if;
      if not Good or else Jac (Con) (Unknown) = 0.0 then
         return Uncertain.Unavailable_Vector
           (Plain.Count, Gradient_Reason'Access);
      end if;
      for K in 1 .. Plain.Count loop
         Slopes (K) (Ci) := Jac (K) (Unknown) / Jac (Con) (Unknown);
         Slopes (K) (Fi) := Jac (K) (Fi)
           - Jac (K) (Unknown) * Jac (Con) (Fi) / Jac (Con) (Unknown);
      end loop;
      --  The fixed input and the constrained output are inputs by definition.
      Slopes (Fi) := [others => 0.0];
      Slopes (Fi) (Fi) := 1.0;
      Slopes (Con) := [others => 0.0];
      Slopes (Con) (Ci) := 1.0;
      return Uncertain.Propagate_Vector
        (Inputs, Limits, Plain.Count, Nominals (Plain), Slopes);
   end Run_Implicit;
   function One (Vec : Uncertain.Vector_Result) return Result;
   function One (Vec : Uncertain.Vector_Result) return Result is
     (if Vec.Ok then (Ok => True, Item => Vec.Items (1))
      else (Ok => False, Failure => Vec.Failure));

   function Lim (Name : Errors.Text; Lo, Hi : Long_Float)
     return Uncertain.Limit;
   function Lim (Name : Errors.Text; Lo, Hi : Long_Float)
     return Uncertain.Limit is ((Name => Name, Lo => Lo, Hi => Hi));

   function Region1 (P, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (G1 (W1.Region1 (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.0, 100.0),
                           Lim (T_Name'Access, 273.15, 623.15)],
                  F1 (R1.Region1 (Uncertain.To_Real (P.Value),
                                  Uncertain.To_Real (T.Value))), Wide'Access);
   end Region1;

   function Region2 (P, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (G2 (W2.Region2 (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.0, 100.0),
                           Lim (T_Name'Access, 273.15, 1073.15)],
                  F2 (R2.Region2 (Uncertain.To_Real (P.Value),
                                  Uncertain.To_Real (T.Value))), Wide'Access);
   end Region2;

   function Region2_Metastable (P, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (GM (WM.Region2_Metastable (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.000_611_657, 10.0),
                           Lim (T_Name'Access, 0.0, Big)],
                  FM (RM.Region2_Metastable (Uncertain.To_Real (P.Value),
                                  Uncertain.To_Real (T.Value))), Wide'Access);
   end Region2_Metastable;

   function Region3 (Rho, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (G3 (W3.Region3 (X (1), X (2))));
   begin
      return Run ([Rho, T], [Lim (Rho_Name'Access, 0.0, Big),
                             Lim (T_Name'Access, 623.15, 863.15)],
                  F3 (R3.Region3 (Uncertain.To_Real (Rho.Value),
                                  Uncertain.To_Real (T.Value))),
                  Wide'Access, 1.0e-3);
   end Region3;

   function Region3_Pt (P, T : Measured) return Vector_Result is
      function Forward (X : In_Vec) return Flat;
      function Forward (X : In_Vec) return Flat is
        (G3 (W3.Region3 (X (1), X (2))));
      Plain : constant Flat :=
        F3 (R3.Region3_Pt (Uncertain.To_Real (P.Value),
                           Uncertain.To_Real (T.Value)));
   begin
      return Run_Implicit
        ([P, T], [Lim (P_Name'Access, 0.0, 100.0),
                  Lim (T_Name'Access, 647.096, 863.15)], Plain,
         Forward'Access, [(if Plain.Ok then Plain.V (3) else 0.0),
                          T.Value, 0.0], Unknown => 1, Con => 1,
         Ci => 1, Fi => 2, Rel => 1.0e-3);
   end Region3_Pt;

   function Region5 (P, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (G5 (W5.Region5 (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.0, 50.0),
                           Lim (T_Name'Access, 1073.15, 2273.15)],
                  F5 (R5.Region5 (Uncertain.To_Real (P.Value),
                                  Uncertain.To_Real (T.Value))), Wide'Access);
   end Region5;

   function Region5_Ph (P, H : Measured) return Vector_Result is
      function Forward (X : In_Vec) return Flat;
      function Forward (X : In_Vec) return Flat is
        (G5 (W5.Region5 (X (1), X (2))));
      Lo : constant W5.Core.Values.State_Result :=
        W5.Region5 (P.Value, 1073.15);
      Hi : constant W5.Core.Values.State_Result :=
        W5.Region5 (P.Value, 2273.15);
      Plain : constant Flat :=
        F5 (R5.Region5_Ph (Uncertain.To_Real (P.Value),
                           Uncertain.To_Real (H.Value)));
   begin
      return Run_Implicit
        ([P, H],
         [Lim (P_Name'Access, 0.0, 50.0),
          Lim (H_Name'Access,
               (if Lo.Ok then Lo.Value.H else -Big),
               (if Hi.Ok then Hi.Value.H else Big))],
         Plain, Forward'Access,
         [P.Value, (if Plain.Ok then Plain.V (2) else 0.0), 0.0],
         Unknown => 2, Con => 6, Ci => 2, Fi => 1, Rel => 3.0e-3);
   end Region5_Ph;

   function Region5_Ps (P, S : Measured) return Vector_Result is
      function Forward (X : In_Vec) return Flat;
      function Forward (X : In_Vec) return Flat is
        (G5 (W5.Region5 (X (1), X (2))));
      Lo : constant W5.Core.Values.State_Result :=
        W5.Region5 (P.Value, 1073.15);
      Hi : constant W5.Core.Values.State_Result :=
        W5.Region5 (P.Value, 2273.15);
      Plain : constant Flat :=
        F5 (R5.Region5_Ps (Uncertain.To_Real (P.Value),
                           Uncertain.To_Real (S.Value)));
   begin
      return Run_Implicit
        ([P, S],
         [Lim (P_Name'Access, 0.0, 50.0),
          Lim (S_Name'Access,
               (if Lo.Ok then Lo.Value.S else -Big),
               (if Hi.Ok then Hi.Value.S else Big))],
         Plain, Forward'Access,
         [P.Value, (if Plain.Ok then Plain.V (2) else 0.0), 0.0],
         Unknown => 2, Con => 7, Ci => 2, Fi => 1, Rel => 3.0e-3);
   end Region5_Ps;

   function Region5_Thermal_Coefficients (P, T : Measured)
     return Vector_Result
   is
      function Wide (X : In_Vec) return Flat is
        (Coef_W (W5.Region5_Thermal_Coefficients (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.0, 50.0),
                           Lim (T_Name'Access, 1073.15, 2273.15)],
                  Coef (R5.Region5_Thermal_Coefficients
                          (Uncertain.To_Real (P.Value),
                           Uncertain.To_Real (T.Value))), Wide'Access);
   end Region5_Thermal_Coefficients;

   function State_Pt (P, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (GS (WS.State_Pt (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.0, 100.0),
                           Lim (T_Name'Access, 273.15, 2273.15)],
                  FS (SL.State_Pt (Uncertain.To_Real (P.Value),
                                   Uncertain.To_Real (T.Value))), Wide'Access);
   end State_Pt;

   function Saturated_Liquid (T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (GS (WS.Saturated_Liquid (X (1))));
   begin
      return Run ([T], [Lim (T_Name'Access, 273.15, 623.15)],
                  FS (SL.Saturated_Liquid (Uncertain.To_Real (T.Value))),
                  Wide'Access);
   end Saturated_Liquid;

   function Saturated_Vapor (T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (GS (WS.Saturated_Vapor (X (1))));
   begin
      return Run ([T], [Lim (T_Name'Access, 273.15, 623.15)],
                  FS (SL.Saturated_Vapor (Uncertain.To_Real (T.Value))),
                  Wide'Access);
   end Saturated_Vapor;

   function Saturated_Liquid_Region3 (T : Measured) return Vector_Result is
   begin
      return Run_Sat
        (T, [Lim (T_Name'Access, 623.15, 647.0)],
         F3 (R3.Saturated_Liquid_Region3 (Uncertain.To_Real (T.Value))));
   end Saturated_Liquid_Region3;

   function Saturated_Vapor_Region3 (T : Measured) return Vector_Result is
   begin
      return Run_Sat
        (T, [Lim (T_Name'Access, 623.15, 647.0)],
         F3 (R3.Saturated_Vapor_Region3 (Uncertain.To_Real (T.Value))));
   end Saturated_Vapor_Region3;

   Dome_Lo : constant Long_Float := W4.Pressure (273.15);
   Dome_Hi : constant Long_Float := W4.Pressure (623.15);

   function Wet_Properties_Px (P, X : Measured) return Vector_Result is
      function Wide (V : In_Vec) return Flat is
        (Wet_W (WS.Wet_Properties_Px (V (1), V (2))));
   begin
      return Run ([P, X], [Lim (P_Name'Access, Dome_Lo, Dome_Hi),
                           Lim (X_Name'Access, 0.0, 1.0)],
                  Wet (SL.Wet_Properties_Px (Uncertain.To_Real (P.Value),
                                             Uncertain.To_Real (X.Value))),
                  Wide'Access);
   end Wet_Properties_Px;

   --  Enthalpy or entropy limits of the dome at P (liquid and vapor at p_sat).
   function Dome (P : Long_Float; Entropy : Boolean)
     return Uncertain.Limit;
   function Dome (P : Long_Float; Entropy : Boolean)
     return Uncertain.Limit is
      Ts : constant W4.Core.Values.Real_Result :=
        W4.Saturation_Temperature (P);
      L : WS.Core.Values.State_Result;
      V : WS.Core.Values.State_Result;
      Name : constant Errors.Text :=
        (if Entropy then S_Name'Access else H_Name'Access);
   begin
      if not Ts.Ok then
         return Lim (Name, -Big, Big);
      end if;
      L := WS.Saturated_Liquid (Ts.Value);
      V := WS.Saturated_Vapor (Ts.Value);
      if not (L.Ok and then V.Ok) then
         return Lim (Name, -Big, Big);
      end if;
      return (if Entropy then Lim (Name, L.Value.S, V.Value.S)
              else Lim (Name, L.Value.H, V.Value.H));
   end Dome;

   --  Enthalpy or entropy limits of State_Ph and State_Ps at P: the ends of
   --  the 273.15 .. 1073.15 K range.
   function Span (P : Long_Float; Entropy : Boolean) return Uncertain.Limit;
   function Span (P : Long_Float; Entropy : Boolean) return Uncertain.Limit is
      Lo : constant WS.Core.Values.State_Result := WS.State_Pt (P, 273.15);
      Hi : constant WS.Core.Values.State_Result := WS.State_Pt (P, 1073.15);
      Name : constant Errors.Text :=
        (if Entropy then S_Name'Access else H_Name'Access);
   begin
      if not (Lo.Ok and then Hi.Ok) then
         return Lim (Name, -Big, Big);
      end if;
      return (if Entropy then Lim (Name, Lo.Value.S, Hi.Value.S)
              else Lim (Name, Lo.Value.H, Hi.Value.H));
   end Span;

   function State_Ph (P, H : Measured) return Vector_Result is
      function Forward (X : In_Vec) return Flat;
      function Forward (X : In_Vec) return Flat is
        (GS (WS.State_Pt (X (1), X (2))));
      Plain : constant Flat :=
        FS (SL.State_Ph (Uncertain.To_Real (P.Value),
                         Uncertain.To_Real (H.Value)));
   begin
      return Run_Implicit
        ([P, H], [Lim (P_Name'Access, 0.0, 100.0), Span (P.Value, False)],
         Plain, Forward'Access,
         [P.Value, (if Plain.Ok then Plain.V (2) else 0.0), 0.0],
         Unknown => 2, Con => 6, Ci => 2, Fi => 1, Rel => 3.0e-3);
   end State_Ph;

   function State_Ps (P, S : Measured) return Vector_Result is
      function Forward (X : In_Vec) return Flat;
      function Forward (X : In_Vec) return Flat is
        (GS (WS.State_Pt (X (1), X (2))));
      Plain : constant Flat :=
        FS (SL.State_Ps (Uncertain.To_Real (P.Value),
                         Uncertain.To_Real (S.Value)));
   begin
      return Run_Implicit
        ([P, S], [Lim (P_Name'Access, 0.0, 100.0), Span (P.Value, True)],
         Plain, Forward'Access,
         [P.Value, (if Plain.Ok then Plain.V (2) else 0.0), 0.0],
         Unknown => 2, Con => 7, Ci => 2, Fi => 1, Rel => 3.0e-3);
   end State_Ps;

   function Thermal_Coefficients_Pt (P, T : Measured) return Vector_Result is
      function Wide (X : In_Vec) return Flat is
        (Thc_W (WS.Thermal_Coefficients_Pt (X (1), X (2))));
   begin
      return Run ([P, T], [Lim (P_Name'Access, 0.0, 100.0),
                           Lim (T_Name'Access, 273.15, 1073.15)],
                  Thc (SL.Thermal_Coefficients_Pt
                         (Uncertain.To_Real (P.Value),
                          Uncertain.To_Real (T.Value))), Wide'Access);
   end Thermal_Coefficients_Pt;

   function Quality_Ph (P, H : Measured) return Result is
      function Wide (X : In_Vec) return Flat is
        (QW (WS.Quality_Ph (X (1), X (2))));
   begin
      return One (Run ([P, H], [Lim (P_Name'Access, Dome_Lo, Dome_Hi),
                                Dome (P.Value, False)],
                      Q (SL.Quality_Ph (Uncertain.To_Real (P.Value),
                                        Uncertain.To_Real (H.Value))),
                      Wide'Access));
   end Quality_Ph;

   function Quality_Ps (P, S : Measured) return Result is
      function Wide (X : In_Vec) return Flat is
        (QW (WS.Quality_Ps (X (1), X (2))));
   begin
      return One (Run ([P, S], [Lim (P_Name'Access, Dome_Lo, Dome_Hi),
                                Dome (P.Value, True)],
                      Q (SL.Quality_Ps (Uncertain.To_Real (P.Value),
                                        Uncertain.To_Real (S.Value))),
                      Wide'Access));
   end Quality_Ps;

   function Thermal_Conductivity_Background (Rho, T : Measured)
     return Result
   is
      function Wide (X : In_Vec) return Flat is
        (KBW (WB.Thermal_Conductivity_Background (X (1), X (2))));
   begin
      return One (Run ([Rho, T], [Lim (Rho_Name'Access, 0.0, Big),
                                  Lim (T_Name'Access, 273.15, 1173.15)],
                       KBF (KB.Thermal_Conductivity_Background
                              (Uncertain.To_Real (Rho.Value),
                               Uncertain.To_Real (T.Value))), Wide'Access));
   end Thermal_Conductivity_Background;

   function Thermal_Conductivity_Rho_T (Rho, T : Measured) return Result is
      function Wide (X : In_Vec) return Flat is
        (KCW (WC.Thermal_Conductivity_Rho_T (X (1), X (2))));
   begin
      return One (Run ([Rho, T], [Lim (Rho_Name'Access, 0.0, Big),
                                  Lim (T_Name'Access, 623.15, 863.15)],
                       KCF (KC.Thermal_Conductivity_Rho_T
                              (Uncertain.To_Real (Rho.Value),
                               Uncertain.To_Real (T.Value))), Wide'Access));
   end Thermal_Conductivity_Rho_T;
end Ricemath_Steam.Generic_State_Uncertain;
