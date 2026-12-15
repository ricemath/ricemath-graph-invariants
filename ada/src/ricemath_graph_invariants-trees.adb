with Interfaces; use Interfaces;
with Ricemath_Graph_Invariants.Bits;

package body Ricemath_Graph_Invariants.Trees
  with SPARK_Mode => Off
is
   use type Charpoly.Count;

   subtype Count is Charpoly.Count;

   type Residues is array (0 .. 2) of Unsigned_64;
   Primes : constant Residues :=
     [4_611_686_018_427_387_847,
      4_611_686_018_427_387_817,
      4_611_686_018_427_387_787];

   type Matrix_Row is array (0 .. Max_Vertices - 1) of Unsigned_64;
   type Matrix is array (0 .. Max_Vertices - 1) of Matrix_Row;

   function Mul_Mod (A, B, P : Unsigned_64) return Unsigned_64;
   function Pow_Mod (A, E, P : Unsigned_64) return Unsigned_64;
   procedure Fill (G : Graph; P : Unsigned_64; K : Natural; M : out Matrix);
   function Det_Mod (G : Graph; P : Unsigned_64) return Unsigned_64;

   --  a b mod p; the product is below 2**124.
   function Mul_Mod (A, B, P : Unsigned_64) return Unsigned_64
   is (Unsigned_64 ((Count (A) * Count (B)) mod Count (P)));

   function Pow_Mod (A, E, P : Unsigned_64) return Unsigned_64 is
      Base : Unsigned_64 := A;
      Exp  : Unsigned_64 := E;
      R    : Unsigned_64 := 1 mod P;
   begin
      while Exp > 0 loop
         if Exp mod 2 = 1 then
            R := Mul_Mod (R, Base, P);
         end if;
         Base := Mul_Mod (Base, Base, P);
         Exp := Exp / 2;
      end loop;
      return R;
   end Pow_Mod;

   --  1 / a mod p, by Fermat's little theorem.
   function Inv_Mod (A, P : Unsigned_64) return Unsigned_64
   is (Pow_Mod (A, P - 2, P));

   procedure Fill (G : Graph; P : Unsigned_64; K : Natural; M : out Matrix) is
   begin
      M := [others => [others => 0]];
      for I in 0 .. K - 1 loop
         for J in 0 .. K - 1 loop
            if I = J then
               M (I) (J) := Unsigned_64 (Bits.Count_Bits (G.Rows (I + 1)));
            elsif (G.Rows (I + 1) and Bits.Bit (J + 1)) /= 0 then
               M (I) (J) := P - 1;
            end if;
         end loop;
      end loop;
   end Fill;

   --  Determinant of the reduced Laplacian modulo the prime P.
   function Det_Mod (G : Graph; P : Unsigned_64) return Unsigned_64 is
      K   : constant Natural := Natural'Max (G.Vertex_Count, 1) - 1;
      M   : Matrix;
      Det : Unsigned_64 := 1;
   begin
      Fill (G, P, K, M);
      for C in 0 .. K - 1 loop
         declare
            R : Natural := C;
         begin
            while R < K and then M (R) (C) = 0 loop
               R := R + 1;
            end loop;
            if R = K then
               return 0;
            end if;
            if R /= C then
               declare
                  Tmp : constant Matrix_Row := M (R);
               begin
                  M (R) := M (C);
                  M (C) := Tmp;
               end;
               Det := (P - Det) mod P;
            end if;
         end;
         declare
            Pivot_Row : constant Matrix_Row := M (C);
            Pivot     : constant Unsigned_64 := Pivot_Row (C);
            Inv       : constant Unsigned_64 := Inv_Mod (Pivot, P);
         begin
            Det := Mul_Mod (Det, Pivot, P);
            for Row in C + 1 .. K - 1 loop
               declare
                  F : constant Unsigned_64 := Mul_Mod (M (Row) (C), Inv, P);
               begin
                  if F /= 0 then
                     for J in C .. K - 1 loop
                        M (Row) (J) :=
                          (M (Row) (J) + P - Mul_Mod (F, Pivot_Row (J), P))
                          mod P;
                     end loop;
                  end if;
               end;
            end loop;
         end;
      end loop;
      return Det;
   end Det_Mod;

   function Spanning_Tree_Count (G : Graph) return Charpoly.Count_Result is
   begin
      if G.Vertex_Count = 0 then
         return (Value => 0, Fault => (Kind => Ok));
      end if;
      declare
         P1      : constant Unsigned_64 := Primes (0);
         P2      : constant Unsigned_64 := Primes (1);
         P3      : constant Unsigned_64 := Primes (2);
         A1      : constant Unsigned_64 := Det_Mod (G, P1);
         A2      : constant Unsigned_64 := Det_Mod (G, P2);
         A3      : constant Unsigned_64 := Det_Mod (G, P3);
         --  Garner: x = a1 + p1 t2 + p1 p2 t3.
         T2      : constant Unsigned_64 :=
           Mul_Mod ((A2 + P2 - A1 mod P2) mod P2, Inv_Mod (P1 mod P2, P2), P2);
         X12     : constant Count := Count (A1) + Count (P1) * Count (T2);
         X12_Mod : constant Unsigned_64 := Unsigned_64 (X12 mod Count (P3));
         P12_Mod : constant Unsigned_64 := Mul_Mod (P1 mod P3, P2 mod P3, P3);
         T3      : constant Unsigned_64 :=
           Mul_Mod ((A3 + P3 - X12_Mod) mod P3, Inv_Mod (P12_Mod, P3), P3);
         P12     : constant Count := Count (P1) * Count (P2);
         T3C     : constant Count := Count (T3);
      begin
         if T3C /= 0 and then P12 > Count'Last / T3C then
            return (Value => 0, Fault => Overflow);
         end if;
         if P12 * T3C > Count'Last - X12 then
            return (Value => 0, Fault => Overflow);
         end if;
         return (Value => P12 * T3C + X12, Fault => (Kind => Ok));
      end;
   end Spanning_Tree_Count;
end Ricemath_Graph_Invariants.Trees;
