Plan: add tools/third_party_notices.py from the row, run --write, add gate --check step, fix libm licence line, copy NOTICE to go/fortran, copy licence files into python/ for wheel, check npm/C NOTICE. Recording progress here.
- wrote tools/third_party_notices.py; next: run --write
- edited NOTICE libm, pyproject, wheels.yml, gate (notices step), go/NOTICE, gitignore; next: fix libm wording, verify tool --check and go test
- CHANGELOG done; checks passed: notices --check, go licence test. next: commit
