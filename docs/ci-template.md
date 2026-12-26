# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` are the template for the other libraries.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Meaning | Files | Value in this library |
| --- | --- | --- | --- |
| `LIB_CRATE` | Name of the main crate | `release-ci.yml` | `ricemath-steam` |
| `LIB_CAPI_PACKAGE` | Cargo package of the C library | all three | `ricemath-steam-capi` |
| `LIB_CAPI_FILE` | File stem of the C library | `release-ci.yml`, `c-release.yml` | `ricemath_steam_capi` |
| `LIB_HEADER` | Name of the C header | `c-release.yml` | `ricemath_steam.h` |
| `LIB_WASM_PACKAGE` | Cargo package of the wasm crate | `release-ci.yml`, `wheels.yml` | `ricemath-steam-wasm` |
| `LIB_PYTHON_PACKAGE` | Name of the Python package | `release-ci.yml`, `wheels.yml` | `pyrmathsteam` |
| `LIB_REPLAY_EXAMPLE` | Example that writes the fixture replay | `release-ci.yml`, `wheels.yml` | `fixture_results` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Package test

Each job of `release-ci.yml` tests the crate the way a user gets it: `cargo package --locked` makes the one `.crate` file of `LIB_CRATE`, the job unpacks it in a new temporary folder and runs `cargo test --release` there. The other crates of the workspace keep their tests (`--workspace --exclude "$LIB_CRATE"`). The emulated job runs `cross test --release --target ...` in the unpacked folder with `CROSS_CONFIG` set to `.github/cross.toml` (one table for each target; `runner = "native"` for s390x and powerpc64le). Until the core crate is on crates.io, `CORE_PATCH` in `env` gives cargo the path of the core and the job copies `vendor/generated/num-core` into the unpacked folder; the copy is only for this test. On Windows the folder goes through `cygpath -u`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-steam`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
