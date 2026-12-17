with Ricemath_Graph_Invariants.Bits;

package body Ricemath_Graph_Invariants.Metric
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_64;
   use Bits;
   subtype U64 is Interfaces.Unsigned_64;

   Unreached : constant Natural := Natural'Last;
   type Dist_Array is array (0 .. Max_Vertices - 1) of Natural;
   type Weight_Kind is (Hyper, Degree, Gutman);

   function Distances (G : Graph; Source : Natural) return Dist_Array;

   function Distances (G : Graph; Source : Natural) return Dist_Array is
      Dist     : Dist_Array := [others => Unreached];
      Frontier : Row := Bit (Source);
      Seen     : Row := Frontier;
      Depth    : Natural := 0;
      Next     : Row;
      V        : Natural;
   begin
      while Frontier /= 0 loop
         Next := 0;
         while Frontier /= 0 loop
            V := Lowest (Frontier);
            Frontier := Frontier and (Frontier - 1);
            Dist (V) := Depth;
            Next := Next or G.Rows (V);
         end loop;
         Frontier := Next and not Seen;
         Seen := Seen or Frontier;
         Depth := Depth + 1;
      end loop;
      return Dist;
   end Distances;

   function Component_Count (G : Graph) return Natural is
      Remaining : Row := Vertex_Set (G);
      Count     : Natural := 0;
   begin
      while Remaining /= 0 loop
         declare
            Ds : constant Dist_Array := Distances (G, Lowest (Remaining));
         begin
            for V in 0 .. G.Vertex_Count - 1 loop
               if Ds (V) /= Unreached then
                  Remaining := Remaining and not Bit (V);
               end if;
            end loop;
         end;
         Count := Count + 1;
      end loop;
      return Count;
   end Component_Count;

   type Stats is record
      Minimum : Natural := 0;
      Maximum : Natural := 0;
      Sum     : U64 := 0;
      Fault   : Error;
   end record;

   function Distance_Stats (G : Graph) return Stats;

   function Distance_Stats (G : Graph) return Stats is
      S : Stats;
   begin
      if G.Vertex_Count = 0 then
         S.Fault := No_Value_Error ("the graph has no vertices");
         return S;
      end if;
      S.Minimum := Unreached;
      for Source in 0 .. G.Vertex_Count - 1 loop
         declare
            Ds  : constant Dist_Array := Distances (G, Source);
            Ecc : Natural := 0;
         begin
            for V in 0 .. G.Vertex_Count - 1 loop
               if Ds (V) = Unreached then
                  S.Fault := No_Value_Error ("the graph is not connected");
                  return S;
               end if;
               Ecc := Natural'Max (Ecc, Ds (V));
               if V > Source then
                  S.Sum := S.Sum + U64 (Ds (V));
               end if;
            end loop;
            S.Minimum := Natural'Min (S.Minimum, Ecc);
            S.Maximum := Natural'Max (S.Maximum, Ecc);
         end;
      end loop;
      return S;
   end Distance_Stats;

   function Diameter (G : Graph) return Size_Result is
      S : constant Stats := Distance_Stats (G);
   begin
      return (S.Maximum, S.Fault);
   end Diameter;

   function Radius (G : Graph) return Size_Result is
      S : constant Stats := Distance_Stats (G);
   begin
      return (S.Minimum, S.Fault);
   end Radius;

   function Wiener_Index (G : Graph) return Count_Result is
      S : constant Stats := Distance_Stats (G);
   begin
      return (S.Sum, S.Fault);
   end Wiener_Index;

   function Girth (G : Graph) return Size_Result is
      Shortest : Natural := Unreached;
   begin
      for U in 0 .. G.Vertex_Count - 1 loop
         for V in U + 1 .. G.Vertex_Count - 1 loop
            if (G.Rows (U) and Bit (V)) /= 0 then
               declare
                  H : Graph := G;
               begin
                  H.Rows (U) := H.Rows (U) and not Bit (V);
                  H.Rows (V) := H.Rows (V) and not Bit (U);
                  declare
                     D : constant Natural := Distances (H, U) (V);
                  begin
                     if D /= Unreached then
                        Shortest := Natural'Min (Shortest, D + 1);
                     end if;
                  end;
               end;
            end if;
         end loop;
      end loop;
      if Shortest = Unreached then
         return (0, No_Value_Error ("the graph has no cycle"));
      end if;
      return (Shortest, (Kind => Ok));
   end Girth;

   function Triangle_Count (G : Graph) return U64 is
      Total : U64 := 0;
   begin
      for U in 0 .. G.Vertex_Count - 1 loop
         for V in U + 1 .. G.Vertex_Count - 1 loop
            if (G.Rows (U) and Bit (V)) /= 0 then
               --  Common neighbours above V count each triangle once.
               declare
                  Above  : Row := 0;
                  Common : Row;
               begin
                  if V < 31 then
                     Above := not (Bit (V + 1) - 1);
                  end if;
                  Common := G.Rows (U) and G.Rows (V) and Above;
                  Total := Total + U64 (Count_Bits (Common));
               end;
            end if;
         end loop;
      end loop;
      return Total;
   end Triangle_Count;

   function Eccentricity (G : Graph; V : Natural) return Size_Result is
      Maximum : Natural := 0;
   begin
      if V >= G.Vertex_Count then
         return (0, Invalid ("v", "must be less than the graph order"));
      end if;
      declare
         Ds : constant Dist_Array := Distances (G, V);
      begin
         for W in 0 .. G.Vertex_Count - 1 loop
            Maximum := Natural'Max (Maximum, Ds (W));
         end loop;
      end;
      if Maximum = Unreached then
         return (0, No_Value_Error ("the graph is not connected"));
      end if;
      return (Maximum, (Kind => Ok));
   end Eccentricity;

   function Extremal (G : Graph; Minimum : Boolean) return Set_Result;

   function Extremal (G : Graph; Minimum : Boolean) return Set_Result is
      Base : Size_Result;
      Set  : Row := 0;
   begin
      if Minimum then
         Base := Radius (G);
      else
         Base := Diameter (G);
      end if;
      if Base.Fault.Kind /= Ok then
         return (0, Base.Fault);
      end if;
      for V in 0 .. G.Vertex_Count - 1 loop
         declare
            E : constant Size_Result := Eccentricity (G, V);
         begin
            if E.Fault.Kind /= Ok then
               return (0, E.Fault);
            elsif E.Value = Base.Value then
               Set := Set or Bit (V);
            end if;
         end;
      end loop;
      return (Set, (Kind => Ok));
   end Extremal;

   function Center (G : Graph) return Set_Result
   is (Extremal (G, True));

   function Periphery (G : Graph) return Set_Result
   is (Extremal (G, False));

   function Odd_Girth (G : Graph) return Size_Result is
      Best : Natural := Unreached;
   begin
      for S in 0 .. G.Vertex_Count - 1 loop
         declare
            Ds : constant Dist_Array := Distances (G, S);
         begin
            for U in 0 .. G.Vertex_Count - 1 loop
               for V in U + 1 .. G.Vertex_Count - 1 loop
                  if (G.Rows (U) and Bit (V)) /= 0
                    and then Ds (U) /= Unreached
                    and then Ds (U) = Ds (V)
                  then
                     Best := Natural'Min (Best, 2 * Ds (U) + 1);
                  end if;
               end loop;
            end loop;
         end;
      end loop;
      if Best = Unreached then
         return (0, No_Value_Error ("the graph has no odd cycle"));
      end if;
      return (Best, (Kind => Ok));
   end Odd_Girth;

   function Is_Bipartite (G : Graph) return Boolean
   is (Odd_Girth (G).Fault.Kind /= Ok);

   procedure Add (A : in out U64; B : U64; Fine : in out Boolean);
   function Mul (A, B : U64; Fine : in out Boolean) return U64;
   function Weighted (G : Graph; K : Weight_Kind) return Count_Result;

   --  Checked 64-bit add; Fine is set False on overflow.
   procedure Add (A : in out U64; B : U64; Fine : in out Boolean) is
   begin
      if A > U64'Last - B then
         Fine := False;
      else
         A := A + B;
      end if;
   end Add;

   --  Checked 64-bit multiply; Fine is set False on overflow.
   function Mul (A, B : U64; Fine : in out Boolean) return U64 is
   begin
      if A /= 0 and then B > U64'Last / A then
         Fine := False;
         return 0;
      end if;
      return A * B;
   end Mul;

   function Weighted (G : Graph; K : Weight_Kind) return Count_Result is
      Total : U64 := 0;
      Fine  : Boolean := True;
   begin
      if G.Vertex_Count = 0 then
         return (0, No_Value_Error ("the graph has no vertices"));
      end if;
      for U in 0 .. G.Vertex_Count - 1 loop
         declare
            Ds : constant Dist_Array := Distances (G, U);
         begin
            for V in 0 .. G.Vertex_Count - 1 loop
               if Ds (V) = Unreached then
                  return (0, No_Value_Error ("the graph is not connected"));
               end if;
               if V > U then
                  declare
                     D : constant U64 := U64 (Ds (V));
                     A : constant U64 := U64 (Count_Bits (G.Rows (U)));
                     B : constant U64 := U64 (Count_Bits (G.Rows (V)));
                     X : U64;
                  begin
                     if K = Hyper then
                        X := Mul (D, D, Fine);
                        Add (X, D, Fine);
                        X := X / 2;
                     elsif K = Degree then
                        X := A;
                        Add (X, B, Fine);
                        X := Mul (X, D, Fine);
                     else
                        X := Mul (Mul (A, B, Fine), D, Fine);
                     end if;
                     Add (Total, X, Fine);
                  end;
                  if not Fine then
                     return (0, Overflow);
                  end if;
               end if;
            end loop;
         end;
      end loop;
      return (Total, (Kind => Ok));
   end Weighted;

   function Hyper_Wiener_Index (G : Graph) return Count_Result
   is (Weighted (G, Hyper));

   function Degree_Distance (G : Graph) return Count_Result
   is (Weighted (G, Degree));

   function Gutman_Index (G : Graph) return Count_Result
   is (Weighted (G, Gutman));
end Ricemath_Graph_Invariants.Metric;
