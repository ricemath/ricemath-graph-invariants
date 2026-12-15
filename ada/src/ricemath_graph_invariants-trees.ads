with Ricemath_Graph_Invariants.Charpoly;

--  Exact modular arithmetic on 128-bit counts; it is not proved here,
--  so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Trees
  with SPARK_Mode => Off
is
   --  Spanning trees by the matrix-tree theorem: det of the Laplacian
   --  without row and column 0, found modulo three primes near 2**62 and
   --  joined by Garner's steps. Unit: trees. No vertex or not connected
   --  gives 0; one vertex gives 1. No_Value: the count is above 2**128-1.
   function Spanning_Tree_Count (G : Graph) return Charpoly.Count_Result;
end Ricemath_Graph_Invariants.Trees;
