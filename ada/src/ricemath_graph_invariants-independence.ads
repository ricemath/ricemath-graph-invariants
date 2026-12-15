with Ricemath_Graph_Invariants.Charpoly;

--  Recursion and checked 128-bit arithmetic are not proved here,
--  so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Independence
  with SPARK_Mode => Off
is
   type Size_Result is record
      Value : Natural := 0;
      Fault : Error;
   end record;

   --  sum_k i_k x^k, i_k the independent sets of k vertices; unitless.
   --  Empty graph gives 1. No errors.
   function Independence_Polynomial (G : Graph) return Int_Poly;
   --  The independence polynomial of the complement; unitless. No errors.
   function Clique_Polynomial (G : Graph) return Int_Poly;
   --  Degree of the independence polynomial, in vertices. No errors.
   function Independence_Number (G : Graph) return Natural;
   --  Degree of the clique polynomial, in vertices. No errors.
   function Clique_Number (G : Graph) return Natural;
   --  sum_k d_k x^k, d_k the dominating sets of k vertices; unitless.
   --  Invalid_Input names g above 24 vertices; No_Value reports overflow.
   function Domination_Polynomial
     (G : Graph) return Charpoly.Polynomial_Result;
   --  Least k with d_k > 0, in vertices. Errors as Domination_Polynomial.
   function Domination_Number (G : Graph) return Size_Result;
   --  Least size of an independent dominating set, in vertices. No errors.
   function Independent_Domination_Number (G : Graph) return Natural;
   --  n - independence number, in vertices. No errors.
   function Vertex_Cover_Number (G : Graph) return Natural;
end Ricemath_Graph_Invariants.Independence;
