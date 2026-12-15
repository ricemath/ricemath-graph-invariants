with Ricemath_Graph_Invariants.Charpoly;
with Ricemath_Graph_Invariants.Independence;

--  Recursion and checked 128-bit arithmetic are not proved here,
--  so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Matching
  with SPARK_Mode => Off
is
   type Pair is array (1 .. 2) of Natural;
   type Pair_Array is array (Natural range <>) of Pair;

   --  sum_k (-1)**k m_k x**(n-2k), m_k the k-edge matchings; unitless.
   --  Empty graph gives 1. No errors.
   function Matching_Polynomial (G : Graph) return Int_Poly;
   --  m_(n/2) for even n, else 0; unitless count. Empty gives 1. No errors.
   function Perfect_Matching_Count (G : Graph) return Charpoly.Count;
   --  Largest k with m_k > 0, in edges. No errors.
   function Matching_Number (G : Graph) return Natural;
   --  Writes a maximum matching as pairs U < V, returns its edges.
   --  Invalid_Input names out below n/2 pairs, before search or writes.
   --  Entries after Size.Value stay unchanged.
   procedure Maximum_Matching
     (G      : Graph;
      Output : in out Pair_Array;
      Size   : out Independence.Size_Result);
   --  Sum of |m_k|, a unitless count with the empty matching.
   --  Empty gives 1. No errors.
   function Hosoya_Index (G : Graph) return Charpoly.Count;
   --  n - matching number, in edges. No_Value for an isolated vertex.
   function Edge_Cover_Number (G : Graph) return Independence.Size_Result;
end Ricemath_Graph_Invariants.Matching;
