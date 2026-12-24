Plan: add _u wasm exports calling Rust _u fns; JS wrapper accepts {value,stdDev}; d.ts overloads; docs; tests as Node/Rust. Inspecting wasm/src/lib.rs and src/*_u.rs first.
- 2026-12-24T07:41:06Z launcher: no commit for 61 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-0eaaa87f52c546aeb8985b2e69c1e8f9.md.
wrote call_u in wasm/src/lib.rs; next cargo build, then JS wrapper
- 2026-12-24T07:42:44Z launcher: no commit for 65 s; 191 s elapsed. Files changed so far: docs/worker-notes/demand-0eaaa87f52c546aeb8985b2e69c1e8f9.md, wasm/src/lib.rs.
