I will select fixed-arithmetic scalar functions for a Rust-only batch API.
I will write tests first for lane parity, invalid inputs, and length errors.
I will keep scalar operation order and use stack chunks without allocation.
I will update specifications and required user pages, then run the project gate.
Selected B23 and saturation inverse pairs; tests first failed on absent exports. Added four APIs and a 64-lane stack kernel; focused fixture tests now run. Next: specifications, user pages, and gate.
