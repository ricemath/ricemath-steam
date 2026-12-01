# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy (the oracle environment of the owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only typed source of the coefficients and of the recalled verification values (route T); route O (mpmath at 60 digits, analytic derivatives) and route S (`mpmath.diff` or a root solve at 100 digits). |
| `mirror.py` | A float64 mirror (numpy scalars) of the methods of the crate and of the stub module docs (f32: the f64 result rounded). It sets the tolerance factor `k` of each key. It is not code under test. |
| `gen_fixtures.py` | Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when a route T value disagrees, when routes O and S differ, when the mirror does not give a finite value where the oracle does, or when a mirror value of an exact 0 is not 0. |

Run from the repository root (about 70 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
