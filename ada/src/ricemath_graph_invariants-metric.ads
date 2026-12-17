with Interfaces;

--  Distance functions on bitset graphs. The checked 64-bit sums are not
--  proved here, so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Metric
  with SPARK_Mode => Off
is
   type Size_Result is record
      Value : Natural := 0;
      Fault : Error;
   end record;

   type Count_Result is record
      Value : Interfaces.Unsigned_64 := 0;
      Fault : Error;
   end record;

   type Set_Result is record
      Value : Row := 0;
      Fault : Error;
   end record;

   --  Connected components; unitless. No errors.
   function Component_Count (G : Graph) return Natural;
   --  Largest distance, in edges. No_Value: no vertex or not connected.
   function Diameter (G : Graph) return Size_Result;
   --  Smallest eccentricity, in edges. Errors as Diameter.
   function Radius (G : Graph) return Size_Result;
   --  Sum over pairs of the distance, in edges. Errors as Diameter;
   --  No_Value on overflow.
   function Wiener_Index (G : Graph) return Count_Result;
   --  Shortest cycle, in edges. No_Value: no cycle.
   function Girth (G : Graph) return Size_Result;
   --  Triangles; unitless. No errors.
   function Triangle_Count (G : Graph) return Interfaces.Unsigned_64;
   --  Largest distance from V, in edges. Invalid_Input names v when V is
   --  not below the order; No_Value: not connected.
   function Eccentricity (G : Graph; V : Natural) return Size_Result;
   --  Vertices of least eccentricity, as a bitset. Errors as Radius.
   function Center (G : Graph) return Set_Result;
   --  Vertices of greatest eccentricity, as a bitset. Errors as Diameter.
   function Periphery (G : Graph) return Set_Result;
   --  True when no odd cycle exists. No errors.
   function Is_Bipartite (G : Graph) return Boolean;
   --  Shortest odd cycle, in edges. No_Value: no odd cycle.
   function Odd_Girth (G : Graph) return Size_Result;
   --  Sum of (d*d + d) / 2 over pairs. Errors as Wiener_Index.
   function Hyper_Wiener_Index (G : Graph) return Count_Result;
   --  Sum of (deg u + deg v) d over pairs. Errors as Wiener_Index.
   function Degree_Distance (G : Graph) return Count_Result;
   --  Sum of deg u deg v d over pairs. Errors as Wiener_Index.
   function Gutman_Index (G : Graph) return Count_Result;
end Ricemath_Graph_Invariants.Metric;
