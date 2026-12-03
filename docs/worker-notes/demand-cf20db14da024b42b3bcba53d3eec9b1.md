Plan: port chromatic.rs and families.rs to Perl (Chromatic.pm, Families.pm), test perl/t/14-chromatic.t replaying fixture rows.
Then check which of the 18 functions lack a C export (capi/src/lib.rs) and add them per owner rule 1.
Uses Math::BigInt for u128 results; Poly.pm helpers for overflow checks.
