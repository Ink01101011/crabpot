<p align="center"><img src="assets/logo.svg" width="180" alt="CrabPot logo: a crab cooking glass noodles"></p>

<h1 align="center">CrabPot</h1>
<p align="center"><em>Just let it cook.</em></p>
<p align="center">A Rust-powered TypeScript-to-Python compiler.</p>

## Status

Compiler prototype imported from Bantamkit's `release/1.0.0` at [`7a760ea`](https://github.com/Ink01101011/bantamkit/commit/7a760ea689482f8617cdd3a682abbf2ce8a418be). The standalone Rust compiler is in [`prototype/`](prototype/); the Bantamkit-specific host inputs and regression tests are in [`tools/ts2py-bantamkit/`](tools/ts2py-bantamkit/). This is an upstream snapshot, not a published CrabPot release.

To test the standalone compiler locally (Rust, Python 3 and Node are required):

```sh
cargo test --locked --manifest-path prototype/Cargo.toml
```

Host integration tests reference Bantamkit's runtime and fixtures outside the imported directories; those upstream dependencies are not included. See [import notes](prototype/IMPORT.md).

## Concept

TypeScript goes in, Rust does the cooking, Python comes out. The mascot is inspired by Thai crab with glass noodles (ปูอบวุ้นเส้น).

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the extraction plan and release criteria.

## Development

Development is local-first on release/0.1.0. Install Node 20+, npm, Python 3 and Rust; run `npm install` to configure Husky (lockfile bootstrap pending), `npm run check:quick` for quick checks and `npm run check` for full checks. Optional `npm run check:managers` exercises installed package managers. GitHub workflows on this branch are manual only. No publishing workflow is enabled. See [audit and release gates](docs/release/infrastructure-audit.md).

## Contributing and supporting

CrabPot welcomes [contributions](CONTRIBUTING.md) and [project support](FUNDING.md).

## License

[MIT](LICENSE)

See [licensing policy](docs/legal/licensing.md), [generated code and runtime](docs/legal/generated-code.md), and [third-party notice inventory](THIRD_PARTY_NOTICES.md). Distribution compliance review is pending compiler import.
