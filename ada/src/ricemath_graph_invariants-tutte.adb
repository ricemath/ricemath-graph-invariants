with Ricemath_Graph_Invariants.Bits;
with Ricemath_Graph_Invariants.Metric;

package body Ricemath_Graph_Invariants.Tutte
  with SPARK_Mode => Off
is
   Max_Count : constant Coefficient := 2**64 - 1;

   type Edge is record
      U, V : Natural range 0 .. Max_Vertices - 1 := 0;
   end record;
   type Edge_Array is array (0 .. Max_Tutte_Edges - 1) of Edge;

   --  Undirected multigraph; loops and parallel edges allowed.
   type Multi is record
      Edges : Edge_Array;
      Len   : Natural range 0 .. Max_Tutte_Edges := 0;
   end record;

   Zero_Poly : constant Tutte_Poly := (Coeffs => [others => [others => 0]]);

   function Without (G : Multi; Idx : Natural) return Multi;
   function Contract_At (G : Multi; Idx : Natural) return Multi;
   function Is_Bridge (G : Multi; Idx : Natural) return Boolean;
   function Find_Bridge (G : Multi) return Integer;
   procedure Strip_Loops (G : in out Multi; Loops : in out Natural);
   procedure Reduce (G : in out Multi; Bridges, Loops : out Natural);
   procedure Add
     (P     : in out Tutte_Poly;
      I, J  : Natural;
      C     : Coefficient;
      Fault : in out Error);
   function Combine
     (A, B : Tutte_Poly; Dx, Dy : Natural; Fault : in out Error)
      return Tutte_Poly;
   pragma
     Annotate
       (GNATcheck, Exempt_On, "Recursive_Subprograms", "Edge count decreases");
   function Deletion_Contraction
     (G_In : Multi; Fault : in out Error) return Tutte_Poly;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   function Without (G : Multi; Idx : Natural) return Multi is
      Result : Multi := G;
      Last   : constant Natural := G.Len - 1;
   begin
      if Idx < Last then
         Result.Edges (Idx) := Result.Edges (Last);
      end if;
      Result.Len := Last;
      return Result;
   end Without;

   --  Drops edge Idx and renames its second end to its first end.
   function Contract_At (G : Multi; Idx : Natural) return Multi is
      Keep   : constant Natural := G.Edges (Idx).U;
      Gone   : constant Natural := G.Edges (Idx).V;
      Result : Multi := Without (G, Idx);
   begin
      for I in 0 .. Result.Len - 1 loop
         if Result.Edges (I).U = Gone then
            Result.Edges (I).U := Keep;
         end if;
         if Result.Edges (I).V = Gone then
            Result.Edges (I).V := Keep;
         end if;
      end loop;
      return Result;
   end Contract_At;

   --  True when removing this one copy of the edge separates its ends.
   function Is_Bridge (G : Multi; Idx : Natural) return Boolean is
      type Stack_Array is array (0 .. Max_Vertices - 1) of Natural;
      U     : constant Natural := G.Edges (Idx).U;
      V     : constant Natural := G.Edges (Idx).V;
      Seen  : Row := Bits.Bit (U);
      Stack : Stack_Array := [others => 0];
      Sp    : Natural := 1;
   begin
      if U = V then
         return False;
      end if;
      Stack (0) := U;
      while Sp > 0 loop
         Sp := Sp - 1;
         declare
            X : constant Natural := Stack (Sp);
         begin
            for I in 0 .. G.Len - 1 loop
               if I /= Idx and then G.Edges (I).U /= G.Edges (I).V then
                  declare
                     A : constant Natural := G.Edges (I).U;
                     B : constant Natural := G.Edges (I).V;
                     Y : constant Natural :=
                       (if A = X then B elsif B = X then A else X);
                  begin
                     if Y /= X and then (Seen and Bits.Bit (Y)) = 0 then
                        Seen := Seen or Bits.Bit (Y);
                        Stack (Sp) := Y;
                        Sp := Sp + 1;
                     end if;
                  end;
               end if;
            end loop;
         end;
      end loop;
      return (Seen and Bits.Bit (V)) = 0;
   end Is_Bridge;

   function Find_Bridge (G : Multi) return Integer is
   begin
      for I in 0 .. G.Len - 1 loop
         if Is_Bridge (G, I) then
            return I;
         end if;
      end loop;
      return -1;
   end Find_Bridge;

   --  Deletes every loop; each one is a factor y.
   procedure Strip_Loops (G : in out Multi; Loops : in out Natural) is
      I : Natural := 0;
   begin
      while I < G.Len loop
         if G.Edges (I).U = G.Edges (I).V then
            G := Without (G, I);
            Loops := Loops + 1;
         else
            I := I + 1;
         end if;
      end loop;
   end Strip_Loops;

   --  Contracts every bridge and deletes every loop.
   procedure Reduce (G : in out Multi; Bridges, Loops : out Natural) is
      Found : Integer;
   begin
      Bridges := 0;
      Loops := 0;
      loop
         Strip_Loops (G, Loops);
         Found := Find_Bridge (G);
         exit when Found < 0;
         G := Contract_At (G, Found);
         Bridges := Bridges + 1;
      end loop;
   end Reduce;

   procedure Add
     (P     : in out Tutte_Poly;
      I, J  : Natural;
      C     : Coefficient;
      Fault : in out Error) is
   begin
      if Fault.Kind /= Ok then
         return;
      end if;
      if I > Max_Tutte_Edges
        or else J > Max_Tutte_Edges
        or else P.Coeffs (I, J) > Max_Count - C
      then
         Fault := Overflow;
         return;
      end if;
      P.Coeffs (I, J) := P.Coeffs (I, J) + C;
   end Add;

   --  A + B, each multiplied by x^Dx y^Dy (a shift of the exponents).
   function Combine
     (A, B : Tutte_Poly; Dx, Dy : Natural; Fault : in out Error)
      return Tutte_Poly
   is
      Result : Tutte_Poly := Zero_Poly;
   begin
      for I in 0 .. Max_Tutte_Edges loop
         for J in 0 .. Max_Tutte_Edges loop
            if A.Coeffs (I, J) /= 0 then
               Add (Result, I + Dx, J + Dy, A.Coeffs (I, J), Fault);
            end if;
         end loop;
      end loop;
      for I in 0 .. Max_Tutte_Edges loop
         for J in 0 .. Max_Tutte_Edges loop
            if B.Coeffs (I, J) /= 0 then
               Add (Result, I + Dx, J + Dy, B.Coeffs (I, J), Fault);
            end if;
         end loop;
      end loop;
      return Result;
   end Combine;

   pragma
     Annotate
       (GNATcheck, Exempt_On, "Recursive_Subprograms", "Edge count decreases");
   function Deletion_Contraction
     (G_In : Multi; Fault : in out Error) return Tutte_Poly
   is
      G              : Multi := G_In;
      Bridges, Loops : Natural;
   begin
      Reduce (G, Bridges, Loops);
      if G.Len = 0 then
         declare
            T : Tutte_Poly := Zero_Poly;
         begin
            Add (T, Bridges, Loops, 1, Fault);
            return T;
         end;
      end if;
      declare
         Deleted    : constant Tutte_Poly :=
           Deletion_Contraction (Without (G, 0), Fault);
         Contracted : constant Tutte_Poly :=
           (if Fault.Kind = Ok
            then Deletion_Contraction (Contract_At (G, 0), Fault)
            else Zero_Poly);
      begin
         if Fault.Kind /= Ok then
            return Zero_Poly;
         end if;
         return Combine (Deleted, Contracted, Bridges, Loops, Fault);
      end;
   end Deletion_Contraction;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   function Tutte_Polynomial (G : Graph) return Polynomial_Result is
      M     : Multi;
      Count : Natural := 0;
      Fault : Error := (Kind => Ok);
   begin
      for U in 0 .. G.Vertex_Count - 1 loop
         for V in U + 1 .. G.Vertex_Count - 1 loop
            if (G.Rows (U) and Bits.Bit (V)) /= 0 then
               Count := Count + 1;
               if Count <= Max_Tutte_Edges then
                  M.Edges (Count - 1) := (U => U, V => V);
               end if;
            end if;
         end loop;
      end loop;
      if Count > Max_Tutte_Edges then
         return
           (Value => Zero_Poly,
            Fault => Invalid ("g", "must have at most MAX_TUTTE_EDGES edges"));
      end if;
      M.Len := Count;
      declare
         P : constant Tutte_Poly := Deletion_Contraction (M, Fault);
      begin
         if Fault.Kind /= Ok then
            return (Value => Zero_Poly, Fault => Fault);
         end if;
         return (Value => P, Fault => (Kind => Ok));
      end;
   end Tutte_Polynomial;

   --  Adds Scale * x^Offset * (1-x)^Power with checked arithmetic.
   procedure Expand
     (Out_P         : in out Int_Poly;
      Offset, Power : Natural;
      Scale         : Coefficient;
      Fault         : in out Error);
   procedure Expand
     (Out_P         : in out Int_Poly;
      Offset, Power : Natural;
      Scale         : Coefficient;
      Fault         : in out Error)
   is
      Term : Coefficient := Scale;
   begin
      for K in 0 .. Power loop
         declare
            D : constant Natural := Offset + K;
         begin
            if D > Max_Vertices
              or else (Term > 0
                       and then Out_P.Coeffs (D) > Coefficient'Last - Term)
              or else (Term < 0
                       and then Out_P.Coeffs (D) < Coefficient'First - Term)
            then
               Fault := Overflow;
               return;
            end if;
            Out_P.Coeffs (D) := Out_P.Coeffs (D) + Term;
         end;
         if K < Power then
            declare
               Num : constant Coefficient := Coefficient (Power - K);
               Den : constant Coefficient := Coefficient (K + 1);
            begin
               if Term /= 0 and then abs Term > Coefficient'Last / Num then
                  Fault := Overflow;
                  return;
               end if;
               Term := (Term * (-Num)) / Den;
            end;
         end if;
      end loop;
   end Expand;

   function Reliability_Polynomial (G : Graph) return Reliability_Result is
      T     : constant Polynomial_Result := Tutte_Polynomial (G);
      Out_P : Int_Poly;
      Fault : Error := (Kind => Ok);
      N     : constant Natural := G.Vertex_Count;
      M     : Natural := 0;
   begin
      if T.Fault.Kind /= Ok then
         return (Value => Out_P, Fault => T.Fault);
      end if;
      if N <= 1 then
         Out_P.Coeffs (0) := 1;
         return (Value => Out_P, Fault => (Kind => Ok));
      end if;
      if Metric.Component_Count (G) = 1 then
         for U in 0 .. N - 1 loop
            for V in U + 1 .. N - 1 loop
               if (G.Rows (U) and Bits.Bit (V)) /= 0 then
                  M := M + 1;
               end if;
            end loop;
         end loop;
         declare
            Rank    : constant Natural := N - 1;
            Nullity : constant Natural := M - Rank;
         begin
            for J in 0 .. Nullity loop
               declare
                  Sum : Coefficient := 0;
               begin
                  for I in 0 .. Max_Tutte_Edges loop
                     Sum := Sum + T.Value.Coeffs (I, J);
                  end loop;
                  if Sum /= 0 then
                     Expand (Out_P, Rank, Nullity - J, Sum, Fault);
                  end if;
               end;
            end loop;
         end;
      end if;
      if Fault.Kind /= Ok then
         return (Value => (others => <>), Fault => Fault);
      end if;
      Out_P.Len := 1;
      for D in 0 .. Max_Vertices loop
         if Out_P.Coeffs (D) /= 0 then
            Out_P.Len := D + 1;
         end if;
      end loop;
      return (Value => Out_P, Fault => (Kind => Ok));
   end Reliability_Polynomial;

   function Flow_Polynomial (G : Graph) return Flow_Result is
      T     : constant Polynomial_Result := Tutte_Polynomial (G);
      Out_P : Int_Poly;
      Fault : Error := (Kind => Ok);
      M     : Natural := 0;
      Sign  : Coefficient := 1;
   begin
      if T.Fault.Kind /= Ok then
         return (Value => Out_P, Fault => T.Fault);
      end if;
      for U in 0 .. G.Vertex_Count - 1 loop
         for V in U + 1 .. G.Vertex_Count - 1 loop
            if (G.Rows (U) and Bits.Bit (V)) /= 0 then
               M := M + 1;
            end if;
         end loop;
      end loop;
      declare
         --  Nullity m - n + c is never negative for a simple graph.
         Nullity : constant Integer :=
           M + Metric.Component_Count (G) - G.Vertex_Count;
      begin
         if Nullity mod 2 /= 0 then
            Sign := -1;
         end if;
      end;
      --  T(0, 1 - x): each y^J of the x^0 row expands as (1 - x)^J.
      for J in 0 .. Max_Tutte_Edges loop
         declare
            Term : constant Coefficient := Sign * T.Value.Coeffs (0, J);
         begin
            if Term /= 0 then
               Expand (Out_P, 0, J, Term, Fault);
               if Fault.Kind /= Ok then
                  return (Value => (others => <>), Fault => Fault);
               end if;
            end if;
         end;
      end loop;
      Out_P.Len := 1;
      for D in 0 .. Max_Vertices loop
         if Out_P.Coeffs (D) /= 0 then
            Out_P.Len := D + 1;
         end if;
      end loop;
      return (Value => Out_P, Fault => (Kind => Ok));
   end Flow_Polynomial;
end Ricemath_Graph_Invariants.Tutte;
