with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Charpoly;
with Ricemath_Graph_Invariants.Trees;
with Ricemath_Graph_Invariants.Tutte;

package body Trees_Tests
  with SPARK_Mode => Off
is
   package R renames Ricemath_Graph_Invariants;
   use type R.Status_Kind;
   use type R.Coefficient;
   use type R.Charpoly.Count;
   use type R.Row;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Small_Cases (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Tutte_Cases (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Parse (Text : String) return R.Graph;
   function Parse (Text : String) return R.Graph is
      Parts : constant Fixtures.Strings.Vector := Fixtures.Split (Text, ':');
      G     : R.Graph;
   begin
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

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   function Tutte_Image (P : R.Tutte_Poly) return String;
   function Tutte_Image (P : R.Tutte_Poly) return String is
      Dx, Dy : Natural := 0;
      S      : Unbounded_String;
   begin
      for I in 0 .. R.Max_Tutte_Edges loop
         for J in 0 .. R.Max_Tutte_Edges loop
            if P.Coeffs (I, J) /= 0 then
               Dx := Natural'Max (Dx, I);
               Dy := Natural'Max (Dy, J);
            end if;
         end loop;
      end loop;
      Append (S, Trim (Dx'Image) & ";" & Trim (Dy'Image));
      for I in 0 .. Dx loop
         for J in 0 .. Dy loop
            Append (S, ";" & Trim (R.Coefficient'Image (P.Coeffs (I, J))));
         end loop;
      end loop;
      return To_String (S);
   end Tutte_Image;

   function Path (N : Natural) return R.Graph;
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

   function Cycle (N : Natural) return R.Graph;
   function Cycle (N : Natural) return R.Graph is
      G : R.Graph := Path (N);
   begin
      G.Rows (0) := G.Rows (0) or R.Row (2**(N - 1));
      G.Rows (N - 1) := G.Rows (N - 1) or 1;
      return G;
   end Cycle;

   function Complete (N : Natural) return R.Graph;
   function Complete (N : Natural) return R.Graph is
      G : R.Graph;
   begin
      G.Vertex_Count := N;
      for V in 0 .. N - 1 loop
         G.Rows (V) :=
           (if N = 32 then R.Row'Last else R.Row (2**N - 1))
           and not R.Row (2**V);
      end loop;
      return G;
   end Complete;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      --  Given the exact fixture rows of both functions, when replayed,
      --  then values match and error rows match by kind and input name.
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "tests/fixtures/exact.tsv");
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
            Cols : constant Fixtures.Strings.Vector :=
              Fixtures.Split (Line, ASCII.HT);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then Natural (Cols.Length) >= 6
              and then Cols.Element (1)
                       in "spanning_tree_count" | "tutte_polynomial"
            then
               declare
                  Fn    : constant String := Cols.Element (1);
                  G     : constant R.Graph := Parse (Cols.Element (3));
                  Err   : constant String := Cols.Element (5);
                  Want  : constant String := Cols.Element (6);
                  Got   : Unbounded_String;
                  Fault : R.Error;
               begin
                  if Fn = "spanning_tree_count" then
                     declare
                        Res : constant R.Charpoly.Count_Result :=
                          R.Trees.Spanning_Tree_Count (G);
                     begin
                        Fault := Res.Fault;
                        Got := To_Unbounded_String (Trim (Res.Value'Image));
                     end;
                  else
                     declare
                        Res : constant R.Tutte.Polynomial_Result :=
                          R.Tutte.Tutte_Polynomial (G);
                     begin
                        Fault := Res.Fault;
                        Got := To_Unbounded_String (Tutte_Image (Res.Value));
                     end;
                  end if;
                  Seen := Seen + 1;
                  if Err = "-" then
                     Assert (Fault.Kind = R.Ok, Fn & " " & Cols.Element (2));
                     Assert
                       (To_String (Got) = Want, Fn & " " & Cols.Element (2));
                  elsif Err = "NoValue" then
                     Assert (Fault.Kind = R.No_Value, Fn & " no value");
                  else
                     Assert (Fault.Kind = R.Invalid_Input, Fn & " invalid");
                     Assert
                       (Err = "InvalidInput:" & R.Image (Fault.Name),
                        Fn & " input name");
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Seen > 80, "all fixture rows of both functions");
   end Replay;

   procedure Small_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Empty : R.Graph;
      One   : R.Graph;
      Two   : R.Graph;
   begin
      --  Given small graphs, when counted, then Cayley and cycle counts hold.
      One.Vertex_Count := 1;
      Two.Vertex_Count := 2;
      Assert (R.Trees.Spanning_Tree_Count (Empty).Value = 0, "null");
      Assert (R.Trees.Spanning_Tree_Count (One).Value = 1, "one vertex");
      Assert (R.Trees.Spanning_Tree_Count (Two).Value = 0, "two apart");
      Assert (R.Trees.Spanning_Tree_Count (Cycle (7)).Value = 7, "C7");
      Assert (R.Trees.Spanning_Tree_Count (Complete (5)).Value = 125, "K5");
      Assert (R.Trees.Spanning_Tree_Count (Path (8)).Value = 1, "P8");
      Assert
        (R.Trees.Spanning_Tree_Count (Complete (32)).Fault.Kind = R.No_Value,
         "K32 above 128 bits");
   end Small_Cases;

   procedure Tutte_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      C3 : constant R.Tutte.Polynomial_Result :=
        R.Tutte.Tutte_Polynomial (Cycle (3));
      K8 : constant R.Tutte.Polynomial_Result :=
        R.Tutte.Tutte_Polynomial (Complete (8));
   begin
      --  Given a triangle, when its Tutte polynomial is found, then
      --  T = x^2 + x + y.
      Assert (C3.Fault.Kind = R.Ok, "triangle ok");
      Assert
        (C3.Value.Coeffs (2, 0) = 1
         and then C3.Value.Coeffs (1, 0) = 1
         and then C3.Value.Coeffs (0, 1) = 1,
         "x^2 + x + y");
      --  Given 28 edges, then the input g is invalid.
      Assert (K8.Fault.Kind = R.Invalid_Input, "K8 too large");
      Assert (R.Image (K8.Fault.Name) = "g", "name g");
      --  Given a path, then T is x^(n-1).
      Assert
        (R.Tutte.Tutte_Polynomial (Path (6)).Value.Coeffs (5, 0) = 1,
         "path is x^5");
   end Tutte_Cases;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "Given exact fixtures, trees and Tutte rows");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Small_Cases'Access, "Given small graphs, tree counts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Tutte_Cases'Access, "Given small graphs, Tutte polynomials");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada trees and Tutte");
   end Name;
end Trees_Tests;
