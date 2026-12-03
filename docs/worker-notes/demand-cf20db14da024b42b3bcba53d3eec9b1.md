Plan: port chromatic.rs and families.rs to Perl (Chromatic.pm, Families.pm), test perl/t/14-chromatic.t replaying fixture rows.
Then check which of the 18 functions lack a C export (capi/src/lib.rs) and add them per owner rule 1.
Uses Math::BigInt for u128 results; Poly.pm helpers for overflow checks.
- 2026-12-03T16:49:51Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-cf20db14da024b42b3bcba53d3eec9b1.md, perl/MANIFEST, perl/lib/Math/RiceMath/GraphInvariants.pm, perl/lib/Math/RiceMath/GraphInvariants/Chromatic.pm, perl/lib/Math/RiceMath/GraphInvariants/Families.pm, perl/t/14-chromatic.t.
- 2026-12-03T16:50:52Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-cf20db14da024b42b3bcba53d3eec9b1.md, perl/MANIFEST, perl/lib/Math/RiceMath/GraphInvariants.pm, perl/lib/Math/RiceMath/GraphInvariants/Chromatic.pm, perl/lib/Math/RiceMath/GraphInvariants/Families.pm, perl/t/14-chromatic.t.
