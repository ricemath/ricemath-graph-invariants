with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Families;
with Ricemath_Graph_Invariants.Exact;

package body Families_Tests is
   package R renames Ricemath_Graph_Invariants;
   package F renames R.Families;
   package E renames R.Exact;
   use type R.Status_Kind;
   use type E.Count;
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Arithmetic (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Fixtures.Table :=
        Fixtures.Read ("tests/fixtures/exact.tsv");
      Seen : Natural := 0;
      V    : E.Result;
   begin
      --  Given exact fixtures, when either real caller uses these integer
      --  APIs, then O and X agree exactly; no f32/f64 rounding is involved.
      for Row of Tab.Rows loop
         declare
            Fn   : constant String := Fixtures.Field (Tab, Row, "function");
            Want : constant String := Fixtures.Field (Tab, Row, "error");
         begin
            if Fn = "labeled_graph_count"
              or else Fn = "connected_labeled_graph_count"
              or else Fn = "labeled_tree_count"
            then
               declare
                  N : constant Natural :=
                    Natural'Value (Fixtures.Field (Tab, Row, "ints"));
               begin
                  if Fn = "labeled_graph_count" then
                     V := F.Labeled_Graph_Count (N);
                  elsif Fn = "connected_labeled_graph_count" then
                     V := F.Connected_Labeled_Graph_Count (N);
                  else
                     V := F.Labeled_Tree_Count (N);
                  end if;
               end;
               Seen := Seen + 1;
               if Want = "-" then
                  Assert (V.Fault.Kind = R.Ok, Fn & " success");
                  Assert
                    (V.Value = E.Count'Value (Fixtures.Field (Tab, Row, "o")),
                     Fn & " O");
                  if Fixtures.Field (Tab, Row, "x") /= "-" then
                     Assert
                       (V.Value
                        = E.Count'Value (Fixtures.Field (Tab, Row, "x")),
                        Fn & " X");
                  end if;
               else
                  Assert
                    (V.Fault.Kind = R.Invalid_Input
                     and then R.Image (V.Fault.Name) = "n"
                     and then R.Image (V.Fault.Reason)
                              = "n is above the largest value of this function",
                     Fn & " error kind, input and text");
               end if;
            end if;
         end;
      end loop;
      Assert (Seen = 69, "all three family fixture sets");
      --  Given n, when components are distinguished at vertex 1,
      --  then their sum reconstructs all labeled graphs (Rust property).
      for N in 1 .. 16 loop
         declare
            Sum : E.Result := E.Value (0);
         begin
            for K in 1 .. N loop
               Sum :=
                 E.Add
                   (Sum,
                    E.Multiply
                      (E.Choose (N - 1, K - 1),
                       E.Multiply
                         (F.Connected_Labeled_Graph_Count (K),
                          F.Labeled_Graph_Count (N - K))));
            end loop;
            Assert
              (Sum.Fault.Kind = R.Ok
               and then Sum.Value = F.Labeled_Graph_Count (N).Value,
               "component sum");
         end;
      end loop;
   end Replay;
   procedure Arithmetic (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Last : constant E.Result := E.Value (E.Count'Last);
      Bad  : constant E.Result := E.Add (Last, E.Value (1));
   begin
      --  Given u128 boundaries, checked operations return errors as values.
      Assert (Bad.Fault.Kind = R.No_Value, "addition overflow");
      Assert
        (E.Multiply (Last, E.Value (2)).Fault.Kind = R.No_Value,
         "multiplication overflow");
      Assert
        (E.Subtract (E.Value (0), E.Value (1)).Fault.Kind = R.No_Value,
         "subtraction underflow");
      Assert (E.Power (2, 128).Fault.Kind = R.No_Value, "power overflow");
      Assert
        (E.Multiply (Bad, E.Value (0)).Fault.Kind = R.No_Value,
         "failure persists through zero");
      Assert
        (E.Add (E.Value (0), Last).Value = E.Count'Last, "largest valid sum");
      Assert
        (E.Multiply (Last, E.Value (1)).Value = E.Count'Last,
         "largest valid product");
      Assert (R.Display (Bad.Fault) = R.Display (R.Overflow), "overflow text");
   end Arithmetic;
   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay'Access, "Given family fixtures, exact results and errors");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Arithmetic'Access, "Given u128 boundaries, checked operations");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada family counts and shared exact arithmetic");
   end Name;
end Families_Tests;
