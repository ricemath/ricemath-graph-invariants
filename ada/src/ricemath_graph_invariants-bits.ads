--  Vertex-set helpers shared by the independence and matching units.

package Ricemath_Graph_Invariants.Bits
  with SPARK_Mode => On
is
   --  The set of vertices 0 .. n-1 as a bitset.
   function Vertex_Set (G : Graph) return Row
   is (if G.Vertex_Count = 32 then Row'Last else 2**G.Vertex_Count - 1);
   --  The bitset holding vertex V only; V must be below 32.
   function Bit (V : Natural) return Row
   with Pre => V < Max_Vertices;
   --  The lowest vertex of a non-empty set.
   function Lowest (S : Row) return Natural
   with Pre => S /= 0, Post => Lowest'Result < Max_Vertices;
   --  The number of vertices in a set.
   function Count_Bits (S : Row) return Natural
   with Post => Count_Bits'Result <= Max_Vertices;
   --  The complement graph: the pairs that are not edges.
   function Complement (G : Graph) return Graph;
   --  The polynomial with Len cut to its highest non-zero term.
   function Trim (P : Int_Poly) return Int_Poly;
end Ricemath_Graph_Invariants.Bits;
