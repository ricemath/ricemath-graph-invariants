with Ricemath_Graph_Invariants.Charpoly;

--  Shared u128 arithmetic. Integer callers of either real instance use it.

package Ricemath_Graph_Invariants.Exact
  with SPARK_Mode => On
is
   subtype Count is Charpoly.Count;
   subtype Result is Charpoly.Count_Result;
   function Value (N : Count) return Result
   is (N, (Kind => Ok));
   --  Unitless checked operations. No_Value preserves the first failure.
   function Add (A, B : Result) return Result;
   function Subtract (A, B : Result) return Result;
   function Multiply (A, B : Result) return Result;
   function Power (Base : Count; Exponent : Natural) return Result;
   --  C(N,K), using checked multiply then divide, as in Rust.
   function Choose (N, K : Natural) return Result
   with Pre => K <= N;
end Ricemath_Graph_Invariants.Exact;
