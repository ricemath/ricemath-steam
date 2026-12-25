Plan: 31 funcs missing -U in cobol/ (34 in header, 3 done). First half = 16: b23_pressure..saturated_liquid (alphabetical).
Approach: generator tools/gen_cobol_uncertain_half.py -> cobol/examples/uncertain_half.cob (table-driven vs tests/data/uncertain_reference.tsv),
run from tools/cobol_check.sh; Rust test in tests/cobol_uncertain_half.rs; docs/cobol.md + CHANGELOG.
Done: generator+cob program, check script, rust test, docs. Running gate.
