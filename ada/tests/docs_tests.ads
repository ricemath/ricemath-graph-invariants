with AUnit.Test_Cases;

--  Tests of docs/ada.md: the example and the public functions.
--  They read the page and the example from the repository root.

package Docs_Tests
  with SPARK_Mode => Off
is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Docs_Tests;
