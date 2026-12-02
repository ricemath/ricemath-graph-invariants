Repair the domination change to meet the function budget without changing its planned behavior.
Read the repository rules and existing implementation, then reuse an existing oracle helper where appropriate.
Run the focused domination tests and the declared gate; record results here.
Combined the oracle route wrappers into references, removing one top-level function while retaining independent calculations and exact comparison.
The merged wrapper exceeded the complexity lint. Removed the command-line main wrapper instead; both oracle functions retain their original independent implementations.
Regenerated domination data is unchanged; focused tests pass in under one second. Function wrappers reduced from three to two; gate lint checks pass and full tests are running.
Finished: removed one function wrapper to meet the budget; generated data unchanged, focused domination tests pass, and tools/gate.sh ends with GATE GREEN.
