# Milestone STEAM-MS-RELEASE-440c1723: Release: the next version

- STEAM-PYTHON-PYO3-PYRMATHSTEAM | Python pyrmathsteam by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - STEAM-PYTHON-PYO3-PYRMATHSTEAM-1 | pyo3 package python/pyo3 and exception classes that match the ctypes errors | 708fb1e37dac6a9788d172b2e75d06d6a304d585
    - STEAM-PYTHON-WHEEL-PYRMATHSTEAM | Python wheel pyrmathsteam: the Rust C library inside a platform wheel, import package pyrmathsteam, gate step, wheel workflow | d0f91641547ee00503a38386cea630b5c7e5ff91
  - STEAM-PYTHON-PYO3-PYRMATHSTEAM-2 | pyo3 functions with the same names, parameters and defaults as the ctypes package, with import fallback and stubs | feaf9fb29f890fc4b0c2bc31ec519fcaf4c35ce2
  - STEAM-PYTHON-PYO3-PYRMATHSTEAM-3 | pyo3 replay, maturin wheel switch, wheels workflow, gate wheel step and docs | b322990f069ae24e3242ecebc882cc7748efde0a
- STEAM-SVERIF-4-RECHECK-3 | Steam SVERIF recheck 3: check the open findings again after the fix rows, write the new grade and the next follow-ups | 62ce8933f2697d0ee67d378b42e80dab8d14b4f9
  - STEAM-SVERIF-FIX-R3-2-PLAN-SCOPE-AND-DOC-UNITS | Steam SVERIF fix R3-2: PLAN.md scope lines, wasm units and the extra functions in the docs | bde62b592717943ba35113191f81e7dc210c25da
  - STEAM-SVERIF-FIX-R3-3-MODULE-DOCS-F32-RULE | Steam SVERIF fix R3-3: module docs state the f32 rule and the spec signatures | 2a4542c091b3d8ca722a6e1ccdfd89f63f83d97f
  - STEAM-SVERIF-FIX-R3-5-MUTANTS-RESULT-PER-MODULE | Steam SVERIF fix R3-5: a cargo-mutants result with a bar for each module | fc954d2c15006a4ae59de98cd373b17040a4fe91
  - STEAM-SVERIF-FIX-R3-6-BINDING-PANIC-AND-CGO-BITS | Steam SVERIF fix R3-6: a test of the panic code and asserted cgo bit equality | 6a66df9fa5f249635d337df9f906e96b76a094f1
