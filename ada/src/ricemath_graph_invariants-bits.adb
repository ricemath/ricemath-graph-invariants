package body Ricemath_Graph_Invariants.Bits
  with SPARK_Mode => On
is
   function Bit (V : Natural) return Row
   is (2**V);

   function Lowest (S : Row) return Natural is
   begin
      for V in 0 .. Max_Vertices - 1 loop
         if (S and Bit (V)) /= 0 then
            return V;
         end if;
      end loop;
      return 0;
   end Lowest;

   function Count_Bits (S : Row) return Natural is
      N : Natural := 0;
   begin
      for V in 0 .. Max_Vertices - 1 loop
         pragma Loop_Invariant (N <= V);
         if (S and Bit (V)) /= 0 then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count_Bits;

   function Complement (G : Graph) return Graph is
      R : Graph := (Vertex_Count => G.Vertex_Count, Rows => [others => 0]);
   begin
      for V in 0 .. G.Vertex_Count - 1 loop
         R.Rows (V) := Vertex_Set (G) and not G.Rows (V) and not Bit (V);
      end loop;
      return R;
   end Complement;

   function Trim (P : Int_Poly) return Int_Poly is
      R : Int_Poly := P;
   begin
      while R.Len > 1 and then R.Coeffs (R.Len - 1) = 0 loop
         pragma Loop_Variant (Decreases => R.Len);
         R.Len := R.Len - 1;
      end loop;
      return R;
   end Trim;
end Ricemath_Graph_Invariants.Bits;
