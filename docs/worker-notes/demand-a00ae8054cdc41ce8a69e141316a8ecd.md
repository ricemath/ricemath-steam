Plan: fix MSRV 1.85 breakages (src/bulk.rs:748 and any others the compiler finds), add rustup 1.85.0 check step to tools/gate.sh, CHANGELOG entry. Verify with focused cargo check if toolchain present.
bulk.rs:748 let-chain -> filter; rerunning msrv check
capi/src/pairs.rs:150 let-chain -> match; rerun
CHANGELOG added; running fmt, clippy, focused tests
- 2026-12-27T01:07:31Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: CHANGELOG.md, capi/src/pairs.rs, docs/worker-notes/demand-a00ae8054cdc41ce8a69e141316a8ecd.md, src/bulk.rs, tools/gate.sh.
verified: bulk.rs, pairs.rs, gate.sh, CHANGELOG all committed in interim snapshots; fmt ok, clippy ok, msrv check ok, capi tests ok. Final: commit
