# Function descriptions for assistants

`functions.json` describes the plain public functions exported by `pyrmathsteam`.
The entries are sorted by name. Precision and uncertainty forms belong to their
plain function. The installed package contains the same bytes in `assistant.json`.
Read it with `importlib.resources.files("pyrmathsteam").joinpath("assistant.json")`.

The facts come from `docs/pages/functions.md`, `docs/python.md`,
`docs/guide/bulk-data.md`, the module specifications and `docs/bibliography/`.
A source names a work key in the bibliography, `derivation` for a solver or a
quantity derived from other functions, or `definition` for a composed interface.
Spreadsheet aliases name functions listed in `docs/excel.md`.

Inputs use the units of the crate: MPa, K and kJ, with the specific units given
in each entry. The unit `1` marks a dimensionless number or integer code.
Text names, options objects and a null return use `not applicable`. Property selectors and bulk
calls have units that depend on the selected function or property, as stated
in their entries. Their example uses saturation pressure or density.

Results that are records are JSON objects, including nested state records.
An unavailable quantity is JSON null: wet-steam heat capacities and sound speed
are NaN in Python, which has no corresponding JSON number. Other absent values
such as saturation pressure above the critical temperature are also null.
Arrays are JSON lists; region and phase enumerations use their integer codes.
The `call_batch` example returns null and writes values into the supplied buffers.
Its buffer arguments are encoded as `{"buffer": "d", "values": [...]}` for double
precision or `"i"` for integer statuses. `options` holds optional keyword arguments.

After editing descriptions or example arguments, run:

```sh
RICEMATH_STEAM_LIB="$PWD/target/release/libricemath_steam_capi.so" PYTHONPATH=python python3 tools/check_assistant.py pyrmathsteam --write
```

Review example results against the documentation. Run the tool without an option
to check results and search rankings. `--self-test` proves that the checker detects
a missing function, an incorrect example and an unsuccessful search. Gate part
`tools/gate.d/40-assistant.sh` checks the source package and the installed wheel.
Rust tests in `tests/tool_present/assistant.rs`, included by `tests/notebook_tools.rs`,
exercise the checker without loading the native library. The standalone Rust test
`tests/tool_present/assistant_resource.rs` opens the source and installed resources
with `importlib.resources.files` in the gate part. New tests complete in
less than one second each.
