with Ricemath_Graph_Invariants.Bits;

package body Ricemath_Graph_Invariants.Matching
  with SPARK_Mode => Off
is
   use Bits;
   use type Charpoly.Count;

   pragma
     Annotate
       (GNATcheck, Exempt_On, "Recursive_Subprograms", "Vertex set decreases");
   function Poly_Of (G : Graph; S : Row) return Int_Poly;
   function Perfect_Of (G : Graph; S : Row) return Charpoly.Count;
   function Nu_On (G : Graph; S : Row) return Natural;
   pragma Annotate (GNATcheck, Exempt_Off, "Recursive_Subprograms");

   function Poly_Of (G : Graph; S : Row) return Int_Poly is
      R : Int_Poly;
   begin
      if S = 0 then
         R.Coeffs (0) := 1;
         return R;
      end if;
      declare
         V    : constant Natural := Lowest (S);
         Rest : constant Row := S and not Bit (V);
         One  : constant Int_Poly := Poly_Of (G, Rest);
         Nbrs : Row := G.Rows (V) and Rest;
      begin
         for K in 0 .. Natural'Min (One.Len - 1, Max_Vertices - 1) loop
            R.Coeffs (K + 1) := One.Coeffs (K);
         end loop;
         R.Len := Natural'Min (One.Len + 1, Max_Vertices + 1);
         while Nbrs /= 0 loop
            declare
               U : constant Natural := Lowest (Nbrs);
               P : constant Int_Poly := Poly_Of (G, Rest and not Bit (U));
            begin
               Nbrs := Nbrs and not Bit (U);
               for K in 0 .. P.Len - 1 loop
                  R.Coeffs (K) := R.Coeffs (K) - P.Coeffs (K);
               end loop;
            end;
         end loop;
      end;
      return Trim (R);
   end Poly_Of;

   function Matching_Polynomial (G : Graph) return Int_Poly
   is (Poly_Of (G, Vertex_Set (G)));

   function Perfect_Of (G : Graph; S : Row) return Charpoly.Count is
      Total : Charpoly.Count := 0;
   begin
      if S = 0 then
         return 1;
      end if;
      declare
         V    : constant Natural := Lowest (S);
         Rest : constant Row := S and not Bit (V);
         Nbrs : Row := G.Rows (V) and Rest;
      begin
         while Nbrs /= 0 loop
            Total := Total + Perfect_Of (G, Rest and not Bit (Lowest (Nbrs)));
            Nbrs := Nbrs and not Bit (Lowest (Nbrs));
         end loop;
      end;
      return Total;
   end Perfect_Of;

   function Perfect_Matching_Count (G : Graph) return Charpoly.Count
   is (if G.Vertex_Count mod 2 /= 0
       then 0
       else Perfect_Of (G, Vertex_Set (G)));

   function Nu_On (G : Graph; S : Row) return Natural is
   begin
      if S = 0 then
         return 0;
      end if;
      declare
         V     : constant Natural := Lowest (S);
         Rest  : constant Row := S and not Bit (V);
         Bound : constant Natural := Count_Bits (S) / 2;
         Best  : Natural := 0;
         Nbrs  : Row := G.Rows (V) and Rest;
      begin
         while Nbrs /= 0 and then Best < Bound loop
            declare
               U : constant Natural := Lowest (Nbrs);
            begin
               Nbrs := Nbrs and not Bit (U);
               Best := Natural'Max (Best, 1 + Nu_On (G, Rest and not Bit (U)));
            end;
         end loop;
         if Best < Bound then
            Best := Natural'Max (Best, Nu_On (G, Rest));
         end if;
         return Best;
      end;
   end Nu_On;

   function Matching_Number (G : Graph) return Natural
   is (Nu_On (G, Vertex_Set (G)));

   procedure Maximum_Matching
     (G      : Graph;
      Output : in out Pair_Array;
      Size   : out Independence.Size_Result)
   is
      Set    : Row;
      Target : Natural;
      Count  : Natural := 0;
   begin
      if Output'Length < G.Vertex_Count / 2 then
         Size := (0, Invalid ("out", "must hold at least order / 2 pairs"));
         return;
      end if;
      Set := Vertex_Set (G);
      Target := Nu_On (G, Set);
      while Target > 0 loop
         declare
            V    : constant Natural := Lowest (Set);
            Rest : constant Row := Set and not Bit (V);
            Nbrs : Row := G.Rows (V) and Rest;
         begin
            if Nu_On (G, Rest) = Target then
               Set := Rest;
            else
               while Nbrs /= 0 loop
                  declare
                     U : constant Natural := Lowest (Nbrs);
                  begin
                     Nbrs := Nbrs and not Bit (U);
                     if 1 + Nu_On (G, Rest and not Bit (U)) = Target then
                        if Count < Output'Length then
                           Output (Output'First + Count) := [V, U];
                        end if;
                        Count := Count + 1;
                        Target := Target - 1;
                        Set := Rest and not Bit (U);
                        exit;
                     end if;
                  end;
               end loop;
            end if;
         end;
      end loop;
      Size := (Count, (Kind => Ok));
   end Maximum_Matching;

   function Hosoya_Index (G : Graph) return Charpoly.Count is
      P   : constant Int_Poly := Matching_Polynomial (G);
      Sum : Charpoly.Count := 0;
   begin
      for K in 0 .. P.Len - 1 loop
         Sum := Sum + Charpoly.Count (abs P.Coeffs (K));
      end loop;
      return Sum;
   end Hosoya_Index;

   function Edge_Cover_Number (G : Graph) return Independence.Size_Result is
   begin
      for V in 0 .. G.Vertex_Count - 1 loop
         if G.Rows (V) = 0 then
            return
              (0,
               No_Value_Error
                 ("a graph with an isolated vertex has no edge cover"));
         end if;
      end loop;
      return (G.Vertex_Count - Matching_Number (G), (Kind => Ok));
   end Edge_Cover_Number;
end Ricemath_Graph_Invariants.Matching;
