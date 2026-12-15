with Interfaces;

--  The float part of the library, generic over the real type.
--  Float arithmetic is not proved, so SPARK_Mode is Off.

generic
   type Real is digits <>;
package Ricemath_Graph_Invariants.Generic_Library with SPARK_Mode => Off is

   --  A constant that Rust builds from an f64 is built from a Long_Float.
   function From_F64 (C64 : Long_Float) return Real
   is (Real (C64));

   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Half            : constant Real := 0.5;
   Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   function From_U32 (Value : Interfaces.Unsigned_32) return Real
   is (From_F64 (Long_Float (Value)));
   function From_Usize (Value : Long_Long_Integer) return Real
   with Pre => Value >= 0;
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   function Absolute (Value : Real) return Real
   is (abs Value);
   function Sqrt (Value : Real) return Real;
   function Is_Finite (Value : Real) return Boolean
   is (Value >= -Real'Last and then Value <= Real'Last);

   Max_Vertices_Real : constant Real := Real (Max_Vertices);

end Ricemath_Graph_Invariants.Generic_Library;
