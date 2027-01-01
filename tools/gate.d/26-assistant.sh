step "Assistant descriptions: an entry and a true example for each function, word search finds the questions"
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
PYTHONPATH=python RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/libricemath_graph_invariants_capi.so" python3 tools/check_assistant.py pyrmathgraphinvariants --self-test
PYTHONPATH=python RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/libricemath_graph_invariants_capi.so" python3 tools/check_assistant.py pyrmathgraphinvariants
