# Worker notes demand-dce7366679ae4909add4f5cba00b1d22

Plan: read AGENTS.md, the mutated functions in region3/select/region5/series; write tests in tests/mutants_2_region3_select.rs
(or #[cfg(test)] modules) that kill the 8 MISSED mutants; list equivalents and TIMEOUT analysis in docs/mutants/2-region3-select.md; run gate.
- min1: read code; prior doc 1-select-region3.md already argues most as equivalent; running cargo mutants in bg, probing wet_phases 465/469 to kill
