with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Graph_Tests;

procedure Test_Runner is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      --  The AUnit API takes an anonymous access type here.
      pragma Warnings (Off, "-gnatw_a");
      Result.Add_Test (new Graph_Tests.Test_Case);
      pragma Warnings (On, "-gnatw_a");
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
