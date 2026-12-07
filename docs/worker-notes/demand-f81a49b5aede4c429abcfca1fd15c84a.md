# Worker notes demand-f81a49b5aede4c429abcfca1fd15c84a
Plan: add include list to Cargo.toml, target/ to .gitignore, gate step for cargo package list+size,
mjs tests, release.yml, checklist section; prove with cargo package + test in a copy.
- packaged copy: doc_examples fails 2 tests; inspecting
- test1 fails because cargo normalizes Cargo.toml (multi-line arrays) -> needs test change (forbidden); test2 needs linked docs/*.md + spec yaml; adding those, running --no-fail-fast
- gate step, release.yml, mjs tests written; running node tests
