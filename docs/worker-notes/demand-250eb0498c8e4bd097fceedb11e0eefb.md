# COBOL binding notes

Intent: add a GnuCOBOL binding under cobol/ over capi/, with copybooks, CALL tests that replay fixtures, gate steps, and a user page.

cobc 3.2.0 is present. Next: read the C header, an existing language binding, gate.sh, and the user-page checker so the COBOL layout matches them.

DoD: every callable C function agrees with fixtures or the C result; rejected input returns a status and does not abort; tools/gate.sh ends GATE GREEN.
