--  The float part of the library, generic over the real type.
--  Float arithmetic is not proved, so SPARK_Mode is Off.
generic
   type Real is digits <>;
package Ricemath_Graph_Invariants.Generic_Library
  with SPARK_Mode => Off
is

   --  A constant that Rust builds from an f64 is built from a Long_Float.
   function From_F64 (C64 : Long_Float) return Real
   is (Real (C64));

   Max_Vertices_Real : constant Real := Real (Max_Vertices);

   Digits_Of_Real : constant Positive := Real'Digits;

end Ricemath_Graph_Invariants.Generic_Library;
