with Interfaces;
with Ricemath_Graph_Invariants.Generic_Library;

package body Ricemath_Graph_Invariants.Generic_Spectrum
  with SPARK_Mode => Off
is
   package Lib is new Ricemath_Graph_Invariants.Generic_Library (Real);

   Max_Sweeps : constant := 64;

   type Kind is (Adjacency, Laplacian, Signless, Normalized);
   type Square is
     array (0 .. Max_Vertices - 1, 0 .. Max_Vertices - 1) of Real;

   function Degree (G : Graph; V : Natural) return Natural;
   function Degree (G : Graph; V : Natural) return Natural is
      Count : Natural := 0;
   begin
      for U in 0 .. G.Vertex_Count - 1 loop
         if (G.Rows (V) and Row (2**U)) /= 0 then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Degree;

   function Real_Of (N : Natural) return Real
   is (Lib.From_U32 (Interfaces.Unsigned_32 (N)));

   function Matrix_Of (G : Graph; K : Kind) return Square;
   function Matrix_Of (G : Graph; K : Kind) return Square is
      A : Square := [others => [others => Lib.Zero]];
   begin
      for I in 0 .. G.Vertex_Count - 1 loop
         declare
            Di : constant Natural := Degree (G, I);
         begin
            for J in 0 .. G.Vertex_Count - 1 loop
               declare
                  Edge : constant Boolean :=
                    (G.Rows (I) and Row (2**J)) /= 0;
               begin
                  if I = J and then (K = Laplacian or else K = Signless) then
                     A (I, J) := Real_Of (Di);
                  elsif Edge and then (K = Adjacency or else K = Signless) then
                     A (I, J) := Lib.One;
                  elsif Edge and then K = Laplacian then
                     A (I, J) := -Lib.One;
                  elsif I = J and then K = Normalized and then Di > 0 then
                     A (I, J) := Lib.One;
                  elsif Edge and then K = Normalized then
                     A (I, J) :=
                       -(Lib.One / Lib.Sqrt (Real_Of (Di * Degree (G, J))));
                  end if;
               end;
            end loop;
         end;
      end loop;
      return A;
   end Matrix_Of;

   procedure Rotate (A : in out Square; N, P, Q : Natural);
   procedure Rotate (A : in out Square; N, P, Q : Natural) is
      Apq : constant Real := A (P, Q);
   begin
      if Lib.Absolute (Apq) <= Lib.Zero then
         return;
      end if;
      declare
         App   : constant Real := A (P, P);
         Aqq   : constant Real := A (Q, Q);
         Theta : constant Real := (Aqq - App) / (Apq + Apq);
         T     : Real;
         C, S  : Real;
      begin
         if Lib.Absolute (Theta) > Lib.One / Lib.Epsilon then
            T := Lib.Half / Theta;
         else
            T :=
              (if Theta >= Lib.Zero then Lib.One else -Lib.One)
              / (Lib.Absolute (Theta)
                 + Lib.Sqrt (Theta * Theta + Lib.One));
         end if;
         C := Lib.One / Lib.Sqrt (T * T + Lib.One);
         S := T * C;
         A (P, P) := App - T * Apq;
         A (Q, Q) := Aqq + T * Apq;
         A (P, Q) := Lib.Zero;
         A (Q, P) := Lib.Zero;
         for R in 0 .. N - 1 loop
            if R /= P and then R /= Q then
               declare
                  Arp : constant Real := A (R, P);
                  Arq : constant Real := A (R, Q);
                  X   : constant Real := C * Arp - S * Arq;
                  Y   : constant Real := S * Arp + C * Arq;
               begin
                  A (R, P) := X;
                  A (P, R) := X;
                  A (R, Q) := Y;
                  A (Q, R) := Y;
               end;
            end if;
         end loop;
      end;
   end Rotate;

   --  Stable insertion sort of the first N values.
   procedure Sort (V : in out Real_Array; N : Natural);
   procedure Sort (V : in out Real_Array; N : Natural) is
      J    : Integer;
      Item : Real;
   begin
      for I in 1 .. N - 1 loop
         J := I;
         while J > 0 and then V (J - 1) > V (J) loop
            Item := V (J - 1);
            V (J - 1) := V (J);
            V (J) := Item;
            J := J - 1;
         end loop;
      end loop;
   end Sort;

   function Spectrum_Of
     (G : Graph; K : Kind; Out_Length : Natural) return Spectrum_Result;
   function Spectrum_Of
     (G : Graph; K : Kind; Out_Length : Natural) return Spectrum_Result
   is
      N : constant Natural := G.Vertex_Count;
      A : Square;
   begin
      if Out_Length < N then
         return
           (Fault =>
              Invalid ("out", "must hold at least one value per vertex"),
            others => <>);
      end if;
      A := Matrix_Of (G, K);
      declare
         Norm2 : Real := Lib.Zero;
      begin
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               Norm2 := Norm2 + A (I, J) * A (I, J);
            end loop;
         end loop;
         declare
            Tol : constant Real := Lib.Epsilon * Lib.Epsilon * Norm2;
         begin
            for Sweep in 1 .. Max_Sweeps loop
               declare
                  Off    : Real := Lib.Zero;
                  Result : Spectrum_Result;
               begin
                  for P in 0 .. N - 1 loop
                     for Q in P + 1 .. N - 1 loop
                        Off := Off + A (P, Q) * A (P, Q);
                     end loop;
                  end loop;
                  if Off <= Tol then
                     Result.Count := N;
                     for I in 0 .. N - 1 loop
                        Result.Values (I) := A (I, I);
                     end loop;
                     Sort (Result.Values, N);
                     return Result;
                  end if;
                  for P in 0 .. N - 1 loop
                     for Q in P + 1 .. N - 1 loop
                        Rotate (A, N, P, Q);
                     end loop;
                  end loop;
               end;
            end loop;
         end;
      end;
      return
        (Fault => No_Value_Error ("the Jacobi method did not converge"),
         others => <>);
   end Spectrum_Of;

   function Adjacency_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result
   is (Spectrum_Of (G, Adjacency, Out_Length));
   function Laplacian_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result
   is (Spectrum_Of (G, Laplacian, Out_Length));
   function Signless_Laplacian_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result
   is (Spectrum_Of (G, Signless, Out_Length));
   function Normalized_Laplacian_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result
   is (Spectrum_Of (G, Normalized, Out_Length));
end Ricemath_Graph_Invariants.Generic_Spectrum;
