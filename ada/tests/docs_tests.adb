with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases.Registration;
with Doc_Example;
with Fixtures;

package body Docs_Tests
  with SPARK_Mode => Off
is
   use Fixtures.Strings;

   Page : constant String := "docs/ada.md";

   procedure Code_Block (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Output_Block (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Functions_Listed (T : in out AUnit.Test_Cases.Test_Case'Class);

   function Lines (Path : String) return Fixtures.Strings.Vector;
   function Lines (Path : String) return Fixtures.Strings.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Fixtures.Strings.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Lines;

   --  The lines after the line Marker, up to the next fence line.
   function Block
     (Text : Fixtures.Strings.Vector; Marker : String)
      return Fixtures.Strings.Vector;
   function Block
     (Text : Fixtures.Strings.Vector; Marker : String)
      return Fixtures.Strings.Vector
   is
      Result  : Fixtures.Strings.Vector;
      Started : Boolean := False;
   begin
      for Line of Text loop
         if Started then
            exit when Line = "```";
            Result.Append (Line);
         elsif Line = Marker then
            Started := True;
         end if;
      end loop;
      return Result;
   end Block;

   --  Fail with the number and text of the first line that differs.
   procedure Compare
     (Want, Got : Fixtures.Strings.Vector; What : String);
   procedure Compare
     (Want, Got : Fixtures.Strings.Vector; What : String) is
   begin
      for I in 1 .. Natural'Max (Natural (Want.Length), Natural (Got.Length))
      loop
         declare
            W : constant String :=
              (if I <= Natural (Want.Length) then Want.Element (I) else "");
            G : constant String :=
              (if I <= Natural (Got.Length) then Got.Element (I) else "");
         begin
            Assert
              (W = G,
               What & " line" & I'Image & ": page has '" & G & "', want '"
               & W & "'");
         end;
      end loop;
   end Compare;

   procedure Code_Block (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare
        (Lines ("ada/examples/doc_example.adb"),
         Block (Lines (Page), "```ada"),
         "example code");
   end Code_Block;

   procedure Output_Block (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Want : constant Fixtures.Strings.Vector :=
        Fixtures.Split (Doc_Example.Output, Ada.Characters.Latin_1.LF);
      Trimmed : Fixtures.Strings.Vector;
   begin
      for Line of Want loop
         if Line /= "" then
            Trimmed.Append (Line);
         end if;
      end loop;
      Compare
        (Trimmed,
         Block
           (Lines (Page),
            "```text"),
         "example output");
   end Output_Block;

   --  Each function or procedure of a child package spec is on the page.
   procedure Functions_Listed (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ada.Directories;
      Text   : constant Fixtures.Strings.Vector := Lines (Page);
      Search : Search_Type;
      Item   : Directory_Entry_Type;
      Seen   : Natural := 0;

      type String_Access is access constant String;
      Function_Key  : aliased constant String := "   function ";
      Procedure_Key : aliased constant String := "   procedure ";
      Keywords : constant array (1 .. 2) of String_Access :=
        [Function_Key'Access, Procedure_Key'Access];

      function On_Page (Name : String) return Boolean;
      function On_Page (Name : String) return Boolean is
      begin
         for Line of Text loop
            if Ada.Strings.Fixed.Index (Line, Name & " (") > 0 then
               return True;
            end if;
         end loop;
         return False;
      end On_Page;

      procedure Check (Line, Keyword : String);
      procedure Check (Line, Keyword : String) is
         Skip : constant Natural := Keyword'Length;
      begin
         if Line'Length <= Skip
           or else Line (Line'First .. Line'First + Skip - 1) /= Keyword
         then
            return;
         end if;
         declare
            Rest : constant String := Line (Line'First + Skip .. Line'Last);
            Stop : constant Natural := Ada.Strings.Fixed.Index (Rest, " ");
            Name : constant String :=
              (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
         begin
            if Name /= "" and then Name (Name'Last) /= ';' then
               Seen := Seen + 1;
               Assert (On_Page (Name), "docs/ada.md has no call for " & Name);
            end if;
         end;
      end Check;
   begin
      Start_Search (Search, "ada/src", "*-*.ads");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Item);
         declare
            Spec : constant Fixtures.Strings.Vector :=
              Lines (Full_Name (Item));
         begin
            for Line of Spec loop
               for K in Keywords'Range loop
                  Check (Line, Keywords (K).all);
               end loop;
            end loop;
         end;
      end loop;
      End_Search (Search);
      Assert (Seen > 30, "too few public functions found:" & Seen'Image);
   end Functions_Listed;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Code_Block'Access, "docs/ada.md example code");
      Register_Routine (T, Output_Block'Access, "docs/ada.md example output");
      Register_Routine
        (T, Functions_Listed'Access, "docs/ada.md lists each function");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Docs");
   end Name;

end Docs_Tests;
