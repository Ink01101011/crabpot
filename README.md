<p align="center"><img src="assets/logo.svg" width="180" alt="CrabPot logo: a crab cooking glass noodles"></p>

<h1 align="center">CrabPot</h1>
<p align="center"><em>Just let it cook.</em></p>
<p align="center">A standalone Rust-powered TypeScript-to-Python compiler.</p>

## Status

CrabPot 0.1.0 is in development. It is a standalone Rust crate and CLI, with an embedded standard-library-only Python runtime. It supports an explicit TypeScript subset, not the entire language. No package or binary has been published.

## Build and try

Use Rust 1.100.1, Node 26.13.0 and Python 3.14 or 3.15 for development validation.

```sh
cargo build --locked
cargo run --locked -- --version
cargo run --locked -- examples/add.ts -o /tmp/add.py
python3 -c 'import sys; sys.path.insert(0, "/tmp"); from add import add; print(add(20, 22))'
```

The generated module contains the runtime by default. See the [CLI contract](docs/compiler/cli.md), [supported subset and limitations](docs/compiler/subset.md), [generic adapters](docs/compiler/adapters.md), and [lowering rules](docs/compiler/rules.md).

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
