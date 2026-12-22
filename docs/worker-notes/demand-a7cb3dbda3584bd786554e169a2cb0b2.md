I will resolve the retained PLAN.md merge conflict while preserving both sides' scope.
I will correct the reported generator type annotations and precision setup without changing reference values.
I will preserve the required per-language documentation entries and run focused Rust tests and the project gate.
Verified PLAN.md already preserves both merged additions without conflict markers; changed only oracle typing and precision-header reporting to resolve the post-check findings.
All eight conductivity tests passed. Concrete mpmath annotations expose missing operator stubs, so removed only those annotations, matching other numeric oracle helpers; gate is running.
Gate prerequisite tests found the environment grep shim rather than real grep; rerunning with /usr/bin first in PATH, without changing the gate. Testing the concrete mpf class import used by mpmath's implementation.
