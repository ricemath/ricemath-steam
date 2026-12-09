# Releasing the Python package pyrmathsteam

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: no token and no secret.

## Version

The version of the Python package follows the version of the crate: `version` in `python/pyproject.toml`
equals `version` in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI
release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in the root `Cargo.toml` and in `python/pyproject.toml` to the same value, with the other
   package versions and lock files of the repository.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`).
4. The `publish` job checks that the `version` of `python/pyproject.toml` equals the tag without
   `py-v`, then uploads the wheels with `pypa/gh-action-pypi-publish`.

A `workflow_dispatch` run only builds the wheels. A Rust tag such as `v0.1.0` does not start the workflow.

## PyPI trusted publisher (set up once, before the first tag)

Add a trusted publisher on PyPI for the project with these fields:

- PyPI project: `pyrmathsteam`
- Owner: `ricemath`
- Repository: `ricemath-steam`
- Workflow: `wheels.yml`
- Environment: `pypi`
