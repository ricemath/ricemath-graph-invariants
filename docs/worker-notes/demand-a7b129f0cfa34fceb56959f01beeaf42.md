I will inspect the package workflows, NOTICE copies, and gate checks for the licence-text task.
I will implement the generator and package propagation within the assigned paths.
I will run targeted checks for the generator and affected packaging scripts instead of the full gate.
I will keep this note current as I check behavior and adjust the changes.
The merged base already adds the NOTICE generator and generated crate licence section, but its lint has one formatting issue and NOTICE’s libm summary is still incorrect. I am adding package equality checks, syncing tracked copies, wiring the generator into the gate, and making source-package builds exclude Python-side licence copies while maturin runs.
The gate now checks generated NOTICE freshness and tracked Go/Python copies; wheel and npm tests compare packaged licence bytes with the root copies. The wheel workflow refreshes all three files before each wheel build, and the sdist workflow temporarily moves them out of python/ so maturin takes the root files.
The first npm package test attempt hit the sandbox’s read-only default npm cache; rerunning with npm_config_cache under /tmp passed all 4 Node tests, including exact LICENSE/NOTICE equality from the installed tarball. Next I am validating wheel workflow structure, Python metadata, and packaging output.
