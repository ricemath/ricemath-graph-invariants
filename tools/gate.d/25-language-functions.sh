step "Language functions: C header parity, removed-function detection and regression tests"
ruff check --config tools/lint/ruff.toml tools/check_language_functions.py
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo test --offline --locked -j 2 --test language_functions
step "Language functions: C exports match the header after the C shared library build"
python3 -I tools/check_language_functions.py --exports target/release/libricemath_graph_invariants_capi.so
