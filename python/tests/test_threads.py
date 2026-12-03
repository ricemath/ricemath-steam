# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent ctypes calls with serial calls over native replay inputs."""

import time
from concurrent.futures import ThreadPoolExecutor
from itertools import chain, repeat

import ricemath_steam as steam
from test_replay import FUNCTIONS, ReplayRow, load_results, result_bits


def outcome(row: ReplayRow) -> tuple[object, ...]:
    """Capture exact result bits or the error class, status and argument name."""
    name = tuple(FUNCTIONS)[row.number]
    function, integers = FUNCTIONS[name]
    if row.precision == "f32":
        function = getattr(steam, name + "_f32")
    arguments = tuple(int(v) if i in integers else v for i, v in enumerate(row.arguments))
    try:
        return (result_bits(function(*arguments)),)
    except steam.SteamError as error:
        return type(error), error.status, error.name


def test_threads_equal_serial_bits() -> None:
    """Given R inputs, when eight threads repeat them four times, then serial bits match."""
    started = time.monotonic()
    rows, end = load_results()
    assert rows
    assert len(rows) == end
    assert {(row.precision, row.number) for row in rows} == {
        (precision, number)
        for precision in ("f64", "f32")
        for number in range(len(FUNCTIONS))
    }
    serial = [outcome(row) for row in rows]
    assert any(row.status for row in rows), "The replay must exercise errors too"
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock while the C function runs.
    with ThreadPoolExecutor(max_workers=8) as pool:
        actual = pool.map(outcome, chain.from_iterable(repeat(rows, 4)))
        for expected, found in zip(chain.from_iterable(repeat(serial, 4)), actual, strict=True):
            assert found == expected
    assert time.monotonic() - started < 20, "Thread replay must finish within 20 seconds"
