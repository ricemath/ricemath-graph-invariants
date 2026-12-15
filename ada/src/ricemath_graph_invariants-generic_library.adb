with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

--  Float arithmetic uses the Ada elementary functions, outside SPARK.

package body Ricemath_Graph_Invariants.Generic_Library
  with SPARK_Mode => Off
is
   function Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function From_Usize (Value : Interfaces.Unsigned_64) return Real is
   begin
      return
        From_F64
          (Long_Float
             (Interfaces.Unsigned_64'Min
                (Value,
                 Interfaces.Unsigned_64 (Interfaces.Unsigned_32'Last))));
   end From_Usize;

   function Sqrt (Value : Real) return Real is
   begin
      --  Ada raises on negative inputs. Rust returns a quiet NaN.
      if Value < 0.0 then
         return From_F64 (Bits (16#7FF8_0000_0000_0000#));
      end if;
      --  The elementary function has a nonnegative-result postcondition.
      if not Is_Finite (Value) then
         return Value;
      end if;
      return Math.Sqrt (Value);
   end Sqrt;
end Ricemath_Graph_Invariants.Generic_Library;
