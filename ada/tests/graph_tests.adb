with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Graph_Invariants;
with Ricemath_Graph_Invariants.Float_Library;
with Ricemath_Graph_Invariants.Long_Float_Library;

package body Graph_Tests is

   package RGI renames Ricemath_Graph_Invariants;

   function Text_After (File, Marker : String) return String;
   function Rust_Constant (File, Const : String) return Integer;
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  Returns the text after Marker on the first line of File that has it.
   function Text_After (File, Marker : String) return String is
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, File);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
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
      MV : constant Integer :=
        Rust_Constant ("src/graph.rs", "MAX_VERTICES");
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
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
