# Roadmap

CrabPot is a standalone Rust-powered TypeScript-to-Python compiler. This roadmap is prospective, not a claim about existing compiler support.

## 0.1.0 — Prepare the kitchen

- [x] Create standalone repository and MIT license.
- [x] Establish identity, README and logo.
- [x] Implement local-first CI/Husky, native matrix, staging and tarball verification (execution evidence pending).
- [x] Prepare package manager harness, registry runbook and license policy.
- [ ] Complete infrastructure validation, lockfiles and release gates (see docs/release/infrastructure-audit.md).
- [ ] Inventory the upstream compiler's source, tests, dependencies and licenses when extraction is authorized.
- [x] Import the compiler snapshot and preserve upstream attribution (full directory history remains tracked separately).
- [x] Establish a standalone root Cargo package and CLI contract; remove host-specific code and CI dependencies.
- [ ] Complete audit of historical implementation references and migration verification.
- [x] Document supported syntax and known limitations.

## 0.2.0 — Cook consistently

- [ ] Define semantic equivalence and conformance fixtures.
- [ ] Validate types, control flow, functions, imports and diagnostics against supported TypeScript subsets.
- [ ] Add golden-output and Python execution parity tests.
- [ ] Reject unsupported constructs explicitly; avoid silent semantic drift.
- [ ] Stabilize error messages and source locations.

## 0.3.0 — Ready to serve

- [ ] Document installation, usage and examples.
- [ ] Package binaries for Linux, macOS and Windows.
- [ ] Verify actual supported platforms and reproducible release artifacts.
- [ ] Establish compatibility and versioning policies.

## 1.0.0 — First stable release

- [ ] Freeze the supported language subset and public CLI/API contract.
- [ ] Pass formatting, lint, unit, integration and parity tests.
- [ ] Verify standalone installation and release artifacts on supported platforms.
- [ ] Publish release notes and migration instructions with operator approval.

## Non-goals for the initial release

- Full TypeScript compatibility without evidence.
- Automatic package publication or modification of the originating project.
