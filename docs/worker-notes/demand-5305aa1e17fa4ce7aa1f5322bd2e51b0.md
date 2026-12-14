I will inspect the Perl docs, distribution tests, and workflow conventions for the scoped CPAN release change.
I will add a tag and manual workflow with isolated tarball testing and guarded publishing, then update install docs and the workflow check.
I will preserve existing project and task guardrails and avoid network, publishing, and fixture changes.
I will run focused Perl checks and the project gate, then record the result.
Workflow now tests the standalone tarball and scopes upload to perl-v tag pushes; docs and Perl workflow assertions are updated.
Next I will run the focused Perl syntax/test/lint checks and correct any workflow or formatting issues.
Focused Perl tests, perlcritic, and perltidy checks pass. The full gate has passed its workflow, package, fixture, spec, page, Rust format, and clippy stages; it is still running.
- 2026-12-14T19:12:43Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:13:46Z launcher: no commit for 61 s; 306 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
Cargo tests are taking longer than the earlier gate stages, with no failure output so far. I will let the required gate finish and inspect its final result.
- 2026-12-14T19:15:51Z launcher: no commit for 60 s; 431 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:16:52Z launcher: no commit for 60 s; 492 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:17:52Z launcher: no commit for 60 s; 552 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
The gate reached the npm packaging stage, where existing tests failed because npm tried to write its cache under the read-only home directory. I will rerun with its cache redirected to /tmp; I also made the publish job generate its Makefile before building the upload archive.
- 2026-12-14T19:20:24Z launcher: no commit for 60 s; 704 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:21:24Z launcher: no commit for 60 s; 765 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
With npm cache redirected, the gate passed the npm, wasm, Python, pyo3 and Go build/lint steps. It stopped at staticcheck because its default home cache is read-only; I will rerun with cache locations under /tmp.
- 2026-12-14T19:23:25Z launcher: no commit for 60 s; 885 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:24:26Z launcher: no commit for 60 s; 946 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:25:26Z launcher: no commit for 60 s; 1006 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:26:57Z launcher: no commit for 60 s; 1097 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
The gate passed Go checks and reached Perl tests. The new assertion exposed that its line matcher crossed newlines under `/s`; I narrowed it to horizontal whitespace, and the current run is finishing the remaining Perl suite against that updated file.
- 2026-12-14T19:28:28Z launcher: no commit for 60 s; 1188 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:29:28Z launcher: no commit for 60 s; 1248 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:30:28Z launcher: no commit for 60 s; 1308 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
The third gate run has cleared staticcheck and all earlier stages. Perl syntax, critic, tidy, and the new workflow test pass; the full Perl prove suite and tarball checks are finishing.
- 2026-12-14T19:32:00Z launcher: no commit for 60 s; 1400 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:33:00Z launcher: no commit for 60 s; 1460 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:34:02Z launcher: no commit for 60 s; 1522 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:35:03Z launcher: no commit for 60 s; 1583 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
The corrected full gate passed the Perl repository suite and is testing the freshly built tarball outside the checkout. The remaining command is the tarball's full make test run.
- 2026-12-14T19:37:05Z launcher: no commit for 60 s; 1705 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
- 2026-12-14T19:38:06Z launcher: no commit for 60 s; 1766 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-5305aa1e17fa4ce7aa1f5322bd2e51b0.md, perl/t/00-dist.t.
