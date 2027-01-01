I will inspect the release workflow and its prerequisite regression test against the declared source head.
I will restore the test file if it contains changes outside the task's authorized assertion/count update.
I will run the focused Node gate prerequisite test, then inspect the resulting diff and record evidence.
Updated the existing workflow prerequisite check with the new action count, condition count, pin/order/package validation, and missing-step regression case.
`node --test .github/workflows/gate-prerequisites.mjs` passed (149 tests); `nice -n 10 cargo test --offline --locked -j 2 --test release_semver_step` passed (2 tests).
Next I am checking the final scoped diff and status; I did not run the whole gate because the task runner explicitly forbids it here.
Final review: the release step is commit-pinned and ordered before packaging; the existing prerequisite test now checks its pin, package, position, count changes, and missing-step failure. `git diff --check` passed. The full gate remains for the factory merge checks as instructed.
