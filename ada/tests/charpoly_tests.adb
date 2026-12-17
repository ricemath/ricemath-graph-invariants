with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions;      use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Charpoly;

package body Charpoly_Tests is
   package R renames Ricemath_Graph_Invariants;
   package C renames R.Charpoly;
   use type R.Row;
   use type R.Status_Kind;
   use type R.Int_Poly;
   use type R.Coefficient_Array;
   use type R.Error;
   use type R.Coefficient;
   use type C.Count;
   use type C.Count_Result;
   function Parse (Text : String) return R.Graph;
   function Poly_Text (P : R.Int_Poly) return String;
   function Load (Path : String) return Fixtures.Table;
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Parse (Text : String) return R.Graph is
      Parts : constant Fixtures.Strings.Vector := Fixtures.Split (Text, ':');
      G     : R.Graph;
   begin
      G.Vertex_Count := Natural'Value (Parts.Element (1));
      if Parts.Element (2) /= "" and then Parts.Element (2) /= "-" then
         for Edge of Fixtures.Split (Parts.Element (2), ',') loop
            declare
               Ends : constant Fixtures.Strings.Vector :=
                 Fixtures.Split (Edge, '-');
               U    : constant Natural := Natural'Value (Ends.Element (1));
               V    : constant Natural := Natural'Value (Ends.Element (2));
            begin
               G.Rows (U) := G.Rows (U) or 2**V;
               G.Rows (V) := G.Rows (V) or 2**U;
            end;
         end loop;
      end if;
      return G;
   end Parse;
   function Poly_Text (P : R.Int_Poly) return String is
      S : Unbounded_String;
   begin
      for I in 0 .. P.Len - 1 loop
         if I > 0 then
            Append (S, ";");
         end if;
         Append
           (S,
            Ada.Strings.Fixed.Trim
              (R.Coefficient'Image (P.Coeffs (I)), Ada.Strings.Both));
      end loop;
      return To_String (S);
   end Poly_Text;
   function Load (Path : String) return Fixtures.Table is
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
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then not (Line'Length >= 8
                            and then Line (Line'First .. Line'First + 7)
                                     = "function")
            then
               Tab.Rows.Append (Fixtures.Split (Line, ASCII.HT));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return Tab;
   end Load;
   function Field
     (Tab : Fixtures.Table; Row : Fixtures.Strings.Vector; Key : String)
      return String;
   function Field
     (Tab : Fixtures.Table; Row : Fixtures.Strings.Vector; Key : String)
      return String
   is
      S : String := Fixtures.Field (Tab, Row, Key);
   begin
      if Key = "o" or else Key = "x" then
         for Ch of S loop
            if Ch = ',' then
               Ch := ';';
            end if;
         end loop;
      end if;
      return S;
   end Field;
   procedure Check_Tree_Coefficient
     (Tab : Fixtures.Table;
      Row : Fixtures.Strings.Vector;
      G   : R.Graph;
      P   : C.Polynomial_Result);
   procedure Check_Tree_Coefficient
     (Tab : Fixtures.Table;
      Row : Fixtures.Strings.Vector;
      G   : R.Graph;
      P   : C.Polynomial_Result) is
   begin
      if Field (Tab, Row, "function") = "laplacian_characteristic_polynomial"
        and then P.Fault.Kind = R.Ok
        and then G.Vertex_Count > 0
      then
         for Other of Tab.Rows loop
            if Field (Tab, Other, "function") = "spanning_tree_count"
              and then Field (Tab, Other, "case") = Field (Tab, Row, "case")
              and then Field (Tab, Other, "error") = "-"
            then
               Assert
                 (P.Value.Coeffs (0) = 0
                  and then P.Value.Coeffs (1)
                           = R.Coefficient (G.Vertex_Count)
                             * R.Coefficient'Value (Field (Tab, Other, "o"))
                             * (if G.Vertex_Count mod 2 = 0 then -1 else 1),
                  "Kirchhoff coefficient from independent tree fixture");
            end if;
         end loop;
      end if;
   end Check_Tree_Coefficient;
   procedure Check_Row (Tab : Fixtures.Table; Row : Fixtures.Strings.Vector);
   procedure Check_Row (Tab : Fixtures.Table; Row : Fixtures.Strings.Vector) is
      Fn    : constant String := Field (Tab, Row, "function");
      G     : constant R.Graph := Parse (Field (Tab, Row, "graph"));
      P     : C.Polynomial_Result;
      W     : C.Count_Result;
      E     : R.Error;
      Value : Unbounded_String;
   begin
      if Fn = "characteristic_polynomial" then
         P := C.Characteristic_Polynomial (G);
      elsif Fn = "laplacian_characteristic_polynomial" then
         P := C.Laplacian_Characteristic_Polynomial (G);
      elsif Fn = "signless_laplacian_characteristic_polynomial" then
         P := C.Signless_Laplacian_Characteristic_Polynomial (G);
      elsif Fn = "distance_characteristic_polynomial" then
         P := C.Distance_Characteristic_Polynomial (G);
      elsif Fn = "seidel_characteristic_polynomial" then
         P := C.Seidel_Characteristic_Polynomial (G);
      elsif Fn = "walk_count" then
         W :=
           C.Walk_Count
             (G, Interfaces.Unsigned_32'Value (Field (Tab, Row, "ints")));
      else
         W :=
           C.Closed_Walk_Count
             (G, Interfaces.Unsigned_32'Value (Field (Tab, Row, "ints")));
      end if;
      if Fn = "walk_count" or else Fn = "closed_walk_count" then
         E := W.Fault;
         Value :=
           To_Unbounded_String
             (Ada.Strings.Fixed.Trim
                (C.Count'Image (W.Value), Ada.Strings.Both));
      else
         E := P.Fault;
         Value := To_Unbounded_String (Poly_Text (P.Value));
         if E.Kind = R.Ok then
            Assert (P.Value.Len = G.Vertex_Count + 1, "monic degree");
         end if;
      end if;
      Check_Tree_Coefficient (Tab, Row, G, P);
      if Field (Tab, Row, "error") = "-" then
         Assert (E.Kind = R.Ok, Fn & " " & Field (Tab, Row, "case"));
         Assert (To_String (Value) = Field (Tab, Row, "o"), Fn & " O");
         if Field (Tab, Row, "x") /= "-" then
            Assert (To_String (Value) = Field (Tab, Row, "x"), Fn & " X");
         end if;
      elsif Field (Tab, Row, "error") = "NoValue" then
         Assert (E.Kind = R.No_Value, Fn & " NoValue");
      else
         Assert
           (E.Kind = R.Invalid_Input and then R.Image (E.Name) = "k",
            Fn & " input name");
      end if;
   end Check_Row;
   --  Given generated O/X rows, evaluation preserves exact values and errors.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check (Path : String; Expected : Natural);
      procedure Check (Path : String; Expected : Natural) is
         Tab  : constant Fixtures.Table := Load (Path);
         Rows : Natural := 0;
      begin
         for Row of Tab.Rows loop
            if Ada.Strings.Fixed.Index
                 (Field (Tab, Row, "function"), "characteristic")
              > 0
              or else Ada.Strings.Fixed.Index
                        (Field (Tab, Row, "function"), "walk_count")
                      > 0
            then
               Check_Row (Tab, Row);
               Rows := Rows + 1;
            end if;
         end loop;
         Assert (Rows = Expected, Path & " row count");
      end Check;
   begin
      Check ("tests/fixtures/exact.tsv", 102);
      Check ("tests/data/charpoly_more.tsv", 34);
      Check ("tests/data/charpoly_seidel.tsv", 103);
   end Replay;
   function Family (N : Natural; Kind : Natural) return R.Graph;
   function Family (N : Natural; Kind : Natural) return R.Graph is
      G : R.Graph := (Vertex_Count => N, Rows => [others => 0]);
   begin
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            if I /= J
              and then (Kind = 1
                        or else (Kind = 2 and then abs (I - J) = 1)
                        or else (Kind = 3
                                 and then (abs (I - J) = 1
                                           or else abs (I - J) = N - 1)))
            then
               G.Rows (I) := G.Rows (I) or 2**J;
            end if;
         end loop;
      end loop;
      return G;
   end Family;
   function Sample (Name : String) return R.Graph;
   function Sample (Name : String) return R.Graph is
      Tab : constant Fixtures.Table := Load ("tests/fixtures/exact.tsv");
   begin
      for Row of Tab.Rows loop
         if Field (Tab, Row, "case") = Name then
            return Parse (Field (Tab, Row, "graph"));
         end if;
      end loop;
      Assert (False, "missing generated graph");
      return Family (0, 0);
   end Sample;
   procedure Check_Identity (G : R.Graph);
   procedure Check_Identity (G : R.Graph) is
      Order            : constant Natural := G.Vertex_Count;
      Comp             : R.Graph;
      P, Q             : C.Polynomial_Result;
      Edges, Triangles : Natural;
   begin
      Comp := G;
      Edges := 0;
      Triangles := 0;
      for I in 0 .. Order - 1 loop
         for J in 0 .. Order - 1 loop
            if I /= J then
               Comp.Rows (I) := Comp.Rows (I) xor 2**J;
            end if;
            if (G.Rows (I) and 2**J) /= 0 then
               Edges := Edges + 1;
               for V in J + 1 .. Order - 1 loop
                  if I < J
                    and then (G.Rows (I) and 2**V) /= 0
                    and then (G.Rows (J) and 2**V) /= 0
                  then
                     Triangles := Triangles + 1;
                  end if;
               end loop;
            end if;
         end loop;
      end loop;
      P := C.Seidel_Characteristic_Polynomial (G);
      Q := C.Seidel_Characteristic_Polynomial (Comp);
      Assert
        (P.Fault.Kind = R.Ok and then Q.Fault.Kind = R.Ok, "Seidel success");
      for J in 0 .. Order loop
         Assert
           (Q.Value.Coeffs (J)
            = P.Value.Coeffs (J) * (if (Order + J) mod 2 = 0 then 1 else -1),
            "complement sign");
      end loop;
      Assert (C.Walk_Count (G, 1).Value = C.Count (Edges), "walk edges");
      Assert
        (C.Closed_Walk_Count (G, 2).Value = C.Count (Edges), "closed edges");
      Assert
        (C.Closed_Walk_Count (G, 3).Value = C.Count (6 * Triangles),
         "closed triangles");
      P := C.Characteristic_Polynomial (G);
      if Order >= 3 then
         Assert
           (P.Value.Coeffs (Order - 2) = (-R.Coefficient (Edges / 2))
            and then P.Value.Coeffs (Order - 3)
                     = (R.Coefficient (-2) * R.Coefficient (Triangles)),
            "adjacency coefficients");
      end if;
   end Check_Identity;
   procedure Identities (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given families, complement and trace identities hold.
   procedure Identities (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      G    : R.Graph;
      P, Q : C.Polynomial_Result;
   begin
      for N in 0 .. 12 loop
         P := C.Seidel_Characteristic_Polynomial (Family (N, 0));
         Q := C.Characteristic_Polynomial (Family (N, 1));
         Assert (P.Value = Q.Value, "empty Seidel equals complete adjacency");
         P := C.Distance_Characteristic_Polynomial (Family (N, 1));
         Assert
           (P.Fault.Kind = R.Ok and then P.Value = Q.Value,
            "complete distances equal adjacency");
         for Kind in 0 .. 5 loop
            G :=
              (if Kind <= 2
               then Family (N, Kind)
               else
                 Sample
                   (if Kind = 3
                    then "petersen"
                    elsif Kind = 4
                    then "wheel8"
                    else "grid33"));
            Check_Identity (G);
         end loop;
      end loop;
   end Identities;
   procedure Closed_Forms (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given family formulas, exact coefficients and walk counts agree.
   procedure Closed_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P, Q     : C.Polynomial_Result;
      G        : R.Graph;
      Expected : R.Coefficient_Array := [others => 0];
      Next     : R.Coefficient_Array;
      Degree   : Natural := 0;
      Factor   : R.Coefficient;
   begin
      for Kind in 1 .. 2 loop
         Expected := [others => 0];
         Expected (0) := 1;
         Degree := 0;
         for Step in 1 .. 4 loop
            Factor :=
              (if Kind = 1
               then (if Step = 4 then -3 else 1)
               else (if Step = 4 then 0 else -4));
            Next := [others => 0];
            for I in 0 .. Degree loop
               Next (I) := Next (I) + Factor * Expected (I);
               Next (I + 1) := Next (I + 1) + Expected (I);
            end loop;
            Expected := Next;
            Degree := Degree + 1;
         end loop;
         G := Family (4, 1);
         P :=
           (if Kind = 1
            then C.Characteristic_Polynomial (G)
            else C.Laplacian_Characteristic_Polynomial (G));
         Assert
           (P.Fault.Kind = R.Ok and then P.Value.Coeffs = Expected,
            "K4 factored formula");
      end loop;
      for N in 1 .. 12 loop
         G := Family (N, 2);
         P := C.Laplacian_Characteristic_Polynomial (G);
         Q := C.Signless_Laplacian_Characteristic_Polynomial (G);
         Assert (P.Value = Q.Value, "bipartite signless");
         Assert
           (P.Value.Coeffs (0) = 0
            and then P.Value.Coeffs (1)
                     = R.Coefficient (N) * (if N mod 2 = 0 then -1 else 1),
            "path tree coefficient");
      end loop;
      for Kind in 0 .. 3 loop
         if Kind /= 2 then
            G := Family (6, Kind);
            for K in Interfaces.Unsigned_32 range 0 .. 7 loop
               Assert
                 (C.Walk_Count (G, K).Value
                  = 6
                    * C.Count (if Kind = 1 then 5 elsif Kind = 3 then 2 else 0)
                      **Natural (K),
                  "regular walks");
            end loop;
         end if;
      end loop;
      G := Family (2, 2);
      Assert
        (C.Walk_Count (G, 128).Value = 2
         and then C.Closed_Walk_Count (G, 128).Value = 2,
         "edge length 128");
      Assert (C.Closed_Walk_Count (G, 127).Value = 0, "odd edge walks");
      Assert
        (C.Walk_Count (Family (0, 0), 129).Fault.Kind = R.Invalid_Input,
         "length checked for empty graph");
      Assert
        (C.Laplacian_Characteristic_Polynomial (Family (32, 1)).Fault
         = R.Overflow,
         "K32 overflow text");
   end Closed_Forms;
   procedure Error_And_Empty_Edges
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Given empty or invalid inputs, calls preserve Rust values and errors.
   procedure Error_And_Empty_Edges
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Empty          : constant R.Graph := Family (0, 0);
      type Graph_Array is array (Positive range <>) of R.Graph;
      Inputs         : constant Graph_Array := [Empty, Family (32, 1)];
      Invalid_Length : constant R.Error :=
        R.Invalid ("k", "walk length must be at most 128");
      P              : C.Polynomial_Result;
   begin
      for Kind in 0 .. 4 loop
         P :=
           (case Kind is
              when 0      => C.Characteristic_Polynomial (Empty),
              when 1      => C.Laplacian_Characteristic_Polynomial (Empty),
              when 2      =>
                C.Signless_Laplacian_Characteristic_Polynomial (Empty),
              when 3      => C.Distance_Characteristic_Polynomial (Empty),
              when others => C.Seidel_Characteristic_Polynomial (Empty));
         Assert
           (P.Fault.Kind = R.Ok
            and then P.Value.Len = 1
            and then P.Value.Coeffs (0) = 1,
            "empty determinant is one");
      end loop;
      for K in Interfaces.Unsigned_32 range 0 .. 128 loop
         Assert
           (C.Walk_Count (Empty, K) = (0, (Kind => R.Ok)),
            "empty walk sum is zero");
         Assert
           (C.Closed_Walk_Count (Empty, K) = (0, (Kind => R.Ok)),
            "empty closed walk sum is zero");
      end loop;
      for G of Inputs loop
         Assert
           (C.Walk_Count (G, Interfaces.Unsigned_32'Last).Fault
            = Invalid_Length,
            "walk length is checked first");
         Assert
           (C.Closed_Walk_Count (G, 129).Fault = Invalid_Length,
            "closed walk length is checked first");
      end loop;
      Assert
        (C.Distance_Characteristic_Polynomial (Family (2, 0)).Fault
         = R.No_Value_Error ("the graph is not connected"),
         "disconnected distance error text");
      Assert
        (C.Walk_Count (Family (32, 1), 128).Fault = R.Overflow,
         "unsigned walk overflow text");
      Assert
        (C.Closed_Walk_Count (Family (32, 1), 128).Fault = R.Overflow,
         "unsigned closed walk overflow text");
   end Error_And_Empty_Edges;
   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Error_And_Empty_Edges'Access,
         "Empty values and exact error texts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Replay'Access,
         "Given fixtures, exact values and named errors pass");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Identities'Access, "Family complement and trace identities");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Closed_Forms'Access, "Closed forms and checked limits");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada characteristic polynomials and walks");
   end Name;
end Charpoly_Tests;
