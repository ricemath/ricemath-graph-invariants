I will inspect the Python error types and gate wiring, then address the requested post-check findings with the smallest behavioral-neutral edit.
I will check repository constraints before editing and avoid the full gate because its measured runtime exceeds the session budget.
I will run focused checks for the changed Python files and document any unavailable gate step.
The two explicit instance annotations now sit with their assignments. Ruff passed and pyright verifytypes reports 103/103 known public symbols; the first pytest collection lacked the native library, so I am building the C API library before rerunning that focused test.
The focused Python error suite passes (5 tests), and the diff check is clean. The Vulture executable is not installed here; the flagged values remain explicitly typed at their instance assignments. Work is complete with the focused checks recorded.
