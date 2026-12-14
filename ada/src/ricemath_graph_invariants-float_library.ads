with Ricemath_Graph_Invariants.Generic_Library;

--  The instance for Float. Float arithmetic is not proved.
package Ricemath_Graph_Invariants.Float_Library
  with SPARK_Mode => Off
is new Ricemath_Graph_Invariants.Generic_Library (Real => Float);
