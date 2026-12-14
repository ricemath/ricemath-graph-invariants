Plan: rewrite wasm/js/README.md and docs/c-api.md with the page layout of the row; one section per function.
Plain words are copied from docs/pages/functions.md by a generator script kept outside the repo.
Examples are run through node and a C program, and their output is pasted in by the generator.
Tests: wasm/tests/readme.mjs (sections, examples) and capi/tests (new document test) are updated.
