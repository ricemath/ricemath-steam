# STEAM-README-FOR-RUST-USERS
Plan: rewrite README.md for crates.io users and add tests/readme_for_users.rs.
Why: crates.io shows README.md; the current text has factory and publish-state lines.
Found: tests/doc_examples.rs::readme_sections_and_root_function_index asserts old headings and no "## Other languages".
That conflicts with the task. Next: check other README readers and the language status sections.
- 2026-12-08T16:05:51Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:06:52Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:07:52Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:08:53Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:09:53Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:10:54Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:11:54Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:12:58Z launcher: no commit for 63 s; 546 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:13:59Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:15:00Z launcher: no commit for 60 s; 668 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:16:00Z launcher: no commit for 60 s; 729 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:17:01Z launcher: no commit for 60 s; 789 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:18:01Z launcher: no commit for 60 s; 850 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:19:03Z launcher: no commit for 60 s; 911 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:20:03Z launcher: no commit for 60 s; 972 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:21:03Z launcher: no commit for 60 s; 1032 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:22:04Z launcher: no commit for 60 s; 1092 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:23:04Z launcher: no commit for 60 s; 1153 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- 2026-12-08T16:24:04Z launcher: no commit for 60 s; 1213 s elapsed. Files changed so far: docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md.
- First test run killed at the 10 min background limit (loaded machine, cold build). Restarted with a longer limit.
- doc_examples.rs is patched only for this trial run; it will be reverted (the task allows only the example block).
- Correction: the killed run was a stray 'cat' waiting on stdin, not a build. README and test were not written then; writing them now.
- 2026-12-08T16:27:06Z launcher: no commit for 60 s; 1394 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:28:06Z launcher: no commit for 60 s; 1454 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:29:07Z launcher: no commit for 60 s; 1515 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:30:07Z launcher: no commit for 60 s; 1575 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:31:12Z launcher: no commit for 60 s; 1640 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:32:12Z launcher: no commit for 60 s; 1701 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- 2026-12-08T16:33:13Z launcher: no commit for 60 s; 1761 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-727c92fbf8b14a68ac7ab0e8f301b0e2.md, tests/doc_examples.rs, tests/readme_for_users.rs.
- Trial gate with the patch below: all steps before 'XLL: capi static library' passed; XLL steps hit the time limit (not run to the end).
- Reverted tests/doc_examples.rs to the base. The gate is RED on this head until the owner allows this diff:
```diff
diff --git a/tests/doc_examples.rs b/tests/doc_examples.rs
index f127594..81115c2 100644
--- a/tests/doc_examples.rs
+++ b/tests/doc_examples.rs
@@ -20,11 +20,13 @@ fn readme_sections_and_root_function_index() {
     let readme = include_str!("../README.md");
     let headings = [
         "# ricemath-steam",
-        "## What you can compute",
-        "## Install and compute a water or steam state",
-        "## Find a function and its units",
-        "## Handle errors and choose a float type",
-        "## Understand accuracy and validation",
+        "## Install",
+        "## Example",
+        "## What you can calculate",
+        "## Functions and units",
+        "## Errors and number types",
+        "## Accuracy and validation",
+        "## Other languages",
         "## Citations and licence",
     ];
     let mut rest = readme;
@@ -51,7 +53,6 @@ fn readme_sections_and_root_function_index() {
             }
         }
     }
-    assert!(!readme.contains("## Other languages"));
 }
 
 #[test]
```
- Last: committed head has 12 passing and 1 failing test in doc_examples (readme_sections_and_root_function_index), readme_for_users 4/4. NEEDS_OWNER.json written; stopping.
