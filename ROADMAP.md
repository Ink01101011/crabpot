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

The definition (ordinary JS/TS modules compile with exact Node v26.13.0 parity, through a dictionary of meanings).
A box is ticked only where the evidence exists. <!-- GT1: rewrite the 0.2.0 and 0.3.0 sections above -->

### Definition

- [x] ES modules and static CommonJS in `.ts`, `.js`, `.mjs` and `.cjs` are accepted in package mode. Evidence: #60, #65, #81; `tests/modules_esm.rs`, `tests/ms2_commonjs.rs`, `tests/mo1_module_forms.rs`.
- [ ] Ordinary ES2022+ JavaScript and TypeScript modules compile with exact Node v26.13.0 parity (the gate below). <!-- GT1: evidence -->
- [x] A dictionary row loads as verified only with a Node proof. Evidence: #57, #63; `src/dictionary.rs` (`proof is required when status = "verified"`), `dictionary/proofs/`.
- [ ] Every proof passes on the release commit, rows added after this draft included. <!-- GT1: evidence -->
- [ ] `eval(string)`, `new Function(...)` and `Function(...)` compile with a warning and throw, at run time, the catchable error Node throws with `--disallow-code-generation-from-strings`. <!-- GT1: evidence -->
- [x] The fixed phrase `Function('return this')` means `globalThis`. Evidence: #70; row `global.Function.return-this`, `tests/corpus/cases/fixed-phrase-globalthis.jsonl`.
- [x] `with` and dynamic `require(expr)` stay refused, at compile time or by a loud run-time stop. Evidence: #81; [subset](docs/compiler/subset.md).
- [ ] Every other refusal belongs to a named, documented class with a reason; none is "other". <!-- GT1: evidence -->
- [ ] No answer differs silently from Node. <!-- GT1: evidence, including the "Known limits" list in docs/compiler/subset.md -->

### Gate (targets; measured on the release commit)

| Row | Target | Result |
|---|---|---|
| G1 | at least 8/16 frozen packages compile with 0 refusals and match Node on at least 20 cases each | <!-- GT1: measured --> |
| G2 | corpus refusal lines <= 600 | <!-- GT1: measured --> |
| G3 | 0 lines in class "other" | <!-- GT1: measured --> |
| G4 | 0 silent mismatches and 0 failing (loud) verdicts | <!-- GT1: measured --> |
| G5 | the eval-class cases equal Node: a catchable `EvalError` | <!-- GT1: measured --> |
| G6 | bantamkit: 0 refusals, every module imports, every change explained | <!-- GT1: measured --> |
| G6b | bantamkit Node parity on a trial regeneration | <!-- GT1: measured --> |
| G7 | ex-workflow library closure: 0 refusals | <!-- GT1: measured --> |
| G7b | ex-workflow Node parity, all scenarios | <!-- GT1: measured --> |
| SILENT | 0 in every differential run | <!-- GT1: measured --> |
| Core runtime size | <= 455,000 B source, <= 309,000 B shipped | <!-- GT1: measured --> |
| Each runtime submodule | <= 150,000 B | <!-- GT1: measured --> |
| All runtime files | <= 1,500,000 B source, <= 1,000,000 B shipped | <!-- GT1: measured --> |

### Release

- [ ] Formatting, lint, unit, integration and parity tests pass. <!-- GT1: evidence -->
- [ ] The owner approves the [release notes](docs/release/1.0.0-notes.md), tags `v1.0.0` and publishes.

## After 1.0.0

Not met by 1.0.0, and not promised by it:

- [ ] Freeze the supported language subset and the public CLI/API contract.
- [ ] Package binaries for Linux, macOS and Windows.
- [ ] Verify standalone installation and release artifacts on every supported platform.

## Non-goals for the initial release

- Full TypeScript compatibility without evidence.
- Automatic package publication or modification of the originating project.
