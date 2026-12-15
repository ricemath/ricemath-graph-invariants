with Ada.Numerics.Generic_Elementary_Functions;

--  Float arithmetic uses the Ada elementary functions, outside SPARK.

package body Ricemath_Graph_Invariants.Generic_Library
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function From_Usize (Value : Long_Long_Integer) return Real is
   begin
      return
        From_F64
          (Long_Float
             (Long_Long_Integer'Min
                (Value, Long_Long_Integer (Interfaces.Unsigned_32'Last))));
   end From_Usize;

   function Sqrt (Value : Real) return Real is
   begin
      return Math.Sqrt (Value);
   end Sqrt;
end Ricemath_Graph_Invariants.Generic_Library;
