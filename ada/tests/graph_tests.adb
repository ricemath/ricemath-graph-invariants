with Ada.Strings.Fixed;
with Ada.Exceptions;
with Ada.Containers;
with Ada.Strings.Unbounded;
with Fixtures;
with Interfaces;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Graph_Invariants;
with Ricemath_Graph_Invariants.Float_Library;
with Ricemath_Graph_Invariants.Long_Float_Library;

--  Float helper tests use arithmetic outside SPARK.

package body Graph_Tests
  with SPARK_Mode => Off
is

   use type Ada.Containers.Count_Type;

   package RGI renames Ricemath_Graph_Invariants;

   function Text_After (File, Marker : String) return String;
   function Rust_Constant (File, Const : String) return Integer;
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Parsing (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Float_Edges (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  Returns the text after Marker on the first line of File that has it.
   function Text_After (File, Marker : String) return String is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, File);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line      : constant String := Ada.Text_IO.Get_Line (F);
            At_Marker : constant Natural :=
              Ada.Strings.Fixed.Index (Line, Marker);
         begin
            if At_Marker > 0 then
               Ada.Text_IO.Close (F);
               return Line (At_Marker + Marker'Length .. Line'Last);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return "";
   end Text_After;

   --  The value of "pub const NAME: usize = N;" in a Rust file.
   function Rust_Constant (File, Const : String) return Integer is
      Rest : constant String :=
        Text_After (File, "pub const " & Const & ": usize = ");
   begin
      return Integer'Value (Rest (Rest'First .. Rest'Last - 1));
   end Rust_Constant;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rest : constant String := Text_After ("Cargo.toml", "version = """);
   begin
      AUnit.Assertions.Assert
        (Rest'Length > 0
         and then Rest (Rest'First .. Rest'Last - 1) = RGI.Version,
         "Version must equal the version of Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Text_After ("src/error.rs", "Self::InvalidInput { name, reason } =>")
         /= "",
         "Rust text of InvalidInput not found");
      AUnit.Assertions.Assert
        (Ada.Strings.Fixed.Index
           (Text_After
              ("src/error.rs", "Self::InvalidInput { name, reason } =>"),
            """invalid input {name}: {reason}""")
         > 0,
         "Rust format of InvalidInput changed");
      AUnit.Assertions.Assert
        (Ada.Strings.Fixed.Index
           (Text_After ("src/error.rs", "Self::NoValue { reason } =>"),
            """no value: {reason}""")
         > 0,
         "Rust format of NoValue changed");
      AUnit.Assertions.Assert
        (RGI.Display (RGI.Invalid ("g", "x")) = "invalid input g: x",
         "InvalidInput text");
      AUnit.Assertions.Assert
        (RGI.Display (RGI.No_Value_Error ("r")) = "no value: r",
         "NoValue text");
      AUnit.Assertions.Assert
        (RGI.Display
           (RGI.Invalid ("out", "must hold at least one value per vertex"))
         = "invalid input out: must hold at least one value per vertex",
         "check_out text");
      AUnit.Assertions.Assert
        (RGI.Display (RGI.Overflow)
         = "no value: the result or an intermediate value does not fit the"
           & " integer type",
         "overflow text");
      AUnit.Assertions.Assert
        (Text_After ("src/error.rs", "no_value(""")
         = "the result or an intermediate value does not fit the integer "
           & "type"")",
         "Rust overflow text");
   end Test_Error_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      MV : constant Integer := Rust_Constant ("src/graph.rs", "MAX_VERTICES");
      MD : constant Integer :=
        Rust_Constant ("src/independence.rs", "MAX_DOMINATION_VERTICES");
      MT : constant Integer :=
        Rust_Constant ("src/poly.rs", "MAX_TUTTE_EDGES");
   begin
      AUnit.Assertions.Assert (RGI.Max_Vertices = MV, "MAX_VERTICES");
      AUnit.Assertions.Assert
        (RGI.Max_Domination_Vertices = MD, "MAX_DOMINATION_VERTICES");
      AUnit.Assertions.Assert (RGI.Max_Tutte_Edges = MT, "MAX_TUTTE_EDGES");
      AUnit.Assertions.Assert
        (RGI.Float_Library.Max_Vertices_Real = Float (MV),
         "Float MAX_VERTICES");
      AUnit.Assertions.Assert
        (RGI.Long_Float_Library.Max_Vertices_Real = Long_Float (MV),
         "Long_Float MAX_VERTICES");
      AUnit.Assertions.Assert
        (RGI.Long_Float_Library.From_F64 (Long_Float (MD)) = Long_Float (MD)
         and then RGI.Float_Library.From_F64 (Long_Float (MT)) = Float (MT),
         "a constant built from a Long_Float");
   end Test_Constants;

   --  Given generated tables, reading preserves Go row counts and columns.
   procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check (Name : String; Count : Natural);
      procedure Check (Name : String; Count : Natural) is
         Tab    : constant Fixtures.Table :=
           Fixtures.Read ("tests/fixtures/" & Name);
         Go_Tab : constant Fixtures.Table :=
           Fixtures.Read ("go/testdata/fixtures/" & Name);
      begin
         AUnit.Assertions.Assert
           (Natural (Tab.Rows.Length) = Count
            and then Tab.Rows.Length = Go_Tab.Rows.Length,
            "Go row count: " & Name);
         AUnit.Assertions.Assert
           (Fixtures.Column (Tab, "function") = 1, "named column");
      end Check;
   begin
      Check ("exact.tsv", 903);
      Check ("values.tsv", 212);
      Check ("values_f32.tsv", 212);
   end Test_Fixtures;

   --  Given a bad row, reading fails and names its physical line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F   : Ada.Text_IO.File_Type;
      Tab : Fixtures.Table;
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (F, "x");
      Ada.Text_IO.Close (F);
      begin
         Tab := Fixtures.Read ("target/ada/bad.tsv");
         AUnit.Assertions.Assert (Tab.Rows.Is_Empty, "bad row accepted");
      exception
         when E : Fixtures.Fixture_Error =>
            AUnit.Assertions.Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "line number missing");
      end;
   end Test_Bad_Row;

   --  Given Go helper inputs, both real types meet the replay bound.
   procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F renames RGI.Float_Library;
      package D renames RGI.Long_Float_Library;
   begin
      AUnit.Assertions.Assert
        (abs (D.Sqrt (2.0) - 1.4142135623730951) <= D.Epsilon,
         "Long_Float sqrt");
      AUnit.Assertions.Assert
        (abs (F.Sqrt (2.0) - Float (1.4142135623730951)) <= F.Epsilon,
         "Float sqrt");
      AUnit.Assertions.Assert
        (D.From_Usize (Interfaces.Unsigned_64'Last) = 4_294_967_295.0
         and then F.From_Usize (5) = 5.0
         and then D.From_U32 (7) = 7.0
         and then F.To_F64 (F.From_F64 (0.5)) = 0.5,
         "conversions and saturation");
      AUnit.Assertions.Assert
        (D.Absolute (-2.5) = 2.5
         and then F.Absolute (-0.0) = 0.0
         and then F.Is_Finite (1.0)
         and then Long_Float (D.Mantissa_Digits) = Fixtures.Number ("53")
         and then Long_Float (F.Mantissa_Digits) = Fixtures.Number ("24"),
         "absolute, finite and constants");
   end Test_Floats;

   --  Given special inputs, helpers preserve IEEE classification.
   procedure Test_Float_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package D renames RGI.Long_Float_Library;
      package F renames RGI.Float_Library;
   begin
      AUnit.Assertions.Assert
        (not D.Is_Finite (D.Sqrt (-1.0))
         and then not F.Is_Finite (F.Sqrt (-1.0)),
         "negative sqrt is NaN");
      AUnit.Assertions.Assert
        (not F.Is_Finite (F.From_F64 (Fixtures.Number ("inf")))
         and then not D.Is_Finite (D.Sqrt (Fixtures.Number ("NaN"))),
         "nonfinite conversions");
      for I in 0 .. 100 loop
         declare
            X : constant Long_Float := Long_Float (I);
         begin
            AUnit.Assertions.Assert
              (abs (D.Sqrt (X * X) - X) <= D.Epsilon * X
               and then abs (F.Sqrt (Float (X * X)) - Float (X))
                        <= F.Epsilon * Float (I),
               "square roots of squares");
         end;
      end loop;
   end Test_Float_Edges;

   function Round_Single (Text : String) return String;
   function Round_Single (Text : String) return String is
      Value : Ada.Strings.Unbounded.Unbounded_String;
   begin
      if Text = "-" then
         return Text;
      end if;
      for P of Fixtures.Split (Text, ';') loop
         if Ada.Strings.Unbounded.Length (Value) > 0 then
            Ada.Strings.Unbounded.Append (Value, ";");
         end if;
         Ada.Strings.Unbounded.Append
           (Value,
            Long_Float'Image (Long_Float (Float (Fixtures.Number (P)))));
      end loop;
      return Ada.Strings.Unbounded.To_String (Value);
   end Round_Single;

   --  Given fixture oracles, replay accepts them and rejects changed results.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab         : Fixtures.Table;
      Bad, Single : Boolean := False;
      Eps         : Long_Float := 0.0;
      R           : Fixtures.Report;
      Seen        : Fixtures.Strings.Vector;
      function Evaluate
        (Row : Fixtures.Strings.Vector) return Fixtures.Outcome;
      function Evaluate (Row : Fixtures.Strings.Vector) return Fixtures.Outcome
      is
         Want  : constant String := Fixtures.Field (Tab, Row, "error");
         Value : Ada.Strings.Unbounded.Unbounded_String;
         Fault : RGI.Error;
      begin
         if not Bad and then Want = "NoValue" then
            Fault := RGI.No_Value_Error ("test");
         elsif not Bad and then Want /= "-" then
            Fault := RGI.Invalid (Want (Want'First + 13 .. Want'Last), "test");
         else
            Value :=
              Ada.Strings.Unbounded.To_Unbounded_String
                ((if Bad
                  then "999999999"
                  elsif Single
                  then Round_Single (Fixtures.Field (Tab, Row, "o"))
                  else Fixtures.Field (Tab, Row, "o")));
         end if;
         return (Value => Value, Fault => Fault);
      end Evaluate;
   begin
      for File of Fixtures.Split ("exact.tsv;values.tsv;values_f32.tsv", ';')
      loop
         Single := File = "values_f32.tsv";
         Eps :=
           (if File = "exact.tsv"
            then 0.0
            elsif Single
            then Long_Float (RGI.Float_Library.Epsilon)
            else RGI.Long_Float_Library.Epsilon);
         Tab := Fixtures.Read ("tests/fixtures/" & File);
         Seen.Clear;
         for Row of Tab.Rows loop
            declare
               Name : constant String := Fixtures.Field (Tab, Row, "function");
            begin
               if not Seen.Contains (Name) then
                  Seen.Append (Name);
                  Bad := False;
                  R := Fixtures.Replay (Tab, Name, Evaluate'Access, Eps);
                  AUnit.Assertions.Assert
                    (R.Rows > 0 and then R.Failed_Rows = 0,
                     "oracle replay: " & File & " " & Name);
                  Bad := True;
                  R := Fixtures.Replay (Tab, Name, Evaluate'Access, Eps);
                  AUnit.Assertions.Assert (R.Failed_Rows > 0, "wrong result");
               end if;
            end;
         end loop;
         begin
            R := Fixtures.Replay (Tab, "missing", Evaluate'Access, Eps);
            AUnit.Assertions.Assert (R.Rows > 0, "missing function accepted");
         exception
            when Fixtures.Fixture_Error =>
               null;
         end;
      end loop;
   end Test_Replay;

   --  Given TSV edge fields and numeric tokens, preserve or reject them.
   procedure Test_Parsing (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F   : Ada.Text_IO.File_Type;
      Tab : Fixtures.Table;
      N   : Long_Float;
   begin
      AUnit.Assertions.Assert
        (Fixtures.Split ("a" & ASCII.HT, ASCII.HT).Last_Element = "",
         "empty trailing field");
      AUnit.Assertions.Assert
        (Fixtures.Values ("-")'Length = 0
         and then not RGI.Long_Float_Library.Is_Finite
                        (Fixtures.Number ("NaN"))
         and then not RGI.Long_Float_Library.Is_Finite
                        (Fixtures.Number ("-inf")),
         "absent and nonfinite");
      begin
         N := Fixtures.Number ("broken");
         AUnit.Assertions.Assert (N < 0.0, "bad number accepted");
      exception
         when Fixtures.Fixture_Error =>
            null;
      end;
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, "target/ada/empty.tsv");
      Ada.Text_IO.Put_Line (F, "# no header");
      Ada.Text_IO.Close (F);
      begin
         Tab := Fixtures.Read ("target/ada/empty.tsv");
         AUnit.Assertions.Assert
           (Tab.Columns.Is_Empty, "missing header accepted");
      exception
         when Fixtures.Fixture_Error =>
            null;
      end;
   end Test_Parsing;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Float_Edges'Access, "Float boundary cases");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Replay'Access,
         "Replay accepts oracles and rejects wrong values");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Parsing'Access, "TSV and number edge cases");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Fixtures'Access, "Fixture counts equal Go");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Access, "Bad row names its line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Floats'Access, "Float helper bounds");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Error_Texts'Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "Constants equal the Rust values");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Graph_Invariants");
   end Name;

end Graph_Tests;
