with Ricemath_Graph_Invariants.Charpoly;

--  Shared u128 arithmetic. Integer callers of either real instance use it.

package Ricemath_Graph_Invariants.Exact
  with SPARK_Mode => On
is
   subtype Count is Charpoly.Count;
   subtype Result is Charpoly.Count_Result;
   --  N, a unitless exact value; no errors.
   function Value (N : Count) return Result
   is (N, (Kind => Ok));
   --  A+B, unitless; No_Value on overflow. Preserve the first failure.
   function Add (A, B : Result) return Result;
   --  A-B, unitless; No_Value on underflow. Preserve the first failure.
   function Subtract (A, B : Result) return Result;
   --  A*B, unitless; No_Value on overflow. Preserve the first failure.
   function Multiply (A, B : Result) return Result;
   --  Base**Exponent, unitless; No_Value on overflow. Zero**0 is 1.
   function Power (Base : Count; Exponent : Natural) return Result;
   --  C(N,K), unitless; checked multiply then divide, as in Rust.
   --  No_Value on intermediate overflow; K must not exceed N.
   function Choose (N, K : Natural) return Result
   with Pre => K <= N;
end Ricemath_Graph_Invariants.Exact;
