<p align="center"><img src="assets/logo.svg" width="180" alt="CrabPot logo: a crab cooking glass noodles"></p>

<h1 align="center">CrabPot</h1>
<p align="center"><em>Just let it cook.</em></p>
<p align="center">A standalone Rust-powered TypeScript-to-Python compiler.</p>

## Status

This branch prepares [1.1.0](docs/release/1.1.0-notes.md). The installation commands
below refer to the released 1.0.0; build this candidate from its exact commit.

CrabPot 1.0.0 is a standalone Rust crate and CLI that compiles TypeScript and JavaScript to Python, with an embedded standard-library-only Python runtime (also built as the [`crabpot-runtime`](docs/release/runtime-package.md) package, Python 3.11 or later; `tests/runtime_package.rs`). It supports an explicit [subset](docs/compiler/subset.md), not the entire language, and is built to refuse at compile time, or to stop loudly at run time, where it cannot answer as Node does; that is a design aim, not a guarantee (`tests/refusals.rs`; [known limits](docs/compiler/subset.md#known-limits-documented-not-refused)). Code written without the subset in mind is often refused. See the [release notes](docs/release/1.0.0-notes.md) and [what the version promises](docs/release/versioning.md).

## Install

On macOS and on Linux with glibc, arm64 and x64, from npm, with no Rust needed:

```sh
npm install -g crabpot
crabpot --version
```

or without installing, `npx crabpot add.ts -o add.py`. On other systems build it with Rust from the release tag (made with Rust 1.100.1). Windows is not tested:

```sh
cargo install --locked --git https://github.com/Ink01101011/crabpot --tag v1.0.0 crabpot
crabpot --version
```

The generated Python needs no package: it carries its runtime. Projects that compile with `--runtime-module crabpot_runtime` install the runtime instead, at the compiler's own version (Python 3.11 or later):

```sh
pip install crabpot-runtime==1.0.0
```

To depend on one exact version, build without network access and check that committed output is fresh, see [crabpot as a pinned dependency](docs/release/pinned-dependency.md).

## Build and try

Use Rust 1.100.1, Node 26.13.0 (the parity reference) and Python 3.11 or later for development validation; results on the release commit: Python 3.11: 2,545 passed, 0 failed; Python 3.12 and 3.15: 2,540 passed, 0 failed.

```sh
cargo build --locked
cargo run --locked -- --version
cargo run --locked -- examples/add.ts -o /tmp/add.py
python3 -c 'import sys; sys.path.insert(0, "/tmp"); from add import add; print(add(20, 22))'
```

The generated module contains the runtime by default; modules of one `--out-dir` run that import each other share one, written beside them. See the [CLI contract](docs/compiler/cli.md), [supported subset and limitations](docs/compiler/subset.md), [generic adapters](docs/compiler/adapters.md), and [lowering rules](docs/compiler/rules.md).

For a pinned downstream build, generated/adapter boundaries and the existing ADLC closure replay, see the
[build integration guide](docs/adlc/build-integration.md). The [standalone compiler benchmark handoff](docs/adlc/benchmarks/README.md)
records reproducible public calibration cases and the separate evaluator-only process still required before an ADLC trial.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-fail-fast
```

The root Cargo manifest is the only compiler package. `src/` contains the compiler and CLI, `python/crabpot/` the runtime source, `tests/` compiler and distribution tests, `examples/` sample programs, and `packages/` distribution tooling. No external host application is needed. See [architecture](docs/compiler/architecture.md) and [contributing](CONTRIBUTING.md).

For project infrastructure use `npm install`, `npm run check:quick` and `npm run check`. CI is manual-only. See [roadmap](ROADMAP.md), [funding](FUNDING.md) and [how it is published](docs/release/distribution.md).

## License

[MIT](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md), [generated-code policy](docs/legal/generated-code.md), and [migration and provenance](docs/release/compiler-import.md).
