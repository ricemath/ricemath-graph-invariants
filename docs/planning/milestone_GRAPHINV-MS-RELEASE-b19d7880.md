# Milestone GRAPHINV-MS-RELEASE-b19d7880: Release: the next version

- GRAPHINV-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | 5ad8649568862ed525be85414a94b3ffc602958d
- GRAPHINV-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-graph-invariants: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | 9580009f9e358c49034b146d11288bdf2d143433
- GRAPHINV-PYTHON-PYO3-PYRMGRAPHINVARIANTS | Python pyrmgraphinvariants by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - GRAPHINV-PYTHON-PYO3-PYRMGRAPHINVARIANTS-1 | pyo3 package python/pyo3 with module pyrmgraphinvariants._native_pyo3 and the exception classes of _errors.py | db52b052080a29cfbf9792a461b5f9ab0a5375b5
    - GRAPHINV-PYTHON-WHEEL-PYRMGRAPHINVARIANTS | Python wheel pyrmgraphinvariants: the Rust C library inside a platform wheel, import package pyrmgraphinvariants, gate step, wheel workflow | 61642deb269835680d6ff64f93f31dcc988f2aa9
  - GRAPHINV-PYTHON-PYO3-PYRMGRAPHINVARIANTS-2 | pyo3 module: every public ctypes function with the same names, parameters and defaults, grouped by source module | d551768dc0ca7706bac5de8e77642cdf103cdd94
  - GRAPHINV-PYTHON-PYO3-PYRMGRAPHINVARIANTS-3 | pyo3 replay, import switch, stubs, maturin wheel with workflow and gate step, and docs/python.md | 09a82e2f7748594354c0460348f64df702b2f1d3
- GRAPHINV-README-PROGRESS-20261207-0721 | Update factory progress in README | 290f208fcc5bb97266d570b4c95272bf1407e504
- GRAPHINV-SVERIF-4-RECHECK-3 | Graphinv SVERIF recheck 3: check the open findings again after the fix rows, write the new grade and the next follow-ups | a308c35b572485803e5e545e7f37739dc3fef108
  - GRAPHINV-SVERIF-FIX-R3-1-CORE-ERROR-CHARPOLY-SPECTRA | Prove the core error, charpoly and spectrum limit statements | 87fd96067f1763c12664f197c87409b1ab9334b5
  - GRAPHINV-SVERIF-FIX-R3-2-CGO-EXTENSION-REPLAY | Replay the extension functions through cgo against the oracle | 315922cc371325445db3272f009ed08b68ca6f09
  - GRAPHINV-SVERIF-FIX-R3-4-BINDING-EXAMPLE-CENSUS | Run one example for every public member of each binding | 2ebd1c51bcbe12ae06a931a03fac6661a247e561
