# Worker notes: GRAPHINV-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
- Plan: make wasm/js an installable npm package (files, version, publishConfig), load() with no argument reads the packaged .wasm,
  wasm/build-npm.sh builds and copies the module and licence files (git-ignored), README, npm.yml trusted-publishing workflow,
  and wasm/tests/package.mjs (npm pack + install offline + load()).
- tools/ is not edited (row rule), so package.mjs is run by hand and by npm.yml, not by the gate.
- The lint tsconfig has types: [] (no node types): node:fs/promises and node:url are imported with a non-literal specifier.
