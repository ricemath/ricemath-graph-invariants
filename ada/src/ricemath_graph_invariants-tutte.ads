--  Recursion and checked 64-bit sums are not proved here,
--  so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Tutte
  with SPARK_Mode => Off
is
   type Polynomial_Result is record
      Value : Tutte_Poly;
      Fault : Error;
   end record;

   type Reliability_Result is record
      Value : Int_Poly;
      Fault : Error;
   end record;

   --  T(x, y) = sum t_ij x^i y^j; the t_ij are counts, 0 .. 2**64-1
   --  each. T = 1 for no edge. For an edge e: a loop gives y T(G-e);
   --  a bridge gives x T(G/e); else T(G-e) + T(G/e).
   --  Invalid_Input names g above 24 edges; No_Value: an exponent
   --  above 24 or a coefficient above 2**64-1.
   function Tutte_Polynomial (G : Graph) return Polynomial_Result;

   --  All-terminal reliability R(p) in the edge survival probability p, as
   --  ascending i128 coefficients (unitless): p^(n-1) (1-p)^(m-n+1)
   --  T(1, 1/(1-p)). A disconnected graph gives 0; n <= 1 gives 1.
   --  Invalid_Input names g above 24 edges; No_Value: overflow.
   function Reliability_Polynomial (G : Graph) return Reliability_Result;

   type Flow_Result is record
      Value : Int_Poly;
      Fault : Error;
   end record;

   --  Nowhere-zero flow polynomial F(x) = (-1)^(m-n+c) T(0, 1-x), as
   --  ascending i128 coefficients (unitless), where c is the component count.
   --  Invalid_Input names g above 24 edges; No_Value: overflow.
   function Flow_Polynomial (G : Graph) return Flow_Result;
end Ricemath_Graph_Invariants.Tutte;
