--  Recursion and checked 64-bit sums are not proved here,
--  so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Tutte
  with SPARK_Mode => Off
is
   type Polynomial_Result is record
      Value : Tutte_Poly;
      Fault : Error;
   end record;

   --  T(x, y) = sum t_ij x^i y^j; the t_ij are counts, 0 .. 2**64-1
   --  each. T = 1 for no edge. For an edge e: a loop gives y T(G-e);
   --  a bridge gives x T(G/e); else T(G-e) + T(G/e).
   --  Invalid_Input names g above 24 edges; No_Value: an exponent
   --  above 24 or a coefficient above 2**64-1.
   function Tutte_Polynomial (G : Graph) return Polynomial_Result;
end Ricemath_Graph_Invariants.Tutte;
