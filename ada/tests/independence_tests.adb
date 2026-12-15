with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Charpoly;
with Ricemath_Graph_Invariants.Bits;
with Ricemath_Graph_Invariants.Independence;
with Ricemath_Graph_Invariants.Matching;

package body Independence_Tests
  with SPARK_Mode => Off
is
   package R renames Ricemath_Graph_Invariants;
   package I renames R.Independence;
   package M renames R.Matching;
   use type R.Status_Kind;
   use type R.Coefficient;
   use type R.Charpoly.Count;
   use type R.Row;
   use type M.Pair;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Extended_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Families (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Identities (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Parse (Text : String) return R.Graph;
   function Image (P : R.Int_Poly) return String;
   function Path (N : Natural) return R.Graph;

   function Parse (Text : String) return R.Graph is
      Parts : constant Fixtures.Strings.Vector := Fixtures.Split (Text, ':');
      G     : R.Graph;
   begin
      if Text = "-" then
         return G;
      end if;
      G.Vertex_Count := Natural'Value (Parts.Element (1));
      if Parts.Element (2) /= "" and then Parts.Element (2) /= "-" then
         for Edge of Fixtures.Split (Parts.Element (2), ',') loop
            declare
               E : constant Fixtures.Strings.Vector :=
                 Fixtures.Split (Edge, '-');
               U : constant Natural := Natural'Value (E.Element (1));
               V : constant Natural := Natural'Value (E.Element (2));
            begin
               G.Rows (U) := G.Rows (U) or R.Row (2**V);
               G.Rows (V) := G.Rows (V) or R.Row (2**U);
            end;
         end loop;
      end if;
      return G;
   end Parse;

   function Image (P : R.Int_Poly) return String is
      S : Unbounded_String;
   begin
      for K in 0 .. P.Len - 1 loop
         Append
           (S,
            (if K > 0 then ";" else "")
            & Ada.Strings.Fixed.Trim
                (R.Coefficient'Image (P.Coeffs (K)), Ada.Strings.Both));
      end loop;
      return To_String (S);
   end Image;

   function Path (N : Natural) return R.Graph is
      G : R.Graph;
   begin
      G.Vertex_Count := N;
      for V in 0 .. N - 2 loop
         G.Rows (V) := G.Rows (V) or R.Row (2**(V + 1));
         G.Rows (V + 1) := G.Rows (V + 1) or R.Row (2**V);
      end loop;
      return G;
   end Path;

   procedure Coefficients (G : R.Graph);
   procedure Coefficients (G : R.Graph) is
      P     : constant R.Int_Poly := I.Independence_Polynomial (G);
      Q     : constant R.Int_Poly := I.Clique_Polynomial (G);
      Mu    : constant R.Int_Poly := M.Matching_Polynomial (G);
      N     : constant Natural := G.Vertex_Count;
      Edges : Natural := 0;
   begin
      for V in 0 .. N - 1 loop
         Edges := Edges + R.Bits.Count_Bits (G.Rows (V));
      end loop;
      Edges := Edges / 2;
      Assert (P.Coeffs (0) = 1 and then Q.Coeffs (0) = 1, "empty subset");
      Assert
        (P.Coeffs (1) = R.Coefficient (N)
         and then Q.Coeffs (1) = R.Coefficient (N),
         "singletons");
      Assert (Q.Coeffs (2) = R.Coefficient (Edges), "clique edges");
      Assert
        (P.Coeffs (2)
         = R.Coefficient (N)
           * R.Coefficient (N - 1)
           / 2
           - R.Coefficient (Edges),
         "independent pairs");
      Assert (Mu.Len = N + 1 and then Mu.Coeffs (N) = 1, "monic");
      if N >= 2 then
         Assert (Mu.Coeffs (N - 2) = -R.Coefficient (Edges), "edge term");
      end if;
      for K in 0 .. N loop
         if K mod 2 /= N mod 2 then
            Assert (Mu.Coeffs (K) = 0, "matching parity");
         end if;
         Assert
           (Q.Coeffs (K)
            = I.Independence_Polynomial (R.Bits.Complement (G)).Coeffs (K),
            "complement");
      end loop;
   end Coefficients;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Fixtures.Table :=
        Fixtures.Read ("tests/fixtures/exact.tsv");
      Seen : Natural := 0;
   begin
      --  Given exact fixture rows, when replayed, then every row is equal.
      for Row of Tab.Rows loop
         declare
            Fn   : constant String := Fixtures.Field (Tab, Row, "function");
            G    : constant R.Graph :=
              Parse (Fixtures.Field (Tab, Row, "graph"));
            Want : String := Fixtures.Field (Tab, Row, "o");
            Got  : Unbounded_String;
            Hit  : Boolean := True;
         begin
            for Ch of Want loop
               if Ch = ',' then
                  Ch := ';';
               end if;
            end loop;
            if Fn = "independence_polynomial" then
               Coefficients (G);
               Got :=
                 To_Unbounded_String (Image (I.Independence_Polynomial (G)));
            elsif Fn = "clique_polynomial" then
               Got := To_Unbounded_String (Image (I.Clique_Polynomial (G)));
            elsif Fn = "independence_number" then
               Got := To_Unbounded_String (I.Independence_Number (G)'Image);
            elsif Fn = "clique_number" then
               Got := To_Unbounded_String (I.Clique_Number (G)'Image);
            elsif Fn = "matching_polynomial" then
               Got := To_Unbounded_String (Image (M.Matching_Polynomial (G)));
            elsif Fn = "perfect_matching_count" then
               Got := To_Unbounded_String (M.Perfect_Matching_Count (G)'Image);
            else
               Hit := False;
            end if;
            if Hit then
               if Fixtures.Field (Tab, Row, "x") /= "-" then
                  declare
                     X : String := Fixtures.Field (Tab, Row, "x");
                  begin
                     for Ch of X loop
                        if Ch = ',' then
                           Ch := ';';
                        end if;
                     end loop;
                     Assert
                       (Fixtures.Exact_Equal
                          (Ada.Strings.Fixed.Trim
                             (To_String (Got), Ada.Strings.Both),
                           X),
                        Fn & " X");
                  end;
               end if;
               Seen := Seen + 1;
               Assert
                 (Fixtures.Field (Tab, Row, "error") = "-", "no error rows");
               Assert
                 (Ada.Strings.Fixed.Trim (To_String (Got), Ada.Strings.Both)
                  = Want,
                  Fn & " " & Fixtures.Field (Tab, Row, "case"));
            end if;
         end;
      end loop;
      Assert (Seen = 41 * 4 + 35 * 2, "all fixture rows of both modules");
   end Replay;

   function Load (File_Name : String) return Fixtures.Table;
   function Load (File_Name : String) return Fixtures.Table is
      F   : Ada.Text_IO.File_Type;
      Tab : Fixtures.Table;
   begin
      Tab.Columns :=
        Fixtures.Split
          ("function"
           & ASCII.HT
           & "case"
           & ASCII.HT
           & "graph"
           & ASCII.HT
           & "ints"
           & ASCII.HT
           & "error"
           & ASCII.HT
           & "o"
           & ASCII.HT
           & "x",
           ASCII.HT);
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, File_Name);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Tab.Rows.Append (Fixtures.Split (Line, ASCII.HT));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return Tab;
   end Load;

   procedure Verify
     (Tab   : Fixtures.Table;
      Row   : Fixtures.Strings.Vector;
      Got   : Unbounded_String;
      Fault : R.Error);
   procedure Verify
     (Tab   : Fixtures.Table;
      Row   : Fixtures.Strings.Vector;
      Got   : Unbounded_String;
      Fault : R.Error)
   is
      Fn : constant String := Fixtures.Field (Tab, Row, "function");
   begin
      declare
         function Evaluate
           (Unused : Fixtures.Strings.Vector) return Fixtures.Outcome;
         function Evaluate
           (Unused : Fixtures.Strings.Vector) return Fixtures.Outcome
         is
            pragma Unreferenced (Unused);
         begin
            return (Got, Fault);
         end Evaluate;
         Single : Fixtures.Table := Tab;
         Report : Fixtures.Report;
      begin
         Single.Rows.Clear;
         Single.Rows.Append (Row);
         Report := Fixtures.Replay (Single, Fn, Evaluate'Access);
         Assert
           (Report.Failed_Rows = 0,
            Fn & " " & Fixtures.Field (Tab, Row, "case"));
      end;
   end Verify;

   procedure Check_Row (Tab : Fixtures.Table; Row : Fixtures.Strings.Vector);
   procedure Check_Row (Tab : Fixtures.Table; Row : Fixtures.Strings.Vector) is
      Fn        : constant String := Fixtures.Field (Tab, Row, "function");
      G         : constant R.Graph :=
        Parse (Fixtures.Field (Tab, Row, "graph"));
      P         : R.Charpoly.Polynomial_Result;
      V         : I.Size_Result;
      Out_Pairs : M.Pair_Array (3 .. 18) := [others => [32, 32]];
      Used      : R.Row := 0;
      Got       : Unbounded_String;
      Fault     : R.Error;
   begin
      if Fn = "domination_polynomial" then
         P := I.Domination_Polynomial (G);
         Got := To_Unbounded_String (Image (P.Value));
         Fault := P.Fault;
      else
         if Fn = "domination_number" then
            V := I.Domination_Number (G);
         elsif Fn = "independent_domination_number" then
            V.Value := I.Independent_Domination_Number (G);
         elsif Fn = "vertex_cover_number" then
            V.Value := I.Vertex_Cover_Number (G);
         elsif Fn = "matching_number" then
            V.Value := M.Matching_Number (G);
         elsif Fn = "maximum_matching" then
            M.Maximum_Matching (G, Out_Pairs, V);
            Assert (V.Value = M.Matching_Number (G), "maximum size");
            for K in Out_Pairs'First .. Out_Pairs'First + V.Value - 1 loop
               declare
                  U : constant Natural := Out_Pairs (K) (1);
                  W : constant Natural := Out_Pairs (K) (2);
                  B : constant R.Row := 2**U or 2**W;
               begin
                  Assert
                    (U < W and then (G.Rows (U) and 2**W) /= 0,
                     "matching edge");
                  Assert ((Used and B) = 0, "disjoint endpoints");
                  Used := Used or B;
               end;
            end loop;
            for K in Out_Pairs'First + V.Value .. Out_Pairs'Last loop
               Assert (Out_Pairs (K) = [32, 32], "tail unchanged");
            end loop;
         elsif Fn = "edge_cover_number" then
            V := M.Edge_Cover_Number (G);
         else
            Assert (Fn = "hosoya_index", "known function");
            Got := To_Unbounded_String (M.Hosoya_Index (G)'Image);
         end if;
         Fault := V.Fault;
         if Fn /= "hosoya_index" then
            Got := To_Unbounded_String (V.Value'Image);
         end if;
      end if;
      Verify (Tab, Row, Got, Fault);
   end Check_Row;

   procedure Extended_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : Natural := 0;
      procedure Check (File_Name : String);
      procedure Check (File_Name : String) is
         Tab : Fixtures.Table := Load (File_Name);
      begin
         --  Exact integer APIs are shared by Float and Long_Float callers.
         --  No real input, rounding or float tolerance applies to these rows.
         for Row of Tab.Rows loop
            for Col in Fixtures.Column (Tab, "o") .. Fixtures.Column (Tab, "x")
            loop
               declare
                  Value : String := Row.Element (Col);
               begin
                  for Ch of Value loop
                     if Ch = ',' then
                        Ch := ';';
                     end if;
                  end loop;
                  Row.Replace_Element (Col, Value);
               end;
            end loop;
            Check_Row (Tab, Row);
            Rows := Rows + 1;
         end loop;
      end Check;
   begin
      Check ("tests/data/domination.tsv");
      Check ("tests/data/matching_more.tsv");
      Assert (Rows = 33 + 58, "extended fixture coverage");
   end Extended_Replay;

   procedure Families (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      G, C   : R.Graph;
      P, Q   : R.Int_Poly;
      Choose : R.Coefficient;
      A      : R.Coefficient := 0;
      B      : R.Coefficient := 1;
      Next   : R.Coefficient;
   begin
      --  Given complete and empty graphs, polynomial counts are binomial.
      for N in 0 .. 32 loop
         G := (Vertex_Count => N, Rows => [others => 0]);
         C := R.Bits.Complement (G);
         P := I.Independence_Polynomial (G);
         Q := I.Clique_Polynomial (C);
         Choose := 1;
         Assert
           (I.Independence_Number (G) = N and then I.Clique_Number (C) = N,
            "empty and complete");
         Assert
           (I.Independence_Number (C) = Natural'Min (1, N)
            and then I.Clique_Number (G) = Natural'Min (1, N),
            "linear");
         for K in 0 .. N loop
            Assert
              (P.Coeffs (K) = Choose and then Q.Coeffs (K) = Choose,
               "binomial coefficient");
            Choose := Choose * R.Coefficient (N - K) / R.Coefficient (K + 1);
         end loop;
      end loop;
      --  Given a path, I(P_n,1) = F(n+2) and mu equals its characteristic.
      for N in 0 .. 12 loop
         Next := A + B;
         A := B;
         B := Next;
         P := I.Independence_Polynomial (Path (N));
         Choose := 0;
         for K in 0 .. P.Len - 1 loop
            Choose := Choose + P.Coeffs (K);
         end loop;
         Assert (Choose = B, "path Fibonacci");
         P := M.Matching_Polynomial (Path (N));
         Q := R.Charpoly.Characteristic_Polynomial (Path (N)).Value;
         for K in 0 .. N loop
            Assert (P.Coeffs (K) = Q.Coeffs (K), "forest characteristic");
         end loop;
      end loop;
      --  Given K_n, all matchings obey the involution recurrence.
      A := 1;
      B := 1;
      for N in 2 .. 10 loop
         Next := B + R.Coefficient (N - 1) * A;
         A := B;
         B := Next;
         G := (Vertex_Count => N, Rows => [others => 0]);
         Assert
           (M.Hosoya_Index (R.Bits.Complement (G)) = R.Charpoly.Count (B),
            "involution count");
      end loop;
   end Families;

   procedure Boundaries (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Boundaries (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      G, C      : R.Graph;
      P         : R.Charpoly.Polynomial_Result;
      Out_Pairs : M.Pair_Array (7 .. 22) := [others => [32, 32]];
      Short     : M.Pair_Array (1 .. 1) := [others => [32, 32]];
      V         : I.Size_Result;
      Want      : R.Charpoly.Count := 1;
      A, B      : R.Charpoly.Count := 1;
      Next      : R.Charpoly.Count;
      Sum       : R.Coefficient;
   begin
      --  Given even complete graphs, perfect matchings are (n-1)!!.
      for K in 1 .. 5 loop
         G.Vertex_Count := 2 * K;
         Want := Want * R.Charpoly.Count (2 * K - 1);
         Assert
           (M.Perfect_Matching_Count (R.Bits.Complement (G)) = Want,
            "double factorial");
      end loop;
      for N in 0 .. 32 loop
         G := (Vertex_Count => N, Rows => [others => 0]);
         C := R.Bits.Complement (G);
         Assert (M.Matching_Number (C) = N / 2, "complete bound");
         if N mod 2 /= 0 then
            Assert (M.Perfect_Matching_Count (C) = 0, "odd order");
         end if;
         Assert
           (M.Perfect_Matching_Count (G) = (if N = 0 then 1 else 0),
            "empty perfect count");
      end loop;
      --  K_31 plus an isolate makes an unnecessary precheck search costly.
      G := C;
      G.Rows (31) := 0;
      for K in 0 .. 30 loop
         G.Rows (K) := G.Rows (K) and not R.Row (2**31);
      end loop;
      M.Maximum_Matching (G, Short, V);
      Assert
        (V.Fault.Kind = R.Invalid_Input
         and then R.Image (V.Fault.Name) = "out",
         "check before search");
      M.Maximum_Matching (C, Out_Pairs, V);
      Assert (V.Fault.Kind = R.Ok and then V.Value = 16, "complete 32");
      M.Maximum_Matching (Path (4), Short, V);
      Assert
        (V.Fault.Kind = R.Invalid_Input
         and then R.Image (V.Fault.Reason)
                  = "must hold at least order / 2 pairs"
         and then Short (1) = [32, 32],
         "short output unchanged");
      --  Given paths, Hosoya counts obey the Fibonacci recurrence.
      for N in 1 .. 12 loop
         Assert (M.Hosoya_Index (Path (N)) = B, "Hosoya Fibonacci");
         Next := A + B;
         A := B;
         B := Next;
         G := (Vertex_Count => N, Rows => [others => 0]);
         P := I.Domination_Polynomial (G);
         Assert
           (P.Fault.Kind = R.Ok and then P.Value.Coeffs (N) = 1,
            "isolates must be taken");
         Sum := 0;
         for K in 0 .. N loop
            Sum := Sum + P.Value.Coeffs (K);
         end loop;
         Assert
           (Sum = 1 and then I.Independent_Domination_Number (G) = N,
            "only full set dominates isolates");
      end loop;
   end Boundaries;

   procedure Identities (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big   : R.Graph;
      Out_2 : M.Pair_Array (1 .. 2);
      Out_1 : M.Pair_Array (1 .. 1);
      Size  : I.Size_Result;
   begin
      --  Given paths, when domination numbers are read, then they are
      --  ceil(n/3), and vertex cover plus independence number is n.
      for N in 1 .. 12 loop
         Assert
           (I.Domination_Number (Path (N)).Value = (N + 2) / 3,
            "path domination number");
         Assert
           (I.Vertex_Cover_Number (Path (N)) + I.Independence_Number (Path (N))
            = N,
            "cover plus independence");
         Assert
           (I.Independent_Domination_Number (Path (N))
            >= I.Domination_Number (Path (N)).Value,
            "independent domination is at least domination");
         Assert (M.Hosoya_Index (Path (N)) <= 2**N, "Hosoya index of a path");
      end loop;
      --  Given 24 and 25 vertices, then 25 names g and 24 succeeds.
      Big.Vertex_Count := 24;
      Assert (I.Domination_Polynomial (Big).Fault.Kind = R.Ok, "24 ok");
      Assert (I.Domination_Polynomial (Big).Value.Coeffs (24) = 1, "full set");
      Big.Vertex_Count := 25;
      Assert
        (I.Domination_Polynomial (Big).Fault.Kind = R.Invalid_Input
         and then R.Image (I.Domination_Polynomial (Big).Fault.Name) = "g",
         "25 vertices name g");
      --  Given a short output, then maximum_matching names out first.
      M.Maximum_Matching (Path (4), Out_1, Size);
      Assert
        (Size.Fault.Kind = R.Invalid_Input
         and then R.Image (Size.Fault.Name) = "out",
         "short output");
      M.Maximum_Matching (Path (4), Out_2, Size);
      Assert
        (Size.Value = 2
         and then Out_2 (1) = [0, 1]
         and then Out_2 (2) = [2, 3],
         "path of 4 has two edges");
      Assert
        (M.Edge_Cover_Number (Path (4)).Value = 2
         and then M.Edge_Cover_Number (Path (1)).Fault.Kind = R.No_Value
         and then M.Matching_Number (Path (5)) = 2,
         "edge cover and matching number");
   end Identities;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Extended_Replay'Access, "Given extended rows, exact O/X replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Boundaries'Access, "Given boundaries, counts and output checks");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Families'Access, "Given families, Rust polynomial identities");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "Given exact fixtures, independence and matching");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Identities'Access, "Given paths, identities and error rows");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada independence and matching");
   end Name;
end Independence_Tests;
