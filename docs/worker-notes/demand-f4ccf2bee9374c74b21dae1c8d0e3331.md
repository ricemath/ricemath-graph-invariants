Implement the lint standard v1 work packet without changing the task plan.
Read repository rules and inspect existing lint configuration before editing.
Preserve mathematical results, fixtures, dependencies, and public API behavior.
Run the lint checker self-test and full project gate; record results here.
- 2026-12-03T05:56:29Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-f4ccf2bee9374c74b21dae1c8d0e3331.md.
Existing configuration and baseline already match v1; initial checker and self-test pass (6 exceptions).
Reproduced an R3 gap: a second allow/expect inside one cfg_attr is missed; fix parsing and add self-test cases. Full gate is running.
Parser now checks every nested cfg_attr child and ignores quoted reason text; five parser regression cases pass. Ruff fixed two quote-style findings; existing S603 baseline remains unchanged.
Focused checker and self-test pass; baseline remains 6. Initial gate has passed lint steps and workspace fixture tests so far.
Added tests/lint_standard.rs to prove the reproduced parser failure through a Rust integration test; it waits for the gate's build lock. Workspace fixtures and validation report passed unchanged; no_std verification is running.
