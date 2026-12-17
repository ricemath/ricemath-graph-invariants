with AUnit.Test_Cases;

--  Exact integer tests need no float arithmetic.

package Charpoly_Tests
  with SPARK_Mode => On
is
   pragma Elaborate_Body;
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Charpoly_Tests;
