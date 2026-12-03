Implement the Python fixture replay tests against the Rust-generated result file.
Read the project plan, provenance, and existing replay formats before writing tests.
Verify missing-input failure, fixture coverage, exact results and error details.
Run configured Python checks and tools/gate.sh; record replay count and test duration here for the launcher commit.
Read native writer and both binding layouts; added explicit 30-function mapping, decoding and comparison helpers, coverage and missing-environment tests. Initial replay deliberately runs without the required environment to verify its failure; generating native results next.
The first focused run could not collect because the release C library was absent; building the required library offline. Native result generation succeeded and the Python lint check passes after formatting the new file.
