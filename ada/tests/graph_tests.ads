with AUnit.Test_Cases;

--  Tests of the crate: version, error texts and public constants.
--  They read Cargo.toml and src/ from the repository root.

package Graph_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Graph_Tests;
