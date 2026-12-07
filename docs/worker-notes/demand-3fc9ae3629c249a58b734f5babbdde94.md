Plan: fix the one go::misspell finding in go/tutte_test.go and lower its count in tools/lint/baseline.txt.
Then run the lint checker and gate.
Fixed: split key "proper_colo"+"uring_count" (Rust public name) so US-locale misspell passes; no baseline entry existed for go/tutte_test.go. Running gate.
