with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with GNAT.OS_Lib;
with Graph_Tests;
with Charpoly_Tests;
with Families_Tests;
with Independence_Tests;
with Trees_Tests;
with Docs_Tests;
with Chromatic_Tests;
with Spectrum_Tests;
with Coverage_Tests;

procedure Test_Runner is
   use type AUnit.Status;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      --  The AUnit API takes an anonymous access type here.
      pragma
        Warnings
          (Off,
           "-gnatw_a",
           Reason => "AUnit takes an anonymous access parameter");
      Result.Add_Test (new Graph_Tests.Test_Case);
      Result.Add_Test (new Charpoly_Tests.Test_Case);
      Result.Add_Test (new Families_Tests.Test_Case);
      Result.Add_Test (new Independence_Tests.Test_Case);
      Result.Add_Test (new Trees_Tests.Test_Case);
      Result.Add_Test (new Docs_Tests.Test_Case);
      Result.Add_Test (new Chromatic_Tests.Test_Case);
      Result.Add_Test (new Spectrum_Tests.Test_Case);
      Result.Add_Test (new Coverage_Tests.Test_Case);
      pragma Warnings (On, "-gnatw_a");
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   --  The gate needs a non-zero exit code when a test fails.
   if Status = AUnit.Success then
      GNAT.OS_Lib.OS_Exit (0);
   else
      GNAT.OS_Lib.OS_Exit (1);
   end if;
end Test_Runner;
