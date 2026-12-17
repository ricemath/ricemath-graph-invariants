with Ricemath_Graph_Invariants.Exact;

--  Exact counts have no Real parameter, as in Rust. SPARK_Mode is On.

package Ricemath_Graph_Invariants.Families
  with SPARK_Mode => On
is
   --  2**(n(n-1)/2), unitless graphs; n=0 gives 1.
   --  Invalid_Input names n above 16; No_Value reports u128 overflow.
   function Labeled_Graph_Count (N : Natural) return Exact.Result;
   --  g_n - sum C(n-1,k-1)c_k*g_(n-k), unitless connected graphs.
   --  n=0 gives 1. Invalid_Input names n above 16; No_Value: overflow.
   function Connected_Labeled_Graph_Count (N : Natural) return Exact.Result;
   --  n**(n-2), unitless trees; n=0,1 gives 1.
   --  Invalid_Input names n above 28; No_Value reports u128 overflow.
   function Labeled_Tree_Count (N : Natural) return Exact.Result;
end Ricemath_Graph_Invariants.Families;
