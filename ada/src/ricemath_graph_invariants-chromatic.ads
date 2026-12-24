with Ricemath_Graph_Invariants.Charpoly;

--  Colouring counts by deletion and contraction. The recursion and the
--  checked 128-bit sums are not proved here, so SPARK_Mode is Off.

package Ricemath_Graph_Invariants.Chromatic
  with SPARK_Mode => Off
is
   type Colour_Count is range 0 .. 2**32 - 1;

   type Graph_Result is record
      Value : Graph;
      Fault : Error;
   end record;

   type Natural_Result is record
      Value : Natural := 0;
      Fault : Error;
   end record;

   --  P(G, k), unitless ascending i128 coefficients, monic of degree n.
   --  The graph with no vertex gives 1. Cost grows with the edge count.
   function Chromatic_Polynomial (G : Graph) return Int_Poly;

   --  The least k with P(G, k) > 0, in colours; no vertex gives 0.
   function Chromatic_Number (G : Graph) return Natural;

   --  Vertices are the edges of G in order (u < v, u first); two are
   --  adjacent when they share an end. Invalid_Input names g when G has
   --  more than 32 edges.
   function Line_Graph (G : Graph) return Graph_Result;

   --  Chromatic number of the line graph, in colours. Invalid_Input
   --  names g above 32 edges.
   function Chromatic_Index (G : Graph) return Natural_Result;

   --  |P(G, -1)|, unitless acyclic orientations. No_Value: overflow.
   function Acyclic_Orientation_Count
     (G : Graph) return Charpoly.Count_Result;

   --  P(G, K), unitless proper colourings with K colours.
   --  No_Value: overflow, or a negative value.
   function Proper_Colouring_Count
     (G : Graph; K : Colour_Count) return Charpoly.Count_Result;
end Ricemath_Graph_Invariants.Chromatic;
