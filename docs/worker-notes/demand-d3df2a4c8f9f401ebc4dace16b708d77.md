Implement the Ada fixture reader, float helpers, and replay support.
Read the plan and existing Rust and Go helpers before choosing interfaces.
Write failing Ada tests first, then implement within ada/.
Run focused tests and the declared project gate; record results here.
Confirmed TSV schema, Rust O/T/P checks, and Go row loader; Ada tools and AUnit are installed. The current gate has no Ada step, so run the harness directly as well.
Added failing AUnit checks first, then wrote the tagged-number TSV reader, O/T/P replay, and generic float helpers. First build found one Ada style rule; fixed it and rerun focused checks.
