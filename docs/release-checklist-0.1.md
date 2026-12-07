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

## crates.io package

Output line of the gate step `crates.io package: file list and size`:

    crates.io package: 108 files, archive 373784 bytes

Extra paths of the `include` list in `Cargo.toml` (held in `EXTRA` of the gate step), each with the
test that reads it:

- `PLAN.md`: `tests/sverif.rs` (`repo_text("PLAN.md")`); also a link target of `README.md`.
- `docs/guide/**`: `tests/doc_examples.rs` (`readme_and_guide_links_resolve_and_index_covers_tasks`).
- `docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!`, `package_and_repository_metadata_meet_search_limits`).
- `docs/validation-report.json`, `docs/wasm.md`: `tests/sverif.rs` (`repo_text`).
- `docs/c-api.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`,
  `docs/perl.md`, `docs/python.md`: link targets of `README.md` that
  `readme_and_guide_links_resolve_and_index_covers_tasks` resolves.
- `spec/b23.yaml`, `spec/conductivity.yaml`, `spec/region3.yaml`, `spec/region4.yaml`,
  `spec/select.yaml`, `spec/surface.yaml`, `spec/viscosity.yaml`: link targets of
  `docs/guide/*.md` that the same test resolves (the folder `spec/` exists through them).
- `tools/gate.sh`: `tests/fn_docs.rs` (`include_str!`).
- `tools/lint/**`: `tests/float.rs` (`include_str!` of `baseline.txt`), `tests/fn_docs.rs`
  (`check_fn_docs.py`), `tests/lint_standard.rs` (`check_lints.py`).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-steam`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-steam-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: push a tag `v<version>`; `.github/workflows/release.yml` checks and publishes.

Proof (run once, 2026-12-07; the packed folder was copied to a temporary folder outside the repository):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.00s`` (pass).
- `cargo test --offline` in the copy (with `--no-fail-fast`), last line: `` `--test lint_standard` ``
  after `error: 2 targets failed:` (FAIL). Every other test passes. The two failures cannot be
  corrected by the `include` list:
  - `tests/doc_examples.rs` `package_and_repository_metadata_meet_search_limits`: `cargo package`
    rewrites `Cargo.toml` with one array item per line, and the test reads `categories` from one line.
  - `tests/lint_standard.rs` `standard_and_mutation_checks_pass`: `check_lints.py` checks the
    repository `Cargo.toml` workspace lint tables and `.cargo/config.toml`, which the rewritten
    package manifest and the package do not have.
  Open point for the owner: correct these two tests (outside this row's file set).
