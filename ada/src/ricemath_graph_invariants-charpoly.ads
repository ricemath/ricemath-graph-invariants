with Interfaces;

--  Exact integer arithmetic only; no floating point operations.
--  Like Rust, these APIs have no Real parameter: Float and Long_Float
--  callers share the same exact i128/u128 results and error checks.

package Ricemath_Graph_Invariants.Charpoly
  with SPARK_Mode => On
is
   type Polynomial_Result is record
      Value : Int_Poly;
      Fault : Error;
   end record;
   type Count is mod 2**128;
   type Count_Result is record
      Value : Count := 0;
      Fault : Error;
   end record;

   --  det(xI-A), unitless ascending i128 coefficients. Empty gives 1.
   --  No_Value reports a checked Faddeev-LeVerrier intermediate overflow.
   function Characteristic_Polynomial (G : Graph) return Polynomial_Result;
   --  det(xI-(D-A)), unitless coefficients. No_Value reports overflow.
   function Laplacian_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result;
   --  det(xI-(D+A)), unitless coefficients. No_Value reports overflow.
   function Signless_Laplacian_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result;
   --  det(xI-M), M in edge distances. No_Value: disconnected or overflow.
   function Distance_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result;
   --  det(xI-(J-I-2A)), unitless coefficients. No_Value reports overflow.
   function Seidel_Characteristic_Polynomial
     (G : Graph) return Polynomial_Result;
   --  Sum of A**K, a unitless u128 count. K=0 gives the vertex count.
   --  Invalid_Input names k above 128 (checked first); No_Value: overflow.
   function Walk_Count
     (G : Graph; K : Interfaces.Unsigned_32) return Count_Result;
   --  Trace of A**K, a unitless u128 count. K=0 gives the vertex count.
   --  Invalid_Input names k above 128 (checked first); No_Value: overflow.
   function Closed_Walk_Count
     (G : Graph; K : Interfaces.Unsigned_32) return Count_Result;
end Ricemath_Graph_Invariants.Charpoly;
