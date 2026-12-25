# Worker notes: STEAM-USER-PAGES-HAVE-NO-INTERNAL-TEXT

- Plan: remove task names, "plan row" and private file words from user-facing text (src/ doc comments, spec citation fields, language pages).
- Add tools/check_user_text.py with a self-test and a gate.sh step.
- Run only the focused checks (the new script self-test, cargo test for by_name); not the whole gate.
- Started: line 3 of src/by_name.rs holds the row name.
