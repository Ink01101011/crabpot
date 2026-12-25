<p align="center"><img src="assets/logo.svg" width="180" alt="CrabPot logo: a crab cooking glass noodles"></p>

<h1 align="center">CrabPot</h1>
<p align="center"><em>Just let it cook.</em></p>
<p align="center">A standalone Rust-powered TypeScript-to-Python compiler.</p>

## Status

CrabPot 1.0.0 is a release candidate. It is a standalone Rust crate and CLI that compiles TypeScript and JavaScript to Python, with an embedded standard-library-only Python runtime (also built as the [`crabpot-runtime`](docs/release/runtime-package.md) package, Python 3.11 or later; `tests/runtime_package.rs`). It supports an explicit [subset](docs/compiler/subset.md), not the entire language, and is built to refuse at compile time, or to stop loudly at run time, where it cannot answer as Node does; that is a design aim, not a guarantee (`tests/refusals.rs`; [known limits](docs/compiler/subset.md#known-limits-documented-not-refused)). Code written without the subset in mind is often refused. See the [release notes](docs/release/1.0.0-notes.md) and [what the version promises](docs/release/versioning.md). 1.0.0 is not published. npm holds `crabpot` `0.1.0-alpha.0` (2026-12-15, an experimental prerelease with a macOS arm64 binary) and the placeholder `0.0.0-stage`; `crabpot-runtime` is not on PyPI.

## Build and try

Use Rust 1.100.1, Node 26.13.0 (the parity reference) and Python 3.11 or later for development validation; results on the release commit: Python 3.11: 2,381 passed, 0 failed, 2 ignored; Python 3.12: 2,376 passed, 0 failed, 2 ignored.

```sh
cargo build --locked
cargo run --locked -- --version
cargo run --locked -- examples/add.ts -o /tmp/add.py
python3 -c 'import sys; sys.path.insert(0, "/tmp"); from add import add; print(add(20, 22))'
```

The generated module contains the runtime by default; modules of one `--out-dir` run that import each other share one, written beside them. See the [CLI contract](docs/compiler/cli.md), [supported subset and limitations](docs/compiler/subset.md), [generic adapters](docs/compiler/adapters.md), and [lowering rules](docs/compiler/rules.md).

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-fail-fast
```

The root Cargo manifest is the only compiler package. `src/` contains the compiler and CLI, `python/crabpot/` the runtime source, `tests/` compiler and distribution tests, `examples/` sample programs, and `packages/` distribution tooling. No external host application is needed. See [architecture](docs/compiler/architecture.md) and [contributing](CONTRIBUTING.md).

For project infrastructure use `npm install`, `npm run check:quick` and `npm run check`. CI is manual-only. See [roadmap](ROADMAP.md), [funding](FUNDING.md) and [release gates](docs/release/infrastructure-audit.md). Publishing remains blocked.

## License

[MIT](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md), [generated-code policy](docs/legal/generated-code.md), and [migration and provenance](docs/release/compiler-import.md).
