with Ricemath_Graph_Invariants;       use Ricemath_Graph_Invariants;
with Ricemath_Graph_Invariants.Charpoly;
with Ricemath_Graph_Invariants.Trees;
with Ada.Strings;                     use Ada.Strings;
with Ada.Strings.Fixed;               use Ada.Strings.Fixed;

package body Doc_Example is

   LF : constant Character := ASCII.LF;

   function Path (N : Positive) return Graph;
   --  The path graph: vertex V is joined to vertex V + 1.
   function Path (N : Positive) return Graph is
      G : Graph;
   begin
      G.Vertex_Count := N;
      for V in 0 .. N - 2 loop
         G.Rows (V) := G.Rows (V) or Row (2**(V + 1));
         G.Rows (V + 1) := G.Rows (V + 1) or Row (2**V);
      end loop;
      return G;
   end Path;

   function Complete (N : Positive) return Graph;
   --  The complete graph: each vertex is joined to all the others.
   function Complete (N : Positive) return Graph is
      G : Graph;
   begin
      G.Vertex_Count := N;
      for V in 0 .. N - 1 loop
         G.Rows (V) :=
           (if N = 32 then Row'Last else Row (2**N - 1)) and not Row (2**V);
      end loop;
      return G;
   end Complete;

   function Output return String is
      P    : constant Charpoly.Polynomial_Result :=
        Charpoly.Characteristic_Polynomial (Path (4));
      Text : String (1 .. 400);
      Last : Natural := 0;

      procedure Put (S : String);
      procedure Put (S : String) is
      begin
         Text (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Put;
   begin
      if P.Fault.Kind /= Ok then
         return "characteristic_polynomial: " & Display (P.Fault) & LF;
      end if;
      Put ("characteristic_polynomial:");
      for I in 0 .. P.Value.Len - 1 loop
         Put (" " & Trim (Coefficient'Image (P.Value.Coeffs (I)), Both));
      end loop;
      Put ("" & LF);
      declare
         T : constant Charpoly.Count_Result :=
           Trees.Spanning_Tree_Count (Complete (32));
      begin
         Put ("spanning_tree_count: " & Display (T.Fault) & LF);
      end;
      return Text (1 .. Last);
   end Output;

end Doc_Example;
