with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Graph_Invariants.Float_Library;
with Ricemath_Graph_Invariants.Float_Spectrum;
with Ricemath_Graph_Invariants.Generic_Spectrum;
with Ricemath_Graph_Invariants.Long_Float_Library;
with Ricemath_Graph_Invariants.Long_Float_Spectrum;
with Ricemath_Graph_Invariants.Tutte;

package body Spectrum_Tests
  with SPARK_Mode => Off
is
   package R renames Ricemath_Graph_Invariants;
   use type R.Status_Kind;
   use type R.Row;

   procedure Spectrum_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reliability_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Reliability_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Flow_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Flow_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Parse (Text : String) return R.Graph;
   function Parse (Text : String) return R.Graph is
      Parts : constant Fixtures.Strings.Vector := Fixtures.Split (Text, ':');
      G     : R.Graph;
   begin
      G.Vertex_Count := Natural'Value (Parts.Element (1));
      if Natural (Parts.Length) > 1
        and then Parts.Element (2) /= ""
        and then Parts.Element (2) /= "-"
      then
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

   --  Replays the four spectrum functions of one fixture file.
   generic
      with package Sp is new R.Generic_Spectrum (<>);
   procedure Replay_File (File : String; Epsilon : Long_Float);
   procedure Replay_File (File : String; Epsilon : Long_Float) is
      Tab    : constant Fixtures.Table :=
        Fixtures.Read ("tests/fixtures/" & File);
      Row_Fn : Fixtures.Strings.Vector;
      function Evaluate
        (Row : Fixtures.Strings.Vector) return Fixtures.Outcome;
      function Evaluate (Row : Fixtures.Strings.Vector) return Fixtures.Outcome
      is
         Fn : constant String := Fixtures.Field (Tab, Row, "function");
         G  : constant R.Graph := Parse (Fixtures.Field (Tab, Row, "graph"));
         L  : constant Natural :=
           Natural'Value (Fixtures.Field (Tab, Row, "ints"));
         V  : constant Sp.Spectrum_Result :=
           (if Fn = "adjacency_spectrum"
            then Sp.Adjacency_Spectrum (G, L)
            elsif Fn = "laplacian_spectrum"
            then Sp.Laplacian_Spectrum (G, L)
            elsif Fn = "signless_laplacian_spectrum"
            then Sp.Signless_Laplacian_Spectrum (G, L)
            else Sp.Normalized_Laplacian_Spectrum (G, L));
         S  : Ada.Strings.Unbounded.Unbounded_String;
      begin
         if V.Fault.Kind = R.Ok then
            if V.Count = 0 then
               Ada.Strings.Unbounded.Append (S, "-");
            end if;
            for I in 0 .. V.Count - 1 loop
               if I > 0 then
                  Ada.Strings.Unbounded.Append (S, ";");
               end if;
               Ada.Strings.Unbounded.Append
                 (S, Long_Float'Image (Long_Float (V.Values (I))));
            end loop;
         end if;
         return (Value => S, Fault => V.Fault);
      end Evaluate;
      pragma Unreferenced (Row_Fn);
   begin
      for Name of Fixtures.Split
        ("adjacency_spectrum;laplacian_spectrum;"
         & "signless_laplacian_spectrum;normalized_laplacian_spectrum", ';')
      loop
         declare
            Rep : constant Fixtures.Report :=
              Fixtures.Replay (Tab, Name, Evaluate'Access, Epsilon);
         begin
            Assert (Rep.Rows >= 50, File & " " & Name & " rows");
            Assert (Rep.Error_Rows >= 2, File & " " & Name & " error rows");
            Assert
              (Rep.Failed_Rows = 0, File & " " & Name & " within the bound");
         end;
      end loop;
   end Replay_File;

   procedure Replay_Double is new
     Replay_File (R.Long_Float_Spectrum);
   procedure Replay_Single is new Replay_File (R.Float_Spectrum);

   procedure Spectrum_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      --  Given the f64 and f32 spectrum fixtures, when each of the four
      --  spectra is computed, then it is within k eps scale of route O and
      --  route X, and a short out gives InvalidInput out.
      Replay_Double ("values.tsv", R.Long_Float_Library.Epsilon);
      Replay_Single
        ("values_f32.tsv", Long_Float (R.Float_Library.Epsilon));
   end Spectrum_Replay;

   function Load (Path : String) return Fixtures.Table;
   function Load (Path : String) return Fixtures.Table is
      F      : Ada.Text_IO.File_Type;
      Result : Fixtures.Table;
   begin
      for Name of Fixtures.Split
        ("function;case;graph;ints;error;o;x", ';')
      loop
         Result.Columns.Append (Name);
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

   procedure Reliability_Replay (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Tab  : constant Fixtures.Table := Load ("tests/data/tutte_more.tsv");
      Seen : Natural := 0;
   begin
      --  Given the exact reference rows of tests/data/tutte_more.tsv, when
      --  the reliability polynomial is computed, then each coefficient is
      --  equal and the graph above 24 edges gives InvalidInput g.
      for Row of Tab.Rows loop
         if Fixtures.Field (Tab, Row, "function") = "reliability_polynomial"
         then
            declare
               G    : constant R.Graph :=
                 Parse (Fixtures.Field (Tab, Row, "graph"));
               Err  : constant String := Fixtures.Field (Tab, Row, "error");
               Want : constant String := Fixtures.Field (Tab, Row, "o");
               V    : constant R.Tutte.Reliability_Result :=
                 R.Tutte.Reliability_Polynomial (G);
               S    : Ada.Strings.Unbounded.Unbounded_String;
            begin
               Seen := Seen + 1;
               if Err = "-" then
                  Assert (V.Fault.Kind = R.Ok, "reliability ok");
                  for I in 0 .. V.Value.Len - 1 loop
                     if I > 0 then
                        Ada.Strings.Unbounded.Append (S, ",");
                     end if;
                     Ada.Strings.Unbounded.Append
                       (S, Trim (R.Coefficient'Image (V.Value.Coeffs (I))));
                  end loop;
                  Assert
                    (Ada.Strings.Unbounded.To_String (S) = Want,
                     "reliability "
                     & Fixtures.Field (Tab, Row, "case")
                     & " "
                     & Ada.Strings.Unbounded.To_String (S));
               else
                  Assert
                    (V.Fault.Kind = R.Invalid_Input
                     and then R.Image (V.Fault.Name) = "g",
                     "reliability invalid input");
               end if;
            end;
         end if;
      end loop;
      Assert (Seen >= 15, "all reliability rows");
   end Reliability_Replay;

   procedure Reliability_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Large : R.Graph;
   begin
      --  Given K9 (36 edges), when reliability is asked, then Invalid_Input
      --  names g; given a 3-vertex short out, spectrum says out.
      Large.Vertex_Count := 9;
      for U in 0 .. 8 loop
         for V in 0 .. 8 loop
            if U /= V then
               Large.Rows (U) := Large.Rows (U) or R.Row (2**V);
            end if;
         end loop;
      end loop;
      Assert
        (R.Tutte.Reliability_Polynomial (Large).Fault.Kind
         = R.Invalid_Input,
         "K9 above 24 edges");
      Assert
        (R.Long_Float_Spectrum.Adjacency_Spectrum (Large, 8).Fault.Kind
         = R.Invalid_Input,
         "short out");
   end Reliability_Errors;

   procedure Flow_Replay (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Tab  : constant Fixtures.Table := Load ("tests/data/tutte_more.tsv");
      Seen : Natural := 0;
   begin
      --  Given the exact flow_polynomial rows of tests/data/tutte_more.tsv,
      --  when the flow polynomial is computed, then each coefficient is
      --  equal and the graph above 24 edges gives InvalidInput g.
      for Row of Tab.Rows loop
         if Fixtures.Field (Tab, Row, "function") = "flow_polynomial" then
            declare
               G    : constant R.Graph :=
                 Parse (Fixtures.Field (Tab, Row, "graph"));
               Err  : constant String := Fixtures.Field (Tab, Row, "error");
               Want : constant String := Fixtures.Field (Tab, Row, "o");
               V    : constant R.Tutte.Flow_Result :=
                 R.Tutte.Flow_Polynomial (G);
               S    : Ada.Strings.Unbounded.Unbounded_String;
            begin
               Seen := Seen + 1;
               if Err = "-" then
                  Assert (V.Fault.Kind = R.Ok, "flow ok");
                  for I in 0 .. V.Value.Len - 1 loop
                     if I > 0 then
                        Ada.Strings.Unbounded.Append (S, ",");
                     end if;
                     Ada.Strings.Unbounded.Append
                       (S, Trim (R.Coefficient'Image (V.Value.Coeffs (I))));
                  end loop;
                  Assert
                    (Ada.Strings.Unbounded.To_String (S) = Want,
                     "flow "
                     & Fixtures.Field (Tab, Row, "case")
                     & " "
                     & Ada.Strings.Unbounded.To_String (S));
               else
                  Assert
                    (V.Fault.Kind = R.Invalid_Input
                     and then R.Image (V.Fault.Name) = "g",
                     "flow invalid input");
               end if;
            end;
         end if;
      end loop;
      Assert (Seen = 17, "all flow rows");
   end Flow_Replay;

   procedure Flow_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Large : R.Graph;
   begin
      --  Given K9 (36 edges), when the flow polynomial is asked, then
      --  Invalid_Input names g.
      Large.Vertex_Count := 9;
      for U in 0 .. 8 loop
         for V in 0 .. 8 loop
            if U /= V then
               Large.Rows (U) := Large.Rows (U) or R.Row (2**V);
            end if;
         end loop;
      end loop;
      declare
         V : constant R.Tutte.Flow_Result := R.Tutte.Flow_Polynomial (Large);
      begin
         Assert
           (V.Fault.Kind = R.Invalid_Input
            and then R.Image (V.Fault.Name) = "g",
            "K9 flow above 24 edges");
      end;
   end Flow_Errors;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Spectrum_Replay'Access,
         "Given spectrum fixtures, four spectra in f64 and f32");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Reliability_Replay'Access,
         "Given tutte_more rows, the reliability polynomial");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Reliability_Errors'Access,
         "Given invalid input, reliability and spectrum errors");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Flow_Replay'Access,
         "Given tutte_more rows, the flow polynomial");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Flow_Errors'Access,
         "Given K9, the flow polynomial gives invalid input");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada spectra and reliability polynomial");
   end Name;
end Spectrum_Tests;
