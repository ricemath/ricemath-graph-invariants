with Ricemath_Graph_Invariants.Bits;

package body Ricemath_Graph_Invariants.Chromatic
  with SPARK_Mode => Off
is
   type Alive_Graph is record
      G     : Graph;
      Alive : Row;
   end record;

   type Class_Array is array (0 .. Max_Vertices - 1) of Row;

   function Evaluate
     (P : Int_Poly; X : Coefficient; Fault : out Boolean) return Coefficient;
   function Mul
     (A, B : Coefficient; Fault : in out Boolean) return Coefficient;
   function Plus
     (A, B : Coefficient; Fault : in out Boolean) return Coefficient;
   function Falling (N : Natural) return Int_Poly;
   function Delete_Edge (A : Alive_Graph; U, V : Natural) return Alive_Graph;
   function Contract_Edge (A : Alive_Graph; U, V : Natural) return Alive_Graph;
   function Is_Complete (A : Alive_Graph) return Boolean;
   pragma
     Annotate
       (GNATcheck, Exempt_On, "Recursive_Subprograms", "Edge count decreases");
   function Poly_Of (A : Alive_Graph) return Int_Poly;
   function Colourable
     (G : Graph; K : Natural; Classes : in out Class_Array; Used : Natural)
      return Boolean;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   function Mul
     (A, B : Coefficient; Fault : in out Boolean) return Coefficient is
   begin
      if A = 0 or else B = 0 then
         return 0;
      elsif B > 0 then
         if A > Coefficient'Last / B or else A < Coefficient'First / B then
            Fault := True;
            return 0;
         end if;
      elsif B = -1 then
         if A = Coefficient'First then
            Fault := True;
            return 0;
         end if;
      elsif A > Coefficient'First / B or else A < Coefficient'Last / B then
         Fault := True;
         return 0;
      end if;
      return A * B;
   end Mul;

   function Plus
     (A, B : Coefficient; Fault : in out Boolean) return Coefficient is
   begin
      if (B > 0 and then A > Coefficient'Last - B)
        or else (B < 0 and then A < Coefficient'First - B)
      then
         Fault := True;
         return 0;
      end if;
      return A + B;
   end Plus;

   --  Horner sum of P at X; Fault is set when a step leaves 128 bits.
   function Evaluate
     (P : Int_Poly; X : Coefficient; Fault : out Boolean) return Coefficient
   is
      Acc : Coefficient := 0;
      Bad : Boolean := False;
   begin
      for I in reverse 0 .. P.Len - 1 loop
         Acc := Mul (Acc, X, Bad);
         Acc := Plus (Acc, P.Coeffs (I), Bad);
      end loop;
      Fault := Bad;
      return (if Bad then 0 else Acc);
   end Evaluate;

   --  x (x-1) ... (x-n+1).
   function Falling (N : Natural) return Int_Poly is
      P : Int_Poly;
   begin
      P.Coeffs (0) := 1;
      for Step in 0 .. N - 1 loop
         for K in reverse 0 .. Step + 1 loop
            P.Coeffs (K) :=
              (if K > 0 then P.Coeffs (K - 1) else 0)
              - P.Coeffs (K) * Coefficient (Step);
         end loop;
      end loop;
      P.Len := N + 1;
      return P;
   end Falling;

   function Delete_Edge (A : Alive_Graph; U, V : Natural) return Alive_Graph
   is
      R : Alive_Graph := A;
   begin
      R.G.Rows (U) := R.G.Rows (U) and not Bits.Bit (V);
      R.G.Rows (V) := R.G.Rows (V) and not Bits.Bit (U);
      return R;
   end Delete_Edge;

   --  Merges V into U; the parallel edges join into one.
   function Contract_Edge (A : Alive_Graph; U, V : Natural) return Alive_Graph
   is
      R    : Alive_Graph := A;
      Next : constant Row := A.G.Rows (V) and not Bits.Bit (U);
   begin
      for W in 0 .. Max_Vertices - 1 loop
         R.G.Rows (W) := R.G.Rows (W) and not Bits.Bit (V);
      end loop;
      R.G.Rows (V) := 0;
      R.G.Rows (U) := (R.G.Rows (U) or Next) and not Bits.Bit (U);
      for W in 0 .. Max_Vertices - 1 loop
         if (Next and Bits.Bit (W)) /= 0 then
            R.G.Rows (W) := R.G.Rows (W) or Bits.Bit (U);
         end if;
      end loop;
      R.Alive := R.Alive and not Bits.Bit (V);
      return R;
   end Contract_Edge;

   function Is_Complete (A : Alive_Graph) return Boolean is
      N : constant Natural := Bits.Count_Bits (A.Alive);
   begin
      for V in 0 .. Max_Vertices - 1 loop
         if (A.Alive and Bits.Bit (V)) /= 0
           and then Bits.Count_Bits (A.G.Rows (V)) /= N - 1
         then
            return False;
         end if;
      end loop;
      return True;
   end Is_Complete;

   function Poly_Of (A : Alive_Graph) return Int_Poly is
      N : constant Natural := Bits.Count_Bits (A.Alive);
      U : Integer := -1;
   begin
      for V in 0 .. Max_Vertices - 1 loop
         if (A.Alive and Bits.Bit (V)) /= 0 and then A.G.Rows (V) /= 0 then
            U := V;
            exit;
         end if;
      end loop;
      if U < 0 then
         declare
            P : Int_Poly;
         begin
            P.Coeffs (N) := 1;
            P.Len := N + 1;
            return P;
         end;
      elsif Is_Complete (A) then
         return Falling (N);
      end if;
      declare
         V       : constant Natural := Bits.Lowest (A.G.Rows (U));
         Without : constant Int_Poly := Poly_Of (Delete_Edge (A, U, V));
         Merged  : constant Int_Poly := Poly_Of (Contract_Edge (A, U, V));
         P       : Int_Poly := Without;
      begin
         for I in 0 .. Merged.Len - 1 loop
            P.Coeffs (I) := P.Coeffs (I) - Merged.Coeffs (I);
         end loop;
         return P;
      end;
   end Poly_Of;

   function Chromatic_Polynomial (G : Graph) return Int_Poly
   is (Poly_Of ((G => G, Alive => Bits.Vertex_Set (G))));

   function Colourable
     (G : Graph; K : Natural; Classes : in out Class_Array; Used : Natural)
      return Boolean
   is
      Occupied : Row := 0;
      Best     : Integer := -1;
      Best_Key : Natural := 0;
   begin
      for C of Classes loop
         Occupied := Occupied or C;
      end loop;
      for V in 0 .. G.Vertex_Count - 1 loop
         if (Occupied and Bits.Bit (V)) = 0 then
            declare
               Seen : Natural := 0;
            begin
               for C of Classes loop
                  if (C and G.Rows (V)) /= 0 then
                     Seen := Seen + 1;
                  end if;
               end loop;
               if Best < 0
                 or else Seen * 64 + Bits.Count_Bits (G.Rows (V)) >= Best_Key
               then
                  Best := V;
                  Best_Key := Seen * 64 + Bits.Count_Bits (G.Rows (V));
               end if;
            end;
         end if;
      end loop;
      if Best < 0 then
         return True;
      end if;
      for C in 0 .. Natural'Min (K, Used + 1) - 1 loop
         if (Classes (C) and G.Rows (Best)) = 0 then
            Classes (C) := Classes (C) or Bits.Bit (Best);
            if Colourable (G, K, Classes, Natural'Max (Used, C + 1)) then
               return True;
            end if;
            Classes (C) := Classes (C) and not Bits.Bit (Best);
         end if;
      end loop;
      return False;
   end Colourable;

   function Chromatic_Number (G : Graph) return Natural is
   begin
      for K in 0 .. G.Vertex_Count loop
         declare
            Classes : Class_Array := [others => 0];
         begin
            if Colourable (G, K, Classes, 0) then
               return K;
            end if;
         end;
      end loop;
      return G.Vertex_Count;
   end Chromatic_Number;

   function Line_Graph (G : Graph) return Graph_Result is
      type Pair is record
         U, V : Natural;
      end record;
      type Pair_Array is array (0 .. 32) of Pair;
      List   : Pair_Array := [others => (0, 0)];
      Total  : Natural := 0;
      Result : Graph_Result := (Value => <>, Fault => (Kind => Ok));
   begin
      for U in 0 .. G.Vertex_Count - 1 loop
         for V in U + 1 .. G.Vertex_Count - 1 loop
            if (G.Rows (U) and Bits.Bit (V)) /= 0 then
               if Total = Max_Vertices then
                  Result.Fault :=
                    Invalid ("g", "the line graph exceeds MAX_VERTICES");
                  return Result;
               end if;
               List (Total) := (U, V);
               Total := Total + 1;
            end if;
         end loop;
      end loop;
      Result.Value.Vertex_Count := Total;
      for I in 0 .. Total - 1 loop
         for J in I + 1 .. Total - 1 loop
            if List (I).U = List (J).U
              or else List (I).U = List (J).V
              or else List (I).V = List (J).U
              or else List (I).V = List (J).V
            then
               Result.Value.Rows (I) := Result.Value.Rows (I) or Bits.Bit (J);
               Result.Value.Rows (J) := Result.Value.Rows (J) or Bits.Bit (I);
            end if;
         end loop;
      end loop;
      return Result;
   end Line_Graph;

   function Chromatic_Index (G : Graph) return Natural_Result is
      L : constant Graph_Result := Line_Graph (G);
   begin
      if L.Fault.Kind /= Ok then
         return (Value => 0, Fault => L.Fault);
      end if;
      return (Value => Chromatic_Number (L.Value), Fault => (Kind => Ok));
   end Chromatic_Index;

   function Acyclic_Orientation_Count
     (G : Graph) return Charpoly.Count_Result
   is
      Bad : Boolean;
      V   : constant Coefficient :=
        Evaluate (Chromatic_Polynomial (G), -1, Bad);
   begin
      if Bad or else V = Coefficient'First then
         return (Value => 0, Fault => Overflow);
      end if;
      return (Value => Charpoly.Count (abs V), Fault => (Kind => Ok));
   end Acyclic_Orientation_Count;

   function Proper_Colouring_Count
     (G : Graph; K : Colour_Count) return Charpoly.Count_Result
   is
      Bad : Boolean;
      V   : constant Coefficient :=
        Evaluate (Chromatic_Polynomial (G), Coefficient (K), Bad);
   begin
      if Bad or else V < 0 then
         return (Value => 0, Fault => Overflow);
      end if;
      return (Value => Charpoly.Count (V), Fault => (Kind => Ok));
   end Proper_Colouring_Count;
end Ricemath_Graph_Invariants.Chromatic;
