package body Ricemath_Graph_Invariants.Charpoly is
   use type Interfaces.Unsigned_32;
   subtype Vertex is Natural range 0 .. Max_Vertices - 1;
   type Matrix is array (Vertex, Vertex) of Coefficient;
   type Matrix_Kind is (Adjacency, Laplacian, Signless, Distance, Seidel);
   type Vector is array (Vertex) of Count;

   function Edge (G : Graph; I, J : Vertex) return Boolean is
     ((G.Rows (I) and 2**J) /= 0);

   function Add (A, B : Coefficient; Failed : in out Boolean)
     return Coefficient
   is
   begin
      if (B > 0 and then A > Coefficient'Last - B)
        or else (B < 0 and then A < Coefficient'First - B)
      then
         Failed := True;
         return 0;
      end if;
      return A + B;
   end Add;

   function Multiply (A, B : Coefficient; Failed : in out Boolean)
     return Coefficient
   is
   begin
      if A > 0 then
         if (B > 0 and then A > Coefficient'Last / B)
           or else (B < 0 and then B < Coefficient'First / A)
         then
            Failed := True;
            return 0;
         end if;
      elsif A < 0 then
         if (B > 0 and then A < Coefficient'First / B)
           or else (B < 0 and then A < Coefficient'Last / B)
         then
            Failed := True;
            return 0;
         end if;
      end if;
      return A * B;
   end Multiply;

   function Dot (A, B : Matrix; I, J : Vertex; N : Natural;
     Failed : in out Boolean) return Coefficient
   with Pre => N <= Max_Vertices
   is
      Sum, Term : Coefficient := 0;
   begin
      for T in 0 .. N - 1 loop
         Term := Multiply (A (I, T), B (T, J), Failed);
         if Failed then
            return 0;
         end if;
         Sum := Add (Sum, Term, Failed);
         if Failed then
            return 0;
         end if;
      end loop;
      return Sum;
   end Dot;

   procedure Distances (G : Graph; M : in out Matrix; Fault : out Error) is
      Seen, Front, Next : Row;
      Depth : Coefficient;
      All_Vertices : constant Row :=
        (if G.Vertex_Count = 32 then Row'Last else 2**G.Vertex_Count - 1);
   begin
      Fault := (Kind => Ok);
      for Source in 0 .. G.Vertex_Count - 1 loop
         Front := 2**Source;
         Seen := Front;
         Depth := 0;
         while Front /= 0 loop
            pragma Loop_Invariant (Depth in 0 .. 32);
            Next := 0;
            for V in Vertex loop
               if (Front and 2**V) /= 0 then
                  M (Source, V) := Depth;
                  Next := Next or G.Rows (V);
               end if;
            end loop;
            Front := Next and not Seen and All_Vertices;
            Seen := Seen or Front;
            Depth := Depth + 1;
         end loop;
         if Seen /= All_Vertices then
            Fault := No_Value_Error ("the graph is not connected");
            return;
         end if;
      end loop;
   end Distances;

   function Build (G : Graph; Kind : Matrix_Kind) return Matrix is
      M : Matrix := [others => [others => 0]];
      Degree : Coefficient;
   begin
      for I in 0 .. G.Vertex_Count - 1 loop
         Degree := 0;
         for J in 0 .. G.Vertex_Count - 1 loop
            Degree := Degree + Boolean'Pos (Edge (G, I, J));
         end loop;
         for J in 0 .. G.Vertex_Count - 1 loop
            if I = J then
               if Kind = Laplacian or else Kind = Signless then
                  M (I, J) := Degree;
               end if;
            elsif Kind = Seidel then
               M (I, J) := 1 - 2 * Boolean'Pos (Edge (G, I, J));
            elsif Kind = Laplacian then
               M (I, J) := -Boolean'Pos (Edge (G, I, J));
            else
               M (I, J) := Boolean'Pos (Edge (G, I, J));
            end if;
         end loop;
      end loop;
      return M;
   end Build;

   function Leverrier (M : Matrix; N : Natural) return Polynomial_Result
   with Pre => N <= Max_Vertices
   is
      P : Int_Poly;
      Mk, Prod : Matrix := [others => [others => 0]];
      Trace, Term, Q : Coefficient;
      Failed : Boolean := False;
   begin
      P.Len := N + 1;
      P.Coeffs (N) := 1;
      for K in 1 .. N loop
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               Prod (I, J) := Dot (M, Mk, I, J, N, Failed);
               if Failed then
                  return (Value => <>, Fault => Overflow);
               end if;
            end loop;
         end loop;
         Mk := Prod;
         for I in 0 .. N - 1 loop
            Mk (I, I) := Add (Prod (I, I), P.Coeffs (N + 1 - K), Failed);
            if Failed then
               return (Value => <>, Fault => Overflow);
            end if;
         end loop;
         Trace := 0;
         for I in 0 .. N - 1 loop
            Term := Dot (M, Mk, I, I, N, Failed);
            if Failed then
               return (Value => <>, Fault => Overflow);
            end if;
            Trace := Add (Trace, Term, Failed);
            if Failed then
               return (Value => <>, Fault => Overflow);
            end if;
         end loop;
         if Trace rem Coefficient (K) /= 0 then
            return (Value => <>, Fault => Overflow);
         end if;
         Q := Trace / Coefficient (K);
         if Q = Coefficient'First then
            return (Value => <>, Fault => Overflow);
         end if;
         P.Coeffs (N - K) := -Q;
      end loop;
      return (P, (Kind => Ok));
   end Leverrier;

   function Characteristic (G : Graph; Kind : Matrix_Kind)
     return Polynomial_Result
   is
      M : Matrix := Build (G, Kind);
      Fault : Error;
   begin
      if Kind = Distance then
         M := [others => [others => 0]];
         Distances (G, M, Fault);
         if Fault.Kind /= Ok then
            return (Value => <>, Fault => Fault);
         end if;
      end if;
      return Leverrier (M, G.Vertex_Count);
   end Characteristic;

   function Characteristic_Polynomial (G : Graph) return Polynomial_Result is
     (Characteristic (G, Adjacency));
   function Laplacian_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result is (Characteristic (G, Laplacian));
   function Signless_Laplacian_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result is (Characteristic (G, Signless));
   function Distance_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result is (Characteristic (G, Distance));
   function Seidel_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result is (Characteristic (G, Seidel));

   function Walk_Vector (G : Graph; K : Interfaces.Unsigned_32;
     Start : Vector; Failed : in out Boolean) return Vector
   with Pre => K <= 128
   is
      V : Vector := Start;
      Next : Vector;
   begin
      for Step in 1 .. K loop
         Next := [others => 0];
         for I in 0 .. G.Vertex_Count - 1 loop
            for J in Vertex loop
               if Edge (G, I, J) then
                  if Next (I) > Count'Last - V (J) then
                     Failed := True;
                     return Next;
                  end if;
                  Next (I) := Next (I) + V (J);
               end if;
            end loop;
         end loop;
         V := Next;
      end loop;
      return V;
   end Walk_Vector;

   function Walks (G : Graph; K : Interfaces.Unsigned_32;
     Closed : Boolean) return Count_Result
   is
      V, Start : Vector;
      Total : Count := 0;
      Failed : Boolean := False;
   begin
      if K > 128 then
         return (0, Invalid ("k", "walk length must be at most 128"));
      end if;
      if Closed then
         for Source in 0 .. G.Vertex_Count - 1 loop
            Start := [others => 0];
            Start (Source) := 1;
            V := Walk_Vector (G, K, Start, Failed);
            if Failed or else Total > Count'Last - V (Source) then
               return (0, Overflow);
            end if;
            Total := Total + V (Source);
         end loop;
      else
         V := Walk_Vector (G, K, [others => 1], Failed);
         if Failed then
            return (0, Overflow);
         end if;
         for I in 0 .. G.Vertex_Count - 1 loop
            if Total > Count'Last - V (I) then
               return (0, Overflow);
            end if;
            Total := Total + V (I);
         end loop;
      end if;
      return (Total, (Kind => Ok));
   end Walks;

   function Walk_Count (G : Graph; K : Interfaces.Unsigned_32)
     return Count_Result is (Walks (G, K, False));
   function Closed_Walk_Count (G : Graph; K : Interfaces.Unsigned_32)
     return Count_Result is (Walks (G, K, True));
end Ricemath_Graph_Invariants.Charpoly;
