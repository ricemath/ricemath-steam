# Release 0.1 owner checklist

Release 0.1.0 is prepared and not published. Only the owner performs the first publish.
This preparation ran no publish command and made no tag.

1. Review the open points below and decide whether to retain the fixtures and tools in the package.
2. Remove `publish = false` from `Cargo.toml` when ready to publish.
3. Run `tools/gate.sh`; require exit status 0 and the last line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` and review the final contents.
5. Run `cargo publish --dry-run` and check the result.
6. Run `cargo publish` for version 0.1.0.
7. Tag the published release `v0.1.0`.

## Open points from PLAN.md

Scope cuts still apply:

- IAPWS-95 is deferred to a later release or the THERMO-3 Helmholtz engine.
- IF97 backward equations and region 3 v(p,T) subregions are deferred. `state_pt` returns
  `Error::OutOfRange` (name `p`) in region 3; use density and temperature with `region3`.
- Thermal conductivity omits critical enhancement; the true value is larger near the critical point.
- Viscosity uses the industrial form, mu2 = 1.
- Metastable vapor and saturated states above 623.15 K are deferred.
- Units remain IF97 (MPa and kJ), rather than Pa and J.

Not measured or not done in the seed, still open:

- No release document was read; citations remain `read: none` with locator `missing`.
- MSRV 1.85 is declared and checked by clippy, but no build with a 1.85 toolchain is recorded.
- No CI workflow is present; adding one remains an owner step. Speed is not measured.

The seed's unmet-stub-tolerance item is resolved by the implemented rows and the gate's fixture
replay and validation report. The oracle mirror uses numpy math; the crate uses `libm`.

## Package contents

The following file list is the output of
`cargo package --offline --locked --list --allow-dirty` for this preparation.
`tests/fixtures/` and `tools/` are included. Fixtures occupy about 0.9 MB;
the owner decides whether the published package should retain them.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-b3cd937569d54915937c6bfdb94baef4.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/b23.yaml`
- `spec/conductivity.yaml`
- `spec/region1.yaml`
- `spec/region2.yaml`
- `spec/region3.yaml`
- `spec/region4.yaml`
- `spec/region5.yaml`
- `spec/select.yaml`
- `spec/surface.yaml`
- `spec/viscosity.yaml`
- `src/b23.rs`
- `src/conductivity.rs`
- `src/error.rs`
- `src/float.rs`
- `src/lib.rs`
- `src/region1.rs`
- `src/region2.rs`
- `src/region3.rs`
- `src/region4.rs`
- `src/region5.rs`
- `src/select.rs`
- `src/series.rs`
- `src/state.rs`
- `src/surface.rs`
- `src/viscosity.rs`
- `tests/b23.rs`
- `tests/common/mod.rs`
- `tests/conductivity.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/region1.rs`
- `tests/region2.rs`
- `tests/region3.rs`
- `tests/region4.rs`
- `tests/region5.rs`
- `tests/replay_guard.rs`
- `tests/select.rs`
- `tests/surface.rs`
- `tests/viscosity.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`
