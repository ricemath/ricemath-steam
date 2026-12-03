Continue retained Perl FFI implementation; preserve its API and acceptance tests.
Check repository rules, then reproduce formatting and dependency failures.
Fix authorized gate issues and run focused Perl tests plus the full project gate.
Verified the retained loader uses lazy FFI loading; this environment lacks FFI::Platypus, Test2::V0 and Perl lint tools. Checking gate handling and retained formatting.
Located Perl dependencies and lint tools in the existing local Perl installation. Reproduced the exact retained perltidy failure; applied its formatting to Steam.pm. Full gate running.
Applied perltidy output exactly; Perl::Critic passes all four implementation/test files. Focused prove is queued behind the initial workspace build.
Focused prove exposed two failing assertions: the missing-library test ran after load() cached its handle. Moved path checks before first load, preserving both missing-path and fallback assertions.
