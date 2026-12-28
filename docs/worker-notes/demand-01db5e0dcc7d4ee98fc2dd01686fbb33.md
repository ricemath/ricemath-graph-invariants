Plan: write tools/gen_swift.py, swift package, gate.sh, tests, README. Mirror kotlin/java pattern.
- 2026-12-28T02:10:02Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-01db5e0dcc7d4ee98fc2dd01686fbb33.md.
turn ~8: read models; writing tools/gen_swift.py (header parse -> Invariants.swift, tests Dispatch.swift, page table), hand-written Support.swift, tests, gate.sh, README
turn ~18: generator, Support.swift, tests, README written; Swift sources compile; now cargo build + swift test + gate.sh
