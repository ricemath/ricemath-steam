Plan: add C stats struct fn + merge, python kwargs for call_array/call_batch, tests, spec. Start by reading src/bulk.rs, capi, python.
- read code; design: capi rm_steam_call_batch_stats + merge fns w/ opaque RunningSummary state; python ctypes stats path. next: write capi
- capi/src/bulk_stats.rs builds; next header, capi test, python, spec
- capi lib clippy clean + 3 capi tests pass; fixing test lint then python
- capi tests lint clean; writing python/pyrmathsteam/_bulk_stats.py
- python _bulk_stats.py + call_batch/call_array kwargs written; next python test, rust driver test, spec, docs
- python tests pass; fixing docs/python.md api table, adding spec + docs
- final: capi+python tests pass, docs/spec written; done
