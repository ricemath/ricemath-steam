Plan: fix MSRV 1.85 breakages (src/bulk.rs:748 and any others the compiler finds), add rustup 1.85.0 check step to tools/gate.sh, CHANGELOG entry. Verify with focused cargo check if toolchain present.
bulk.rs:748 let-chain -> filter; rerunning msrv check
capi/src/pairs.rs:150 let-chain -> match; rerun
CHANGELOG added; running fmt, clippy, focused tests
