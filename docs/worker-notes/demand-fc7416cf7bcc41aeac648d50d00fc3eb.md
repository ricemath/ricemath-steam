Plan: add wasm/examples/fixture_results.rs, wasm/tests/check-types.mjs, wasm/tests/replay.mjs, a gate step in tools/gate.sh and a docs/wasm.md section.
Done: the native example runs and prints 14673 R lines plus END (checked with cargo). The two Node scripts, the gate step and the docs section are written.
Not done: this machine has no wasm32-unknown-unknown target, and node and rustup calls need approval, so the scripts never ran against a module, the two failure tries of step 6 were not made, and tools/gate.sh was not run.
