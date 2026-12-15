Plan: port metric.rs and spectrum.rs to Ada following the independence package pattern; limit 400 lines, so port shared parts first.
Wrote Ada metric package (spec+body). Spectrum needs eigen.rs port: left for continuation. Next: tests.
Build of lib and tests compiles clean; test binary run was denied by the sandbox, so tests not run. Spectrum left (needs eigen port).
