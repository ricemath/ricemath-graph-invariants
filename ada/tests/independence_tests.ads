with AUnit.Test_Cases;

package Independence_Tests
  with SPARK_Mode => Off
is
   pragma Elaborate_Body;
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding
   procedure Register_Tests (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Independence_Tests;
