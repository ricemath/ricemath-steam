start: read AGENTS.md, src/bulk.rs, capi, python; add C call + py call_batch/call_array + thread test
capi/src/bulk.rs written (rm_steam_call_batch, rm_steam_function_id)
pyo3 _bulk_call_batch/_bulk_shape added; next python/pyrmathsteam/_bulk.py + tests
done: capi bulk + header, pyo3, python _bulk, tests (capi/tests/bulk.rs, python_bulk.rs, python/tests/test_bulk.py); gate not run
