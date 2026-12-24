--  The spectra of a graph, generic over the real type. Cyclic Jacobi method;
--  each eigenvalue is within K eps max (1, max |lambda|) of the exact one.
--  Float arithmetic is not proved, so SPARK_Mode is Off.

generic
   type Real is digits <>;
package Ricemath_Graph_Invariants.Generic_Spectrum
  with SPARK_Mode => Off
is
   type Real_Array is array (0 .. Max_Vertices - 1) of Real;

   --  Count eigenvalues in Values (0 .. Count - 1), ascending.
   --  Invalid_Input names out_length below the vertex count.
   --  No_Value reports a Jacobi method that did not converge.
   type Spectrum_Result is record
      Count  : Natural range 0 .. Max_Vertices := 0;
      Values : Real_Array := [others => 0.0];
      Fault  : Error;
   end record;

   --  Eigenvalues of A (unitless). Out_Length is the room of the caller.
   function Adjacency_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result;
   --  Eigenvalues of D - A (unitless). The zeros count the components.
   function Laplacian_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result;
   --  Eigenvalues of D + A (unitless).
   function Signless_Laplacian_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result;
   --  Eigenvalues of I - D^(-1/2) A D^(-1/2) (unitless), in [0, 2].
   function Normalized_Laplacian_Spectrum
     (G : Graph; Out_Length : Natural) return Spectrum_Result;
end Ricemath_Graph_Invariants.Generic_Spectrum;
