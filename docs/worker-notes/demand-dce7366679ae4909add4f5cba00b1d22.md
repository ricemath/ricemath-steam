# Worker notes demand-dce7366679ae4909add4f5cba00b1d22

Plan: read AGENTS.md, the mutated functions in region3/select/region5/series; write tests in tests/mutants_2_region3_select.rs
(or #[cfg(test)] modules) that kill the 8 MISSED mutants; list equivalents and TIMEOUT analysis in docs/mutants/2-region3-select.md; run gate.
- min1: read code; prior doc 1-select-region3.md already argues most as equivalent; running cargo mutants in bg, probing wet_phases 465/469 to kill
- min3: cargo mutants run needs approval (denied in this session); working from the list by hand. Adding #[cfg(test)] module to src/select.rs
- min8: 469 killed by select::tests; 465 checked by hand: equivalent (same t bits at 0.000611213). Doc written; running gate next
- 2026-12-07T06:38:50Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:39:50Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:40:51Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:41:51Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:42:52Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:43:52Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:44:53Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:45:53Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:46:53Z launcher: no commit for 60 s; 664 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- 2026-12-07T06:47:53Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: docs/mutants/2-region3-select.md, docs/worker-notes/demand-dce7366679ae4909add4f5cba00b1d22.md, src/select.rs.
- min12: gate GREEN after doc-markdown fix; final: 1 killed (select 469), 7 equivalent, 3 timeouts documented (no iteration limit); cargo mutants rerun not possible in this session (approval denied)
