with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Steam.Core_Texts;
with Ricemath_Steam.Select_Texts;
with Ricemath_Steam.Pairs_Texts;
with Ricemath_Steam.Generic_Float;
with Ricemath_Steam.Generic_Region4;
package body Ricemath_Steam.Generic_State_Pairs is
   use Errors;
   use Core_Texts;
   use Select_Texts;
   use Pairs_Texts;
   package W is new Ricemath_Steam.Generic_Select (Long_Float);
   package Sat is new Ricemath_Steam.Generic_Region4 (Long_Float);
   package Fl is new Ricemath_Steam.Generic_Float (Long_Float);
   subtype Wide_State is W.Core.Values.State;

   function Nan_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   Nan : constant Long_Float := Nan_Bits (16#7FF8_0000_0000_0000#);

   T_Min : constant Long_Float := 273.15;
   T_Sat_Max : constant Long_Float := 623.15;
   P_Max : constant Long_Float := 100.0;
   P_Min : constant Long_Float := 1.0E-6;
   Scan_Tol : constant Long_Float := 1.0E-10;
   Edge_Tol : constant Long_Float := 1.0E-12;
   Entropy_Floor : constant Long_Float := 0.461_526;

   type Ev (Ok : Boolean := False) is record
      case Ok is
         when True => V : Long_Float;
         when False => Failure : Errors.Error;
      end case;
   end record;

   type Root_Array is array (1 .. 3) of Long_Float;
   type Roots is record
      V : Root_Array := [others => 0.0];
      N : Natural := 0;
   end record;
   type Scan_Result (Ok : Boolean := False) is record
      case Ok is
         when True => Found : Roots;
         when False => Failure : Errors.Error;
      end case;
   end record;
   type Brent_Result (Ok : Boolean := False) is record
      case Ok is
         when True => X : Long_Float;
         when False => Failure : Errors.Error;
      end case;
   end record;

   type Grid is record
      Geometric : Boolean;
      Lo, Hi : Long_Float;
      N : Natural;
   end record;

   function Grid_At (G : Grid; I : Natural) return Long_Float;
   function Grid_At (G : Grid; I : Natural) return Long_Float is
   begin
      if G.Geometric then
         if I >= G.N then
            return G.Hi;
         end if;
         return G.Lo * Fl.Pow (G.Hi / G.Lo,
                               Long_Float (I) / Long_Float (G.N));
      elsif I <= 1600 then
         return T_Min + 0.5 * Long_Float (I);
      end if;
      return 1073.15 + 5.0 * Long_Float (I - 1600);
   end Grid_At;

   function T_Grid return Grid is (False, 0.0, 0.0, 1600 + 240);
   function Geometric (Lo, Hi : Long_Float; N : Natural) return Grid is
     (True, Lo, Hi, N);

   function Fail (Name, Reason : Text) return Errors.Error is
     (Out_Of_Range_Error (Name, Reason));

   function Sign_Of (X : Long_Float) return Boolean is (X < 0.0);

   generic
      with function F (X : Long_Float) return Ev;
   package Solver is
      function Brent (A0, B0, Fa0, Fb0 : Long_Float) return Brent_Result;
      function Scan (G : Grid) return Scan_Result;
   end Solver;

   package body Solver is
      function Brent (A0, B0, Fa0, Fb0 : Long_Float) return Brent_Result is
         A : Long_Float := A0;
         B : Long_Float := B0;
         Fa : Long_Float := Fa0;
         Fb : Long_Float := Fb0;
         C : Long_Float := A0;
         Fc : Long_Float := Fa0;
         D : Long_Float := B0 - A0;
         E : Long_Float := B0 - A0;
         Tol, M, S, P, Q, R, Tmp : Long_Float;
      begin
         if Fa = 0.0 then
            return (True, A);
         elsif Fb = 0.0 then
            return (True, B);
         end if;
         for Step in 1 .. 100 loop
            if (Fb > 0.0) = (Fc > 0.0) then
               C := A;
               Fc := Fa;
               D := B - A;
               E := D;
            end if;
            if abs Fc < abs Fb then
               A := B;
               B := C;
               C := A;
               Fa := Fb;
               Fb := Fc;
               Fc := Fa;
            end if;
            Tol := 2.0 * Long_Float'Epsilon * abs B
              + 0.5 * Scan_Tol * abs B;
            M := 0.5 * (C - B);
            if abs M <= Tol or else Fb = 0.0 then
               return (True, B);
            end if;
            if abs E < Tol or else abs Fa <= abs Fb then
               D := M;
               E := M;
            else
               S := Fb / Fa;
               if A = C then
                  P := 2.0 * M * S;
                  Q := 1.0 - S;
               else
                  Q := Fa / Fc;
                  R := Fb / Fc;
                  P := S * (2.0 * M * Q * (Q - R) - (B - A) * (R - 1.0));
                  Q := (Q - 1.0) * (R - 1.0) * (S - 1.0);
               end if;
               if P > 0.0 then
                  Q := -Q;
               else
                  P := -P;
               end if;
               Tmp := Long_Float'Min (3.0 * M * Q - abs (Tol * Q),
                                      abs (E * Q));
               if 2.0 * P < Tmp then
                  E := D;
                  D := P / Q;
               else
                  D := M;
                  E := M;
               end if;
            end if;
            A := B;
            Fa := Fb;
            if abs D > Tol then
               B := B + D;
            elsif M > 0.0 then
               B := B + Tol;
            else
               B := B - Tol;
            end if;
            declare
               Y : constant Ev := F (B);
            begin
               if not Y.Ok then
                  return (False, Y.Failure);
               end if;
               Fb := Y.V;
            end;
         end loop;
         return (False, Fail (Solver_Name'Access, No_Convergence'Access));
      end Brent;

      procedure Push (R : in out Roots; X : Long_Float);
      procedure Push (R : in out Roots; X : Long_Float) is
      begin
         if R.N < 3 then
            R.V (R.N + 1) := X;
         end if;
         R.N := R.N + 1;
      end Push;

      function Scan (G : Grid) return Scan_Result is
         R : Roots;
         Prev_X, Prev_F, Before_X, Before_F : Long_Float := 0.0;
         Has_Prev, Has_Before : Boolean := False;
         Gold : constant Long_Float := 0.381_966_011_250_105;
      begin
         for I in 0 .. G.N loop
            declare
               Xi : constant Long_Float := Grid_At (G, I);
               Y : constant Ev := F (Xi);
               Fi : Long_Float;
            begin
               if not Y.Ok then
                  Has_Prev := False;
                  Has_Before := False;
               else
                  Fi := Y.V;
                  if Has_Before and then Has_Prev
                    and then Sign_Of (Before_F) = Sign_Of (Prev_F)
                    and then Sign_Of (Prev_F) = Sign_Of (Fi)
                    and then abs Prev_F < abs Before_F
                    and then abs Prev_F < abs Fi
                    and then abs Prev_F < 1.0E-3
                  then
                     declare
                        Sgn : constant Long_Float :=
                          (if Prev_F < 0.0 then -1.0 else 1.0);
                        Lo : Long_Float := Before_X;
                        Hi : Long_Float := Xi;
                        Fm : Long_Float;
                        Xm : Long_Float;
                     begin
                        for K in 1 .. 60 loop
                           declare
                              Pa : constant Long_Float :=
                                Lo + Gold * (Hi - Lo);
                              Pb : constant Long_Float :=
                                Hi - Gold * (Hi - Lo);
                              Ya : constant Ev := F (Pa);
                              Yb : constant Ev := F (Pb);
                           begin
                              if not Ya.Ok then
                                 return (False, Ya.Failure);
                              elsif not Yb.Ok then
                                 return (False, Yb.Failure);
                              end if;
                              if Sgn * Ya.V < Sgn * Yb.V then
                                 Hi := Pb;
                              else
                                 Lo := Pa;
                              end if;
                           end;
                        end loop;
                        Xm := (Lo + Hi) / 2.0;
                        declare
                           Ym : constant Ev := F (Xm);
                        begin
                           if not Ym.Ok then
                              return (False, Ym.Failure);
                           end if;
                           Fm := Ym.V;
                        end;
                        if Sign_Of (Fm) /= Sign_Of (Prev_F) then
                           declare
                              B1 : constant Brent_Result :=
                                Brent (Before_X, Xm, Before_F, Fm);
                           begin
                              if not B1.Ok then
                                 return (False, B1.Failure);
                              end if;
                              Push (R, B1.X);
                           end;
                           declare
                              B2 : constant Brent_Result :=
                                Brent (Xm, Xi, Fm, Fi);
                           begin
                              if not B2.Ok then
                                 return (False, B2.Failure);
                              end if;
                              Push (R, B2.X);
                           end;
                        end if;
                     end;
                  end if;
                  if (I = 0 or else I = G.N) and then abs Fi <= Edge_Tol
                    and then (not Has_Prev
                              or else Sign_Of (Prev_F) = Sign_Of (Fi))
                  then
                     Push (R, Xi);
                  elsif Has_Prev and then Sign_Of (Prev_F) /= Sign_Of (Fi)
                  then
                     declare
                        B3 : constant Brent_Result :=
                          Brent (Prev_X, Xi, Prev_F, Fi);
                     begin
                        if not B3.Ok then
                           return (False, B3.Failure);
                        end if;
                        Push (R, B3.X);
                     end;
                  end if;
                  Before_X := Prev_X;
                  Before_F := Prev_F;
                  Has_Before := Has_Prev;
                  Prev_X := Xi;
                  Prev_F := Fi;
                  Has_Prev := True;
               end if;
            end;
         end loop;
         R.N := Natural'Min (R.N, 4);
         return (True, R);
      end Scan;
   end Solver;

   function One_Root (Name : Text; R : Roots) return Brent_Result;
   function One_Root (Name : Text; R : Roots) return Brent_Result is
   begin
      case R.N is
         when 0 => return (False, Fail (Name, No_State'Access));
         when 1 => return (True, R.V (1));
         when others => return (False, Fail (Name, Ambiguous'Access));
      end case;
   end One_Root;

   function P_Top (T : Long_Float) return Long_Float is
     (if T > 1073.15 then 50.0 else P_Max);

   function Round (S : Wide_State) return State_Result;
   function Round (S : Wide_State) return State_Result is
      type Fields is array (1 .. 7) of Long_Float;
      Raw : constant Fields :=
        [S.P, S.T, S.Rho, S.V, S.U, S.H, S.S];
      Out_Values : array (1 .. 7) of Real;
   begin
      for I in Raw'Range loop
         declare
            Y : constant Sel.Core.Values.Real_Result :=
              Sel.Core.Value (Raw (I));
         begin
            if not Y.Ok then
               return (False, Y.Failure);
            end if;
            Out_Values (I) := Y.Value;
         end;
      end loop;
      return (True, (P => Out_Values (1), T => Out_Values (2),
                     Rho => Out_Values (3), V => Out_Values (4),
                     U => Out_Values (5), H => Out_Values (6),
                     S => Out_Values (7), Cp => Real (S.Cp),
                     Cv => Real (S.Cv), W => Real (S.W)));
   end Round;

   function Mix (L, G : Wide_State; X : Long_Float) return Wide_State;
   function Mix (L, G : Wide_State; X : Long_Float) return Wide_State is
      function M (A, B : Long_Float) return Long_Float is (A + X * (B - A));
      V : Long_Float;
   begin
      if X <= 0.0 then
         return L;
      elsif X >= 1.0 then
         return G;
      end if;
      V := M (L.V, G.V);
      return (P => L.P, T => L.T, Rho => 1.0 / V, V => V,
              U => M (L.U, G.U), H => M (L.H, G.H), S => M (L.S, G.S),
              Cp => Nan, Cv => Nan, W => Nan);
   end Mix;

   procedure Quality (Y, Lo, Hi, Floor : Long_Float;
                      Found : out Boolean; X : out Long_Float);
   procedure Quality (Y, Lo, Hi, Floor : Long_Float;
                      Found : out Boolean; X : out Long_Float) is
      function Slack (E : Long_Float) return Long_Float is
        (1.0E-12 * Long_Float'Max (abs E, Floor));
   begin
      Found := Y >= Lo - Slack (Lo) and then Y <= Hi + Slack (Hi);
      X := 0.0;
      if Found then
         X := Long_Float'Min (1.0,
                              Long_Float'Max (0.0, (Y - Lo) / (Hi - Lo)));
      end if;
   end Quality;

   --  The saturated liquid and vapor at temperature T (K).
   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True => L, G : Wide_State;
         when False => Failure : Errors.Error;
      end case;
   end record;

   function Sat_T (T : Long_Float) return Pair_Result;
   function Sat_T (T : Long_Float) return Pair_Result is
      L : constant W.Core.Values.State_Result := W.Saturated_Liquid (T);
      G : constant W.Core.Values.State_Result := W.Saturated_Vapor (T);
   begin
      if not L.Ok then
         return (False, L.Failure);
      elsif not G.Ok then
         return (False, G.Failure);
      end if;
      return (True, L.Value, G.Value);
   end Sat_T;

   function Sat_P (P : Long_Float) return Pair_Result;
   function Sat_P (P : Long_Float) return Pair_Result is
      T : constant Sat.Core.Values.Real_Result :=
        Sat.Saturation_Temperature (P);
      Pair : Pair_Result;
   begin
      if not T.Ok then
         return (False, T.Failure);
      end if;
      Pair := Sat_T (Long_Float'Max (T_Min, T.Value));
      if Pair.Ok then
         Pair.L.P := P;
         Pair.G.P := P;
      end if;
      return Pair;
   end Sat_P;

   function Check_X (X : Real) return Sel.Core.Values.Real_Result;
   function Check_X (X : Real) return Sel.Core.Values.Real_Result is
   begin
      if not Sel.Core.Values.Real_Result'(True, X).Ok
        or else Long_Float (X) /= Long_Float (X)
        or else abs Long_Float (X) > Long_Float'Last
      then
         return (False, Invalid_Input_Error
           (X_Name'Access, Finite_Reason'Access));
      elsif Long_Float (X) < 0.0 or else Long_Float (X) > 1.0 then
         return (False, Out_Of_Range_Error (X_Name'Access,
                                            X_Range'Access));
      end if;
      return (True, X);
   end Check_X;

   function Check_Finite (Name : Text; X : Real)
     return Sel.Core.Values.Real_Result;
   function Check_Finite (Name : Text; X : Real)
     return Sel.Core.Values.Real_Result is
   begin
      if Long_Float (X) /= Long_Float (X)
        or else abs Long_Float (X) > Long_Float'Last
      then
         return (False, Invalid_Input_Error (Name, Finite_Reason'Access));
      end if;
      return (True, X);
   end Check_Finite;

   function State_Px (P, X : Real) return State_Result is
      C : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (P_Name'Access, Positive_Reason'Access, Wet_P_Range'Access, P,
         Sat.Pressure (T_Min), Sat.Pressure (T_Sat_Max), False);
      Cx : Sel.Core.Values.Real_Result;
      Pair : Pair_Result;
   begin
      if not C.Ok then
         return (False, C.Failure);
      end if;
      Cx := Check_X (X);
      if not Cx.Ok then
         return (False, Cx.Failure);
      end if;
      Pair := Sat_P (Long_Float (P));
      if not Pair.Ok then
         return (False, Pair.Failure);
      end if;
      return Round (Mix (Pair.L, Pair.G, Long_Float (X)));
   end State_Px;

   function State_Tx (T, X : Real) return State_Result is
      C : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (T_Name'Access, Positive_Reason'Access, Tx_T_Range'Access, T,
         T_Min, T_Sat_Max, False);
      Cx : Sel.Core.Values.Real_Result;
      Pair : Pair_Result;
   begin
      if not C.Ok then
         return (False, C.Failure);
      end if;
      Cx := Check_X (X);
      if not Cx.Ok then
         return (False, Cx.Failure);
      end if;
      Pair := Sat_T (Long_Float (T));
      if not Pair.Ok then
         return (False, Pair.Failure);
      end if;
      return Round (Mix (Pair.L, Pair.G, Long_Float (X)));
   end State_Tx;

   function Pt (P, T : Long_Float) return W.Core.Values.State_Result is
     (W.State_Pt (P, T));

   function Entropy_Residual (T, S, P : Long_Float) return Ev;
   function Entropy_Residual (T, S, P : Long_Float) return Ev is
      St : constant W.Core.Values.State_Result := Pt (P, T);
   begin
      if not St.Ok then
         return (False, St.Failure);
      end if;
      return (True, (St.Value.S - S)
              / Long_Float'Max (abs S, Entropy_Floor));
   end Entropy_Residual;

   function Pressures_Ts (T, S : Real) return Pressures_Result is
      Ct : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (T_Name'Access, Positive_Reason'Access, Pt_Range'Access, T,
         T_Min, 2273.15, False);
      Cs : Sel.Core.Values.Real_Result;
      Tk : constant Long_Float := Long_Float (T);
      Sv : constant Long_Float := Long_Float (S);
      function F (X : Long_Float) return Ev is
        (Entropy_Residual (Tk, Sv, X));
      package Sol is new Solver (F);
      Found : Scan_Result;
      Ps : Long_Float;
      Kept : Roots;
   begin
      if not Ct.Ok then
         return (False, Ct.Failure);
      end if;
      Cs := Check_Finite (S_Name'Access, S);
      if not Cs.Ok then
         return (False, Cs.Failure);
      end if;
      Found := Sol.Scan (Geometric (P_Min, P_Top (Tk), 600));
      if not Found.Ok then
         return (False, Found.Failure);
      end if;
      Ps := Sat.Pressure (Tk);
      for I in 1 .. Natural'Min (Found.Found.N, 3) loop
         if Tk > T_Sat_Max
           or else abs (Found.Found.V (I) - Ps) > 1.0E-8 * Ps
         then
            Kept.N := Kept.N + 1;
            Kept.V (Kept.N) := Found.Found.V (I);
         end if;
      end loop;
      if Found.Found.N > 3 then
         Kept.N := 3;
      end if;
      case Kept.N is
         when 0 =>
            return (False, Fail (S_Name'Access, No_Entropy'Access));
         when 1 =>
            return (True, Real (Kept.V (1)), 0.0, False);
         when 2 =>
            return (True, Real (Kept.V (1)), Real (Kept.V (2)), True);
         when others =>
            return (False, Fail (S_Name'Access, Ambiguous_Three'Access));
      end case;
   end Pressures_Ts;

   function From_Root (P, T : Long_Float) return State_Result;
   function From_Root (P, T : Long_Float) return State_Result is
      St : constant W.Core.Values.State_Result := Pt (P, T);
   begin
      if not St.Ok then
         return (False, St.Failure);
      end if;
      return Round (St.Value);
   end From_Root;

   function State_Ts (T, S : Real) return State_Result is
      Ct : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (T_Name'Access, Positive_Reason'Access, Pt_Range'Access, T,
         T_Min, 2273.15, False);
      Cs : Sel.Core.Values.Real_Result;
      Tk : constant Long_Float := Long_Float (T);
      Sv : constant Long_Float := Long_Float (S);
      function F (X : Long_Float) return Ev is
        (Entropy_Residual (Tk, Sv, X));
      package Sol is new Solver (F);
      Pair : Pair_Result;
      Found : Boolean := False;
      X : Long_Float;
      Scanned : Scan_Result;
      Root : Brent_Result;
   begin
      if not Ct.Ok then
         return (False, Ct.Failure);
      end if;
      Cs := Check_Finite (S_Name'Access, S);
      if not Cs.Ok then
         return (False, Cs.Failure);
      end if;
      if Tk <= T_Sat_Max then
         Pair := Sat_T (Tk);
         if not Pair.Ok then
            return (False, Pair.Failure);
         end if;
         Quality (Sv, Pair.L.S, Pair.G.S, Entropy_Floor, Found, X);
         if Found then
            return Round (Mix (Pair.L, Pair.G, X));
         end if;
      end if;
      Scanned := Sol.Scan (Geometric (P_Min, P_Top (Tk), 600));
      if not Scanned.Ok then
         return (False, Scanned.Failure);
      end if;
      Root := One_Root (S_Name'Access, Scanned.Found);
      if not Root.Ok then
         return (False, Root.Failure);
      end if;
      return From_Root (Root.X, Tk);
   end State_Ts;

   function State_Tv (T, V : Real) return State_Result is
      Ct : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (T_Name'Access, Positive_Reason'Access, Pt_Range'Access, T,
         T_Min, 2273.15, False);
      Cv : Sel.Core.Values.Real_Result;
      Tk : constant Long_Float := Long_Float (T);
      Vv : constant Long_Float := Long_Float (V);
      function F (X : Long_Float) return Ev;
      function F (X : Long_Float) return Ev is
         St : constant W.Core.Values.State_Result := Pt (X, Tk);
      begin
         if not St.Ok then
            return (False, St.Failure);
         end if;
         return (True, St.Value.V / Vv - 1.0);
      end F;
      package Sol is new Solver (F);
      Pair : Pair_Result;
      Found : Boolean := False;
      X : Long_Float;
      Scanned : Scan_Result;
      Root : Brent_Result;
   begin
      if not Ct.Ok then
         return (False, Ct.Failure);
      end if;
      Cv := Sel.Core.Check (V_Name'Access, Positive_Reason'Access,
                            V_Range'Access, V, 0.0, Long_Float'Last, False);
      if not Cv.Ok then
         return (False, Cv.Failure);
      end if;
      if Tk <= T_Sat_Max then
         Pair := Sat_T (Tk);
         if not Pair.Ok then
            return (False, Pair.Failure);
         end if;
         Quality (Vv, Pair.L.V, Pair.G.V, 0.0, Found, X);
         if Found then
            return Round (Mix (Pair.L, Pair.G, X));
         end if;
      end if;
      Scanned := Sol.Scan (Geometric (P_Min, P_Top (Tk), 600));
      if not Scanned.Ok then
         return (False, Scanned.Failure);
      end if;
      Root := One_Root (V_Name'Access, Scanned.Found);
      if not Root.Ok then
         return (False, Root.Failure);
      end if;
      return From_Root (Root.X, Tk);
   end State_Tv;

   function State_Trho (T, Rho : Real) return State_Result is
      C : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (Rho_Name'Access, Positive_Reason'Access, Rho_Pos_Range'Access, Rho,
         0.0, Long_Float'Last, False);
   begin
      if not C.Ok then
         return (False, C.Failure);
      end if;
      return State_Tv (T, Real (1.0 / Long_Float (C.Value)));
   end State_Trho;

   function State_Pv (P, V : Real) return State_Result is
      Cp : constant Sel.Core.Values.Real_Result := Sel.Core.Check
        (P_Name'Access, Positive_Reason'Access, P_Max_Range'Access, P,
         0.0, P_Max, False);
      Cv : Sel.Core.Values.Real_Result;
      Pk : constant Long_Float := Long_Float (P);
      Vv : constant Long_Float := Long_Float (V);
      function F (X : Long_Float) return Ev;
      function F (X : Long_Float) return Ev is
         St : constant W.Core.Values.State_Result := Pt (Pk, X);
      begin
         if not St.Ok then
            return (False, St.Failure);
         end if;
         return (True, St.Value.V / Vv - 1.0);
      end F;
      package Sol is new Solver (F);
      Pair : Pair_Result;
      Found : Boolean := False;
      X : Long_Float;
      Scanned : Scan_Result;
      Root : Brent_Result;
   begin
      if not Cp.Ok then
         return (False, Cp.Failure);
      end if;
      Cv := Sel.Core.Check (V_Name'Access, Positive_Reason'Access,
                            V_Range'Access, V, 0.0, Long_Float'Last, False);
      if not Cv.Ok then
         return (False, Cv.Failure);
      end if;
      if Pk >= Sat.Pressure (T_Min) and then Pk <= Sat.Pressure (T_Sat_Max)
      then
         Pair := Sat_P (Pk);
         if not Pair.Ok then
            return (False, Pair.Failure);
         end if;
         Quality (Vv, Pair.L.V, Pair.G.V, 0.0, Found, X);
         if Found then
            return Round (Mix (Pair.L, Pair.G, X));
         end if;
      end if;
      Scanned := Sol.Scan (T_Grid);
      if not Scanned.Ok then
         return (False, Scanned.Failure);
      end if;
      Root := One_Root (V_Name'Access, Scanned.Found);
      if not Root.Ok then
         return (False, Root.Failure);
      end if;
      return From_Root (Pk, Root.X);
   end State_Pv;

   function State_Hs (H, S : Real) return State_Result is
      Ch : constant Sel.Core.Values.Real_Result :=
        Check_Finite (H_Name'Access, H);
      Cs : Sel.Core.Values.Real_Result;
      Hv : constant Long_Float := Long_Float (H);
      Sv : constant Long_Float := Long_Float (S);
      function Isentrope (P : Long_Float) return W.Core.Values.State_Result;
      function Isentrope (P : Long_Float) return W.Core.Values.State_Result
      is
         Pair : Pair_Result;
         Found : Boolean := False;
         X : Long_Float;
      begin
         if P >= Sat.Pressure (T_Min) and then P <= Sat.Pressure (T_Sat_Max)
         then
            Pair := Sat_P (P);
            if not Pair.Ok then
               return (False, Pair.Failure);
            end if;
            Quality (Sv, Pair.L.S, Pair.G.S, Entropy_Floor, Found, X);
            if Found then
               return (True, Mix (Pair.L, Pair.G, X));
            end if;
         end if;
         return W.State_Ps (P, Sv);
      end Isentrope;
      function F (X : Long_Float) return Ev;
      function F (X : Long_Float) return Ev is
         St : constant W.Core.Values.State_Result := Isentrope (X);
      begin
         if not St.Ok then
            return (False, St.Failure);
         end if;
         return (True, (St.Value.H - Hv) / Long_Float'Max (abs Hv, 126.0));
      end F;
      package Sol is new Solver (F);
      Scanned : Scan_Result;
      Root : Brent_Result;
      St : W.Core.Values.State_Result;
   begin
      if not Ch.Ok then
         return (False, Ch.Failure);
      end if;
      Cs := Check_Finite (S_Name'Access, S);
      if not Cs.Ok then
         return (False, Cs.Failure);
      end if;
      Scanned := Sol.Scan (Geometric (P_Min, P_Max, 48));
      if not Scanned.Ok then
         return (False, Scanned.Failure);
      end if;
      declare
         H_Text : constant Text := H_Name'Access;
      begin
         Root := One_Root (H_Text, Scanned.Found);
      end;
      if not Root.Ok then
         return (False, Root.Failure);
      end if;
      St := Isentrope (Root.X);
      if not St.Ok then
         return (False, St.Failure);
      end if;
      return Round (St.Value);
   end State_Hs;
end Ricemath_Steam.Generic_State_Pairs;
