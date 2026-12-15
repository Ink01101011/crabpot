# Contributing to CrabPot

Thanks for helping CrabPot cook. Contributions are welcome: bug reports, test cases, documentation, diagnostics, compiler improvements, and host integrations.

## Before you start

- Read the [README](README.md), [roadmap](ROADMAP.md), and [import notes](prototype/IMPORT.md).
- Check [existing issues](https://github.com/Ink01101011/crabpot/issues) before opening a new one. Discuss significant compiler architecture changes in an issue first.
- CrabPot supports an explicit TypeScript subset. Unsupported code must be rejected clearly rather than silently changing its semantics.

## Development setup

Use Rust 1.100.1, Node 26.13.0, and Python 3.14 or 3.15 for compiler validation. The wider project tooling also requires npm.

```sh
git clone https://github.com/Ink01101011/crabpot.git
cd crabpot
git switch release/0.1.0
git switch -c feat/your-change
npm install
```

If the active development branch changes in the future, use the branch indicated by the maintainers instead.

The standalone compiler lives in `prototype/`; project-specific Bantamkit adapters and tests live in `tools/ts2py-bantamkit/`. Do not introduce Bantamkit-specific assumptions into the standalone compiler.

## Checks

Run these checks before opening a pull request:

```sh
cargo fmt --manifest-path prototype/Cargo.toml --all -- --check
cargo clippy --manifest-path prototype/Cargo.toml --locked --all-targets --all-features -- -D warnings
cargo test --manifest-path prototype/Cargo.toml --locked --no-fail-fast
npm run check:quick
```

Use `TS2PY_PYTHON` to select a specific Python interpreter. Run `npm run check` for the full local project checks. Some regression tests require a local loopback socket; run them on an environment that permits it. The manual GitHub CI workflow checks both Python versions and runs Bantamkit host integration against the pinned upstream checkout. Do not silently skip failures or treat skipped optional mypyc checks as native compilation evidence.

## Making changes

- Keep pull requests focused and explain the problem, why the fix is correct, and how it was tested.
- Add a failing regression fixture before fixing behavior, where practical; compare TypeScript/Node output against generated Python output.
- Preserve upstream attribution, MIT notices, and dependency license information. Do not introduce unreviewed licensing changes.
- Avoid logging secrets, user data, or machine-specific paths in fixtures or diagnostics.
- Use clear commit messages, e.g. `fix: reject unsupported control flow`.

## Pull requests

1. Fork the repository if you do not already have write access; create a branch from the active development branch.
2. Include a description, reproduction or rationale, and test results. Link relevant issues.
3. Open the pull request against the active development branch (`release/0.1.0` at present).
4. Address review feedback with follow-up commits and keep the changes scoped.

Contributions are made under the repository's [MIT license](LICENSE); ensure you have the right to contribute the material. Report suspected vulnerabilities privately to maintainers through GitHub's private vulnerability reporting if enabled; otherwise request a private reporting channel without exposing exploit details in a public issue.

## Releases

Development merges do not authorize a release. Do not create tags, publish packages, or trigger delivery workflows unless maintainers explicitly approve a release. The release gate remains fail-closed.

Thanks for contributing!
