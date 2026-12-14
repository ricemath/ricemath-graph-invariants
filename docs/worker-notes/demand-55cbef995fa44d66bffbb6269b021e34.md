I will make the Perl CPAN distribution self-contained without changing graph algorithms.
I will first add packaging assertions that expose the current version and metadata gaps.
I will bundle the generated fixtures unchanged and test an unpacked tarball outside the checkout.
I will run the declared project gate and record its result.
The new strict-version and bundled-fixture checks failed as expected. I found nine extension tables also needed by replay tests; I copied all fixtures unchanged and updated their readers.
Strict versions, CPAN metadata, package documents, fixture copies, repository-only skips, and the gate smoke check are implemented. The Perl suite and lint checks are running now.
