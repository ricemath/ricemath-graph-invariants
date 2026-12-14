I will inspect the Perl docs, distribution tests, and workflow conventions for the scoped CPAN release change.
I will add a tag and manual workflow with isolated tarball testing and guarded publishing, then update install docs and the workflow check.
I will preserve existing project and task guardrails and avoid network, publishing, and fixture changes.
I will run focused Perl checks and the project gate, then record the result.
Workflow now tests the standalone tarball and scopes upload to perl-v tag pushes; docs and Perl workflow assertions are updated.
Next I will run the focused Perl syntax/test/lint checks and correct any workflow or formatting issues.
Focused Perl tests, perlcritic, and perltidy checks pass. The full gate has passed its workflow, package, fixture, spec, page, Rust format, and clippy stages; it is still running.
