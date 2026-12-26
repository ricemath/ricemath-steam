# Copyright (c) 2026 Kevin J. Rice
"""One call for a whole column of rows: `call_batch` and `call_array`.

`call_batch(function, inputs, outputs, status)` takes anything with the buffer protocol (for
example `array.array`) and needs no other package. `call_array(function, inputs)` takes lists,
NumPy arrays and pandas columns; NumPy is an optional extra (`pip install "pyrmathsteam[numpy]"`)
and is imported only there.

Each row uses the plain function of the same name; the sources of that function are the sources of
the row (see the references of the plain function). A bad row has NaN results and a status that is
not 0 (1 invalid_input, 2 out_of_range, 3 no_value). An error of the call itself (unknown
function, wrong number of arrays, other lengths) raises `ValueError` before a value is written;
an input of length 1 is used for every row. Both forms make one call into the library for the
whole array and release the interpreter lock during it.
"""

import ctypes
import importlib
from collections.abc import Sequence
from types import ModuleType
from typing import Any, cast

from . import _bulk_stats
from ._bulk_stats import Statistics

EXTRA_MESSAGE = (
    "call_array needs NumPy, an optional extra of pyrmathsteam: "
    'install it with pip install "pyrmathsteam[numpy]"'
)
_INT32_FORMATS = ("i", "l", "<i", "<l", "=i", "=l", "@i", "@l")
_FLOAT64_FORMATS = ("d", "<d", "=d", "@d")
_READY: set[int] = set()  # ids of the libraries that have the bulk prototypes


def _view(obj: object, formats: tuple[str, ...], itemsize: int) -> memoryview:
    """Return a flat byte-cast view of a contiguous buffer with the wanted item type."""
    view = memoryview(cast("bytes", obj))  # any buffer-protocol object
    if view.format not in formats or view.itemsize != itemsize:
        msg = f"buffer item format {view.format!r} is not allowed here"
        raise TypeError(msg)
    if not view.c_contiguous:
        msg = "buffer is not contiguous"
        raise ValueError(msg)
    return view.cast("B")


def _pointer(
    view: memoryview, ctype: type[ctypes.c_double] | type[ctypes.c_int32], *, writable: bool
) -> tuple[ctypes.Array, int]:
    """Return a ctypes array over the view (no copy when it is writable) and its length."""
    count = view.nbytes // ctypes.sizeof(ctype)
    array_type = ctype * count
    if view.readonly:
        if writable:
            msg = "an output buffer is read-only"
            raise TypeError(msg)
        return array_type.from_buffer_copy(view), count
    return array_type.from_buffer(view), count


def _lib() -> ctypes.CDLL:
    """Return the C library with the prototypes of the bulk exports."""
    LIB = importlib.import_module("._native", __package__).LIB
    if id(LIB) in _READY:
        return LIB
    size_p = ctypes.POINTER(ctypes.c_size_t)
    LIB.rm_steam_function_id.argtypes = [ctypes.c_char_p]
    LIB.rm_steam_function_id.restype = ctypes.c_int32
    LIB.rm_steam_function_shape.argtypes = [ctypes.c_int32, size_p, size_p]
    LIB.rm_steam_function_shape.restype = ctypes.c_int32
    LIB.rm_steam_call_batch.argtypes = [
        ctypes.c_int32,
        ctypes.c_size_t,
        ctypes.POINTER(ctypes.c_void_p),
        size_p,
        ctypes.POINTER(ctypes.c_void_p),
        ctypes.POINTER(ctypes.c_int32),
    ]
    LIB.rm_steam_call_batch.restype = ctypes.c_int32
    _READY.add(id(LIB))
    return LIB


def shape_ctypes(name: str) -> tuple[int, int, int]:
    """Return `(id, number of inputs, number of results)` of a function; ctypes form."""
    lib = _lib()
    found = lib.rm_steam_function_id(name.encode("utf-8"))
    if found < 0:
        msg = f"unknown function {name!r}"
        raise ValueError(msg)
    n_in, n_out = ctypes.c_size_t(), ctypes.c_size_t()
    lib.rm_steam_function_shape(found, ctypes.byref(n_in), ctypes.byref(n_out))
    return found, n_in.value, n_out.value


def call_batch_ctypes(
    function: str, inputs: Sequence[object], outputs: Sequence[object], status: object
) -> None:
    """Run `function` on a column of rows through one C call (ctypes form).

    `inputs` and `outputs` hold buffers of `float64`; `status` is a writable buffer of `int32`.
    The row count is the length of `status`.
    """
    lib = _lib()
    found, n_in, n_out = shape_ctypes(function)
    if len(inputs) != n_in or len(outputs) != n_out:
        msg = f"{function} needs {n_in} inputs and {n_out} outputs"
        raise ValueError(msg)
    ins = [_pointer(_view(x, _FLOAT64_FORMATS, 8), ctypes.c_double, writable=False) for x in inputs]
    outs = [
        _pointer(_view(x, _FLOAT64_FORMATS, 8), ctypes.c_double, writable=True) for x in outputs
    ]
    code, rows = _pointer(_view(status, _INT32_FORMATS, 4), ctypes.c_int32, writable=True)
    in_ptrs = (ctypes.c_void_p * max(n_in, 1))(*[ctypes.addressof(a) for a, _ in ins])
    in_lens = (ctypes.c_size_t * max(n_in, 1))(*[n for _, n in ins])
    out_ptrs = (ctypes.c_void_p * max(n_out, 1))(*[ctypes.addressof(a) for a, _ in outs])
    result = lib.rm_steam_call_batch(found, rows, in_ptrs, in_lens, out_ptrs, code)
    if result != 0:
        msg = f"bulk call of {function} failed: code {result} (input or output length is wrong)"
        raise ValueError(msg)


def call_batch_stats_ctypes(
    function: str,
    inputs: Sequence[object],
    outputs: Sequence[object] | None,
    status: object,
    stats: Statistics,
) -> None:
    """Run `function` through `rm_steam_call_batch_stats`; `outputs` None stores no result."""
    lib = _bulk_stats.lib()
    found, n_in, n_out = shape_ctypes(function)
    if len(inputs) != n_in or (outputs is not None and len(outputs) != n_out):
        msg = f"{function} needs {n_in} inputs and {n_out} outputs"
        raise ValueError(msg)
    if stats.raw.column >= n_out:
        msg = f"{function} has {n_out} results; column {stats.raw.column} does not exist"
        raise ValueError(msg)
    ins = [_pointer(_view(x, _FLOAT64_FORMATS, 8), ctypes.c_double, writable=False) for x in inputs]
    code, rows = _pointer(_view(status, _INT32_FORMATS, 4), ctypes.c_int32, writable=True)
    in_ptrs = (ctypes.c_void_p * max(n_in, 1))(*[ctypes.addressof(a) for a, _ in ins])
    in_lens = (ctypes.c_size_t * max(n_in, 1))(*[n for _, n in ins])
    outs = None
    if outputs is not None:
        outs = [
            _pointer(_view(x, _FLOAT64_FORMATS, 8), ctypes.c_double, writable=True)
            for x in outputs
        ]
    out_ptrs = (ctypes.c_void_p * max(n_out, 1))(
        *([ctypes.addressof(a) for a, _ in outs] if outs else [])
    )
    result = lib.rm_steam_call_batch_stats(
        found, rows, in_ptrs, in_lens, out_ptrs, code, ctypes.byref(stats.raw)
    )
    if result != 0:
        msg = f"bulk statistics call of {function} failed: code {result}"
        raise ValueError(msg)


def _compiled() -> ModuleType | None:
    """Return the compiled module, or None when the ctypes form is used."""
    try:
        return importlib.import_module("._native_pyo3", __package__)
    except ImportError:
        return None


def call_batch(
    function: str,
    inputs: Sequence[object],
    outputs: Sequence[object] | None,
    status: object,
    *,
    summary: bool = False,
    limits: Sequence[float] | None = None,
    histogram: tuple[float, float, int] | None = None,
    groups: Sequence[int] | None = None,
    values: bool = True,
    column: int = 0,
    first_row: int = 0,
) -> Statistics | None:
    """Run `function` on a column of rows; one call into the library for the whole array.

    `inputs` holds one buffer of `float64` for each input of the function (length = rows, or 1 for
    one value used in every row), `outputs` one writable buffer of `float64` for each result (length
    = rows) and `status` a writable buffer of `int32` with one entry for each row. A bad row has NaN
    results and a status other than 0. An error of the call raises `ValueError`; nothing is written.

    With none of the statistics parameters the call returns None, as before. The parameters
    `summary=True`, `limits=[...]`, `histogram=(low, high, bins)` and `groups=[...]` (one group
    number for each row of the file, from 0) make the library record statistics of result
    `column` in the same call, and the call returns a `Statistics`. A bad row is counted as failed
    and left out. `first_row` is the row of the file where this chunk starts. With `values=False`
    no result is stored: `outputs` is ignored (it can be None) and only the statistics are made.
    """
    if _bulk_stats.wanted(summary, limits, histogram, groups, values=values):
        stats = _bulk_stats.build(column, first_row, summary, limits, histogram, groups)
        call_batch_stats_ctypes(function, inputs, outputs if values else None, status, stats)
        return stats
    if outputs is None:
        msg = "outputs is needed when values is True"
        raise ValueError(msg)
    module = _compiled()
    if module is None:
        call_batch_ctypes(function, inputs, outputs, status)
        return None
    module.bulk_call_batch(function, list(inputs), list(outputs), status)
    return None


def call_array(
    function: str,
    inputs: Sequence[object],
    *,
    summary: bool = False,
    limits: Sequence[float] | None = None,
    histogram: tuple[float, float, int] | None = None,
    groups: Sequence[int] | None = None,
    values: bool = True,
    column: int = 0,
    first_row: int = 0,
) -> Any:
    """Run `function` on lists, NumPy arrays or pandas columns; return `(outputs, status)`.

    `outputs` is a tuple of NumPy arrays, one for each result of the function; `status` is an
    `int32` array. Needs NumPy (extra `numpy`); else it raises `ImportError` that names the extra.

    With a statistics parameter (see `call_batch`) the return value is `(outputs, status, stats)`
    with a `Statistics`; with `values=False` `outputs` is None and no result array is made. With
    no such parameter the return value is the same as before.
    """
    try:
        numpy = importlib.import_module("numpy")
    except ImportError as error:
        raise ImportError(EXTRA_MESSAGE) from error
    module = _compiled()
    shape = shape_ctypes if module is None else module.bulk_shape
    _, n_in, n_out = shape(function)
    if len(inputs) != n_in:
        msg = f"{function} needs {n_in} inputs, {len(inputs)} given"
        raise ValueError(msg)
    columns = [
        numpy.ascontiguousarray(numpy.asarray(x, dtype=numpy.float64)).reshape(-1) for x in inputs
    ]
    rows = max((len(c) for c in columns), default=1)
    status = numpy.empty(rows, dtype=numpy.int32)
    if not _bulk_stats.wanted(summary, limits, histogram, groups, values=values):
        outputs = tuple(numpy.empty(rows, dtype=numpy.float64) for _ in range(n_out))
        call_batch(function, columns, outputs, status)
        return outputs, status
    kept = (
        tuple(numpy.empty(rows, dtype=numpy.float64) for _ in range(n_out)) if values else None
    )
    stats = call_batch(
        function,
        columns,
        kept,
        status,
        summary=summary,
        limits=limits,
        histogram=histogram,
        groups=groups,
        values=values,
        column=column,
        first_row=first_row,
    )
    return kept, status, stats
