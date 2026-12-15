with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Charpoly;

package body Charpoly_Tests is
   package R renames Ricemath_Graph_Invariants;
   package C renames R.Charpoly;
   use type R.Row;
   use type R.Status_Kind;
   use type R.Coefficient;
   use type C.Count;

   function Parse (Text : String) return R.Graph is
      Parts : constant Fixtures.Strings.Vector := Fixtures.Split (Text, ':');
      G : R.Graph;
   begin
      G.Vertex_Count := Natural'Value (Parts.Element (1));
      if Parts.Element (2) /= "" and then Parts.Element (2) /= "-" then
         for Edge of Fixtures.Split (Parts.Element (2), ',') loop
            declare
               Ends : constant Fixtures.Strings.Vector :=
                 Fixtures.Split (Edge, '-');
               U : constant Natural := Natural'Value (Ends.Element (1));
               V : constant Natural := Natural'Value (Ends.Element (2));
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
         Append (S, Ada.Strings.Fixed.Trim
           (R.Coefficient'Image (P.Coeffs (I)), Ada.Strings.Both));
      end loop;
      return To_String (S);
   end Poly_Text;

   --  Given generated O/X rows, evaluation preserves exact values and errors.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check (Path : String; Expected : Natural);
      procedure Check (Path : String; Expected : Natural) is
         Tab : constant Fixtures.Table := Fixtures.Read (Path);
         Rows : Natural := 0;
      begin
         for Row of Tab.Rows loop
            declare
               Fn : constant String := Fixtures.Field (Tab, Row, "function");
               function Field (Key : String) return String is
                 (Fixtures.Field (Tab, Row, Key));
               G : constant R.Graph := Parse (Field ("graph"));
               P : C.Polynomial_Result;
               W : C.Count_Result;
               E : R.Error;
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
                  W := C.Walk_Count (G, Natural'Value (Field ("ints")));
               elsif Fn = "closed_walk_count" then
                  W := C.Closed_Walk_Count
                    (G, Natural'Value (Field ("ints")));
               else
                  goto Continue_Row;
               end if;
               Rows := Rows + 1;
               if Fn = "walk_count" or else Fn = "closed_walk_count" then
                  E := W.Fault;
                  Value := To_Unbounded_String (Ada.Strings.Fixed.Trim
                    (C.Count'Image (W.Value), Ada.Strings.Both));
               else
                  E := P.Fault;
                  Value := To_Unbounded_String (Poly_Text (P.Value));
               end if;
               if Field ("error") = "-" then
                  Assert (E.Kind = R.Ok, Fn & " " & Field ("case"));
                  Assert (To_String (Value) = Field ("o"),
                    Fn & " O " & Field ("case"));
                  if Field ("x") /= "-" then
                     Assert (To_String (Value) = Field ("x"), Fn & " X");
                  end if;
               elsif Field ("error") = "NoValue" then
                  Assert (E.Kind = R.No_Value, Fn & " NoValue");
               else
                  Assert (E.Kind = R.Invalid_Input and then
                    R.Image (E.Name) = "k", Fn & " input name");
               end if;
            end;
            <<Continue_Row>>
         end loop;
         Assert (Rows = Expected, Path & " row count");
      end Check;
   begin
      Check ("tests/fixtures/exact.tsv", 102);
      Check ("tests/data/charpoly_more.tsv", 34);
      Check ("tests/data/charpoly_seidel.tsv", 103);
   end Replay;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "Given fixtures, exact values and named errors pass");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada characteristic polynomials and walks");
   end Name;
end Charpoly_Tests;
