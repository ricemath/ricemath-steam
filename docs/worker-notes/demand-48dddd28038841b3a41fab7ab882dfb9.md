# Worker notes: lint fixes for the user-text check

- Plan: fix the post-check findings only. Rewrite tools/check_user_text.py (no shebang, f-strings, startswith tuple, split collect() to cut complexity, list comprehensions).
- Fix src/conductivity_critical.rs line 4: wrap file names in backticks (clippy doc_markdown).
- Then run python3 -I tools/check_user_text.py --self-test and the check, and cargo clippy on the crate if quick.
- Done: self-test passes (8 cases); clippy with doc_markdown reports no issues. Committing now.
