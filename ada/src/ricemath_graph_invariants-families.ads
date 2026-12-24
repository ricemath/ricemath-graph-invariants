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
   --  n**(n-1), unitless rooted trees; n=0 gives 0, n=1 gives 1.
   --  Invalid_Input names n above 27; No_Value reports u128 overflow.
   function Labeled_Rooted_Tree_Count (N : Natural) return Exact.Result;
   --  Sum C(m-1,k-1) t_k f_(m-k), unitless forests; n=0 gives 1.
   --  Invalid_Input names n above 28; No_Value reports u128 overflow.
   function Labeled_Forest_Count (N : Natural) return Exact.Result;
   --  2**((n-1)(n-2)/2), unitless even graphs; n=0,1,2 gives 1.
   --  Invalid_Input names n above 17; No_Value reports u128 overflow.
   function Labeled_Even_Graph_Count (N : Natural) return Exact.Result;
   --  Sum C(n,k) 2**(k(n-k)), unitless two-coloured graphs; n=0 gives 1.
   --  Invalid_Input names n above 20; No_Value reports u128 overflow.
   function Labeled_Bicoloured_Graph_Count (N : Natural) return Exact.Result;
   --  Burnside over partitions, unitless graph shapes; n=0 gives 1.
   --  Invalid_Input names n above 16; No_Value reports u128 overflow.
   function Unlabeled_Graph_Count (N : Natural) return Exact.Result;
   --  Otter's formula, unitless tree shapes; n=0,1,2 gives 1.
   --  Invalid_Input names n above 84; No_Value reports u128 overflow.
   function Unlabeled_Tree_Count (N : Natural) return Exact.Result;
   --  Rooted tree recursion, unitless shapes; n=0 gives 0.
   --  Invalid_Input names n above 84; No_Value reports u128 overflow.
   function Unlabeled_Rooted_Tree_Count (N : Natural) return Exact.Result;
   --  Inverse Euler transform, unitless connected graph shapes; n=0 gives 1.
   --  Invalid_Input names n above 16; No_Value reports u128 overflow.
   function Unlabeled_Connected_Graph_Count
     (N : Natural) return Exact.Result;
   --  Euler transform of free trees, unitless forest shapes; n=0 gives 1.
   --  Invalid_Input names n above 84; No_Value reports u128 overflow.
   function Unlabeled_Forest_Count (N : Natural) return Exact.Result;
end Ricemath_Graph_Invariants.Families;
