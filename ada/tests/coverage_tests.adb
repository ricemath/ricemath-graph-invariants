with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;

--  Coverage: every C function of capi/include/ricemath_graphinv.h must be
--  in the Ada folder, by name (underscores ignored, case ignored), or be
--  in the list of exceptions below with a reason.

package body Coverage_Tests
  with SPARK_Mode => Off
is
   use Fixtures.Strings;
   use Ada.Strings.Unbounded;

   Header     : constant String := "capi/include/ricemath_graphinv.h";
   Source_Dir : constant String := "ada/src";
   Prefix     : constant String := "rm_graphinv_";
   F32_Tail   : constant String := "_f32";

   procedure Header_Names_Found (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Copy_Without_Function
     (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Read_File (Path : String) return String;
   function Read_File (Path : String) return String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File));
         Append (Result, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read_File;

   function Ends (Text, Tail : String) return Boolean;
   function Ends (Text, Tail : String) return Boolean is
     (Text'Length >= Tail'Length
      and then Text (Text'Last - Tail'Length + 1 .. Text'Last) = Tail);

   function Is_Name_Char (C : Character) return Boolean;
   function Is_Name_Char (C : Character) return Boolean is
     (C in 'a' .. 'z' | '0' .. '9' | '_');

   --  The C names after the prefix that are followed by "(", without the
   --  "_f32" forms (those are the same functions with another ABI name).
   function Header_Names (Text : String) return Vector;
   function Header_Names (Text : String) return Vector is
      Result : Vector;
      Pos    : Natural := Text'First;
      Found  : Natural;
   begin
      loop
         Found := Ada.Strings.Fixed.Index (Text (Pos .. Text'Last), Prefix);
         exit when Found = 0;
         declare
            Stop : Natural := Found + Prefix'Length;
         begin
            while Stop <= Text'Last and then Is_Name_Char (Text (Stop)) loop
               Stop := Stop + 1;
            end loop;
            declare
               Name : constant String :=
                 Text (Found + Prefix'Length .. Stop - 1);
            begin
               if Stop <= Text'Last
                 and then Text (Stop) = '('
                 and then not Ends (Name, F32_Tail)
                 and then not Result.Contains (Name)
               then
                  Result.Append (Name);
               end if;
            end;
            Pos := Stop;
         end;
      end loop;
      return Result;
   end Header_Names;

   function Squeeze (Text : String) return String;
   function Squeeze (Text : String) return String is
      Result : String (1 .. Text'Length);
      Last   : Natural := 0;
   begin
      for C of Text loop
         if C /= '_' then
            Last := Last + 1;
            Result (Last) := Ada.Characters.Handling.To_Lower (C);
         end if;
      end loop;
      return Result (1 .. Last);
   end Squeeze;

   --  Reasons for the names that the Ada folder does not have by name.
   function Reason (Name : String) return String;
   function Reason (Name : String) return String is
   begin
      if Name'Length > 6
        and then Name (Name'First .. Name'First + 5) = "graph_"
      then
         return "graph builder by name; not an invariant, and the Ada"
           & " graph type is built from the text form of the fixtures";
      elsif Name = "error_kind" or else Name = "error_kind_name" then
         return "C integer error code helper; Ada reports an Error value"
           & " with a Kind and an Image instead";
      else
         return "";
      end if;
   end Reason;

   --  The names with no function in the squeezed source text.
   function Missing (Names : Vector; Squeezed_Source : String) return Vector;
   function Missing (Names : Vector; Squeezed_Source : String) return Vector
   is
      Result : Vector;
   begin
      for Name of Names loop
         if Reason (Name) = ""
           and then Ada.Strings.Fixed.Index
             (Squeezed_Source, Squeeze (Name)) = 0
         then
            Result.Append (Name);
         end if;
      end loop;
      return Result;
   end Missing;

   function Join (Names : Vector) return String;
   function Join (Names : Vector) return String is
      Result : Unbounded_String;
   begin
      for Name of Names loop
         if Length (Result) > 0 then
            Append (Result, ", ");
         end if;
         Append (Result, Name);
      end loop;
      return To_String (Result);
   end Join;

   --  All Ada sources of the folder, squeezed.
   function Squeezed_Source return String;
   function Squeezed_Source return String is
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Text   : Unbounded_String;
   begin
      Ada.Directories.Start_Search
        (Search,
         Source_Dir,
         "",
         [Ada.Directories.Ordinary_File => True, others => False]);
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            Name : constant String := Ada.Directories.Simple_Name (Item);
         begin
            if Ends (Name, ".ads") or else Ends (Name, ".adb") then
               Append
                 (Text,
                  Read_File (Ada.Directories.Compose (Source_Dir, Name)));
            end if;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      return Squeeze (To_String (Text));
   end Squeezed_Source;

   procedure Header_Names_Found (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Names   : constant Vector := Header_Names (Read_File (Header));
      Missing_Names : constant Vector :=
        Missing (Names, Squeezed_Source);
   begin
      --  Given the C header and the Ada folder, when each C function name
      --  is looked up, then each is in the folder or has a reason.
      Assert (Natural (Names.Length) > 50, "header read: too few names");
      Assert
        (Missing_Names.Is_Empty,
         "Ada folder lacks: " & Join (Missing_Names));
   end Header_Names_Found;

   procedure Copy_Without_Function
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Names   : constant Vector := Header_Names (Read_File (Header));
      Source  : constant String := Squeezed_Source;
      Without : Unbounded_String := To_Unbounded_String (Source);
      Word    : constant String := "flowpolynomial";
      P       : Natural := Ada.Strings.Fixed.Index (Source, Word);
      Missing_Names : Vector;
   begin
      --  Given a copy of the Ada folder with flow_polynomial taken out, when
      --  the coverage test runs, then it fails and names flow_polynomial.
      while P > 0 loop
         Delete (Without, P, P + Word'Length - 1);
         P := Ada.Strings.Fixed.Index (To_String (Without), Word);
      end loop;
      Missing_Names := Missing (Names, To_String (Without));
      Assert
        (Missing_Names.Contains ("flow_polynomial"),
         "a copy without flow_polynomial must name it, got: "
         & Join (Missing_Names));
   end Copy_Without_Function;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Header_Names_Found'Access,
         "Given the C header and the Ada folder, function names");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Copy_Without_Function'Access,
         "Given a copy without flow_polynomial, coverage names it");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada coverage of the C header");
   end Name;
end Coverage_Tests;
