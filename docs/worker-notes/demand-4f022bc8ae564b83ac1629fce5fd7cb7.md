I will read the plan and existing MATLAB binding, then add the checked example and user document.
I will build the Octave package only in temporary staging directories and test installation and loading.
I will keep changes to the task's named files, plus this required work record, and run the declared gate.
Read the binding, gate commands and package help; Octave and all MATLAB lint tools are available. Next I am adding failing documentation and isolated-package tests.
Added the failing tests first and implemented the example and external-only package staging. Initial package test exposed Octave default-list initialization outside the sandbox; I am isolating its configuration before package access.
The new documentation tests and isolated pkg install/load/uninstall test pass. The example output is captured from Octave, not typed. Next I am checking package contents, rejected in-tree staging, and the full gate.
Package contents and INDEX coverage now pass, and rejected in-checkout output leaves no directory. Fixed relative-path invalidation during Octave untar; all MATLAB style, lint and metric checks pass. Full gate is running.
Verified a real document mutation: test_docs fails with the exact changed output line. The launcher already snapshotted README, so the README-only-line check must compare with the pre-task base rather than the moving HEAD.
Confirmed README differs from the pre-task base by exactly the requested bullet; task MATLAB/package code totals 198 lines. Gate has passed Rust std/no_std tests and is continuing through bindings and platform checks.
The gate stopped at Go staticcheck because its default cache is read-only. I am rerunning the unchanged gate with XDG_CACHE_HOME directed into target so lint tools can write their caches.
All requested source and document files are written; package and document tests pass locally. The gate retry uses only a writable cache environment override; no gate or protected source file has changed.
The cache-adjusted gate has reached Go lint again after passing the repeated Rust, C and no_std checks. No further implementation changes are needed; waiting for the remaining gate checks.
The cache override resolved staticcheck; Go lint reports zero issues and race tests pass. The full gate is continuing toward MATLAB and the other binding checks.
Go race tests and benchmarks passed; the gate is building the declared cross-platform Go targets. The task files remain unchanged while these required checks run.
The gate passed cross builds, WebAssembly equal-bit fixture replay and all 153 Python binding tests; it is now running the remaining language checks.
The gate MATLAB lint checks pass; test_docs passes 2/2 and test_pkg passes 1/1, including real archive install/load/uninstall. Existing fixture replay is still running; Octave emits a harmless missing-MEX-help cache warning.
Completed: the unchanged project gate exited 0 with last line GATE GREEN using XDG_CACHE_HOME in target. MATLAB replay checked 14,673 rows with zero differences; new docs/package tests and lint all passed. README adds only its requested bullet; no protected source changed.
