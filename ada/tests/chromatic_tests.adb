with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Charpoly;
with Ricemath_Graph_Invariants.Chromatic;
with Ricemath_Graph_Invariants.Families;

package body Chromatic_Tests
  with SPARK_Mode => Off
is
   package R renames Ricemath_Graph_Invariants;
   package C renames R.Chromatic;
   package F renames R.Families;
   use type R.Status_Kind;
   use type R.Row;
   use type R.Coefficient;

   procedure Chromatic_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Family_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Polynomial_Cases (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  The data files keep their header in a comment, so the columns are
   --  named here: function case graph ints error o x.
   function Load (Path : String) return Fixtures.Table;
   function Load (Path : String) return Fixtures.Table is
      F      : Ada.Text_IO.File_Type;
      Result : Fixtures.Table;
   begin
      for Name in 1 .. 7 loop
         Result.Columns.Append
           (case Name is
              when 1 => "function",
              when 2 => "case",
              when 3 => "graph",
              when 4 => "ints",
              when 5 => "error",
              when 6 => "o",
              when others => "x");
      end loop;
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Result.Rows.Append (Fixtures.Split (Line, ASCII.HT));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return Result;
   end Load;

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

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

   --  The fixture text of a graph: "n:u-v,..." with u < v in order.
   function Image (G : R.Graph) return String;
   function Image (G : R.Graph) return String is
      Text : String (1 .. 8192);
      Last : Natural := 0;
      procedure Put (S : String);
      procedure Put (S : String) is
      begin
         Text (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Put;
   begin
      Put (Trim (G.Vertex_Count'Image) & ":");
      for U in 0 .. G.Vertex_Count - 1 loop
         for V in U + 1 .. G.Vertex_Count - 1 loop
            if (G.Rows (U) and R.Row (2**V)) /= 0 then
               if Text (Last) /= ':' then
                  Put (",");
               end if;
               Put (Trim (U'Image) & "-" & Trim (V'Image));
            end if;
         end loop;
      end loop;
      return Text (1 .. Last);
   end Image;

   --  Checks one fixture row against the outcome; Want is the o column.
   procedure Check
     (Fn, Case_Name, Err, Want : String;
      Kind                     : R.Status_Kind;
      Name                     : String;
      Got                      : String);
   procedure Check
     (Fn, Case_Name, Err, Want : String;
      Kind                     : R.Status_Kind;
      Name                     : String;
      Got                      : String) is
   begin
      if Err = "-" then
         Assert (Kind = R.Ok, Fn & " " & Case_Name & " success");
         Assert (Got = Want, Fn & " " & Case_Name & " value " & Got);
      else
         Assert (Kind = R.Invalid_Input, Fn & " " & Case_Name & " invalid");
         Assert
           (Err = "InvalidInput:" & Name, Fn & " " & Case_Name & " input");
      end if;
   end Check;

   procedure Chromatic_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Fixtures.Table :=
        Load ("tests/data/chromatic_more.tsv");
      Seen : Natural := 0;
   begin
      --  Given the exact reference rows of tests/data/chromatic_more.tsv,
      --  when each function is replayed, then values and errors agree.
      for Row of Tab.Rows loop
         declare
            Fn   : constant String := Fixtures.Field (Tab, Row, "function");
            Nm   : constant String := Fixtures.Field (Tab, Row, "case");
            Err  : constant String := Fixtures.Field (Tab, Row, "error");
            Want : constant String := Fixtures.Field (Tab, Row, "o");
            G    : constant R.Graph :=
              Parse (Fixtures.Field (Tab, Row, "graph"));
         begin
            if Fn = "chromatic_index" then
               declare
                  V : constant C.Natural_Result := C.Chromatic_Index (G);
               begin
                  Check
                    (Fn, Nm, Err, Want, V.Fault.Kind, "g",
                     Trim (V.Value'Image));
               end;
            elsif Fn = "line_graph" then
               declare
                  V : constant C.Graph_Result := C.Line_Graph (G);
               begin
                  Check
                    (Fn, Nm, Err, Want, V.Fault.Kind, "g", Image (V.Value));
               end;
            elsif Fn = "acyclic_orientation_count" then
               declare
                  V : constant R.Charpoly.Count_Result :=
                    C.Acyclic_Orientation_Count (G);
               begin
                  Check
                    (Fn, Nm, Err, Want, V.Fault.Kind, "g",
                     Trim (V.Value'Image));
               end;
            elsif Fn = "proper_colouring_count" then
               declare
                  V : constant R.Charpoly.Count_Result :=
                    C.Proper_Colouring_Count
                      (G,
                       C.Colour_Count'Value
                         (Fixtures.Field (Tab, Row, "ints")));
               begin
                  Check
                    (Fn, Nm, Err, Want, V.Fault.Kind, "g",
                     Trim (V.Value'Image));
               end;
            else
               Seen := Seen - 1;
            end if;
            Seen := Seen + 1;
         end;
      end loop;
      Assert (Seen > 150, "all chromatic fixture rows");
   end Chromatic_Replay;

   procedure Family_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Seen : Natural := 0;
   begin
      --  Given the exact reference rows of the family data files, when the
      --  four new counts are replayed, then values and errors agree.
      for Path in 1 .. 2 loop
         declare
            Tab : constant Fixtures.Table :=
              Load
                (if Path = 1
                 then "tests/data/families_more.tsv"
                 else "tests/data/families_euler.tsv");
         begin
            for Row of Tab.Rows loop
               declare
                  Fn   : constant String :=
                    Fixtures.Field (Tab, Row, "function");
                  Nm   : constant String := Fixtures.Field (Tab, Row, "case");
                  Err  : constant String :=
                    Fixtures.Field (Tab, Row, "error");
                  Want : constant String := Fixtures.Field (Tab, Row, "o");
                  N    : constant Natural :=
                    Natural'Value (Fixtures.Field (Tab, Row, "ints"));
                  V    : R.Charpoly.Count_Result;
                  Hit  : Boolean := True;
               begin
                  if Fn = "labeled_rooted_tree_count" then
                     V := F.Labeled_Rooted_Tree_Count (N);
                  elsif Fn = "labeled_forest_count" then
                     V := F.Labeled_Forest_Count (N);
                  elsif Fn = "labeled_even_graph_count" then
                     V := F.Labeled_Even_Graph_Count (N);
                  elsif Fn = "labeled_bicoloured_graph_count" then
                     V := F.Labeled_Bicoloured_Graph_Count (N);
                  elsif Fn = "unlabeled_rooted_tree_count" then
                     V := F.Unlabeled_Rooted_Tree_Count (N);
                  elsif Fn = "unlabeled_connected_graph_count" then
                     V := F.Unlabeled_Connected_Graph_Count (N);
                  elsif Fn = "unlabeled_forest_count" then
                     V := F.Unlabeled_Forest_Count (N);
                  else
                     Hit := False;
                  end if;
                  if Hit then
                     Seen := Seen + 1;
                     Check
                       (Fn, Nm, Err, Want, V.Fault.Kind, "n",
                        Trim (V.Value'Image));
                  end if;
               end;
            end loop;
         end;
      end loop;
      Assert (Seen > 150, "all rows of the seven new family counts");
   end Family_Replay;

   procedure Polynomial_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tri : constant R.Graph := Parse ("3:0-1,0-2,1-2");
      P   : constant R.Int_Poly := C.Chromatic_Polynomial (Tri);
      Odd : constant R.Graph := Parse ("5:0-1,1-2,2-3,3-4,0-4");
      Big : constant R.Graph := Parse ("32:0-1");
   begin
      --  Given a triangle, when its chromatic polynomial is found, then
      --  P = x^3 - 3x^2 + 2x and the chromatic number is 3.
      Assert
        (P.Len = 4
         and then P.Coeffs (0) = 0
         and then P.Coeffs (1) = 2
         and then P.Coeffs (2) = -3
         and then P.Coeffs (3) = 1,
         "triangle polynomial");
      Assert (C.Chromatic_Number (Tri) = 3, "triangle number");
      Assert (C.Chromatic_Number (Odd) = 3, "C5 number");
      Assert (C.Chromatic_Number (R.Graph'(others => <>)) = 0, "empty");
      --  Given 32 vertices and no edge, when colourings are counted with
      --  2**32-1 colours, then 128 bits overflow and No_Value is returned.
      Assert
        (C.Proper_Colouring_Count (Big, C.Colour_Count'Last).Fault.Kind
         = R.No_Value,
         "overflow is an error value");
   end Polynomial_Cases;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Chromatic_Replay'Access,
         "Given chromatic reference rows, exact results and errors");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Family_Replay'Access,
         "Given family reference rows, the four new counts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Polynomial_Cases'Access,
         "Given small graphs, polynomial, number and overflow");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada chromatic functions and new family counts");
   end Name;
end Chromatic_Tests;
