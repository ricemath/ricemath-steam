# Worker notes demand-f81a49b5aede4c429abcfca1fd15c84a
Plan: add include list to Cargo.toml, target/ to .gitignore, gate step for cargo package list+size,
mjs tests, release.yml, checklist section; prove with cargo package + test in a copy.
- packaged copy: doc_examples fails 2 tests; inspecting
- test1 fails because cargo normalizes Cargo.toml (multi-line arrays) -> needs test change (forbidden); test2 needs linked docs/*.md + spec yaml; adding those, running --no-fail-fast
- gate step, release.yml, mjs tests written; running node tests
- 2026-12-07T18:31:44Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- 2026-12-07T18:32:44Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- 2026-12-07T18:33:45Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- 2026-12-07T18:34:46Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- 2026-12-07T18:35:46Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- 2026-12-07T18:36:47Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- 2026-12-07T18:37:47Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/worker-notes/demand-f81a49b5aede4c429abcfca1fd15c84a.md, tools/gate.sh.
- gate GREEN (108 files, 373784 bytes); packaged copy: 2 tests fail (doc_examples metadata, lint_standard), need test changes outside file set; wrote NEEDS_OWNER.json; final line
