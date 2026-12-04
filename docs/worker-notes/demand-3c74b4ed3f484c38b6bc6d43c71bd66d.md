Continue the existing mutation-test implementation and preserve its acceptance criteria.
Read the repository plan and provenance before inspecting the retained gate findings.
Apply only the authorized include-cleaner fixes needed for the XLL gate.
Run focused Rust tests and the declared full gate, then record the result.
The continued checkout already uses stddef.h instead of the reported corecrt.h includes; focused graph/family tests pass. Checking the exact XLL lint invocation and full gate before deciding whether any further include fix is needed.
