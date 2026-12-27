# Worker notes: STEAM-SOURCE-PACKAGE-JOB-HAS-NO-SECOND-LICENCE
- Base sdist job in wheels.yml already has no licence copy; only missing piece is tools/python/build_sdist.sh.
- Plan: add build_sdist.sh (move the 3 licence files out of python/, run maturin sdist, restore in EXIT trap).
- Workflow sdist job calls the script; gate calls it too; add tests/build_sdist_script.rs (script + workflow scan).
- script, workflow, gate step, tests/build_sdist_script.rs written; running focused test
- committed; running lint_standard + workflow test
- last: committed 0141a5e6; tests 3/3 pass; lint_standard pass; full gate not run. Done.
