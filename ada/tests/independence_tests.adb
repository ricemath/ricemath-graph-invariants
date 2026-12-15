with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Charpoly;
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
               Got :=
                 To_Unbounded_String (M.Perfect_Matching_Count (G)'Image);
            else
               Hit := False;
            end if;
            if Hit then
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
         Assert
           (M.Hosoya_Index (Path (N)) <= 2**N, "Hosoya index of a path");
      end loop;
      --  Given 24 and 25 vertices, then 25 names g and 24 succeeds.
      Big.Vertex_Count := 24;
      Assert (I.Domination_Polynomial (Big).Fault.Kind = R.Ok, "24 ok");
      Assert
        (I.Domination_Polynomial (Big).Value.Coeffs (24) = 1, "full set");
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
