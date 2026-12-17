# COBOL binding notes

Intent: add a GnuCOBOL binding under cobol/ over capi/, with copybooks, CALL tests that replay fixtures, gate steps, and a user page.

cobc 3.2.0 is present. Next: read the C header, an existing language binding, gate.sh, and the user-page checker so the COBOL layout matches them.

DoD: every callable C function agrees with fixtures or the C result; rejected input returns a status and does not abort; tools/gate.sh ends GATE GREEN.

Header has 108 exports and no function-pointer argument. Fixtures cover the original exact and spectrum functions; later exports will be compared with the C result. Next: copybooks, then a COBOL size probe, then the calls.
- 2026-12-17T21:11:01Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:12:02Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:13:03Z launcher: no commit for 60 s; 245 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:14:05Z launcher: no commit for 60 s; 307 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:15:06Z launcher: no commit for 60 s; 367 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:16:07Z launcher: no commit for 60 s; 429 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:17:08Z launcher: no commit for 60 s; 490 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:18:09Z launcher: no commit for 60 s; 551 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:19:11Z launcher: no commit for 60 s; 612 s elapsed. Files changed so far: docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:21:44Z launcher: no commit for 60 s; 765 s elapsed. Files changed so far: cobol/copy/rm-const.cpy, cobol/copy/rm-types.cpy, docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
- 2026-12-17T21:22:44Z launcher: no commit for 60 s; 826 s elapsed. Files changed so far: cobol/copy/rm-const.cpy, cobol/copy/rm-types.cpy, docs/worker-notes/demand-250eb0498c8e4bd097fceedb11e0eefb.md.
