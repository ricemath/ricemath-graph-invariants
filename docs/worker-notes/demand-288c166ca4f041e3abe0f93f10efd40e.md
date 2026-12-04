Implement the 29 Excel wrappers and fixture replay within the named Excel files.
Write the replay tests first and verify that the base fails.
Replay f64 results bit for bit, then run formatting, lint, and the project gate.
Wrote replay tests first; native stream covers original functions, so supplemental tables also exercise all new bindings.
Replay passes: 441 native R rows and 992 exact/supplemental rows; strict lint identified template formatting and redundant conditionals, now corrected.
All seven Excel tests, strict TypeScript, eslint, and prettier pass; the full project gate is running.
