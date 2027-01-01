I will inspect the current gate failure and the install-text checks implicated by this task.
I will keep changes within the packet scope and avoid the full gate, which is prohibited here.
I will make a focused correction, run the relevant checks, and record evidence for the retained criterion.
The retained gate failure came from an XLL docs harness requiring the old literal phrase “not signed”; the install-text work removed that wording. I changed the harness to require the guide's existing “code-signed” wording. Next I will run the page checker and the focused Rust install text tests, then check the XLL diff.
The repository page checker self-test passed, and the install text test passed both in-tree and from the packaged crate (4/4 each). The XLL harness compiles cleanly with the gate's strict warning flags after adding its source include path. The full gate was not run as instructed; the focused checks and diff review are complete.
