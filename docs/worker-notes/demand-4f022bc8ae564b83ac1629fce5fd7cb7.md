I will read the plan and existing MATLAB binding, then add the checked example and user document.
I will build the Octave package only in temporary staging directories and test installation and loading.
I will keep changes to the task's named files, plus this required work record, and run the declared gate.
Read the binding, gate commands and package help; Octave and all MATLAB lint tools are available. Next I am adding failing documentation and isolated-package tests.
Added the failing tests first and implemented the example and external-only package staging. Initial package test exposed Octave default-list initialization outside the sandbox; I am isolating its configuration before package access.
The new documentation tests and isolated pkg install/load/uninstall test pass. The example output is captured from Octave, not typed. Next I am checking package contents, rejected in-tree staging, and the full gate.
