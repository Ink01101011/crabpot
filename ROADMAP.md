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

## 1.0.0 — First stable release

The definition (ordinary JS/TS modules compile with exact Node v26.13.0 parity, through a dictionary of meanings).
A box is ticked only where the evidence exists. The former 0.2.0 and 0.3.0 sections are folded into this one; what
they held and 1.0.0 does not meet is under *After 1.0.0*. `<GATE:...>` marks what the final gate still has to give.

### Definition

- [x] ES modules and static CommonJS in `.ts`, `.js`, `.mjs` and `.cjs` are accepted in package mode. Evidence: #60, #65, #81; `tests/modules_esm.rs`, `tests/ms2_commonjs.rs`, `tests/mo1_module_forms.rs`.
- [ ] Ordinary ES2022+ JavaScript and TypeScript modules compile with exact Node v26.13.0 parity, as far as the gate below measures it (a frozen corpus, not every program): `<GATE:parity>`. Of the whole programs in `tests/corpus/ordinary`, written without regard to the subset, `<GATE:ordinary>` compile and match Node.
- [x] A dictionary row loads as verified only with a Node proof. Evidence: #57, #63; `src/dictionary.rs` (`proof is required when status = "verified"`), `dictionary/proofs/`.
- [ ] Every proof passes on the release commit, rows added after this draft included: `<GATE:dict_rows>`
- [ ] `eval(string)`, `new Function(...)` and `Function(...)` compile with a warning and throw, at run time, the catchable error Node throws with `--disallow-code-generation-from-strings`. Tests: `tests/ev_values.rs`, `tests/corpus/cases/eval-class.jsonl`; gate G5:
      `<GATE:g5>`
- [x] The fixed phrase `Function('return this')` means `globalThis`. Evidence: #70; row `global.Function.return-this`, `tests/corpus/cases/fixed-phrase-globalthis.jsonl`.
- [x] `with` and dynamic `require(expr)` stay refused, at compile time or by a loud run-time stop. Evidence: #81; [subset](docs/compiler/subset.md).
- [ ] Every other refusal belongs to a named, documented class with a reason; none is "other": gate G3, `<GATE:g3>`
- [ ] No answer differs silently from Node. Not ticked: see *Known limits* in [subset](docs/compiler/subset.md), and the
      cases still open after the last review: `<GATE:open_silent_cases>`

### Gate (targets; measured on the release commit)

| Row | Target | Result |
|---|---|---|
| G1 | at least 8/16 frozen packages compile with 0 refusals and match Node on at least 20 cases each | `<GATE:g1>` |
| G2 | corpus refusal lines <= 600 | `<GATE:g2>` |
| G3 | 0 lines in class "other" | `<GATE:g3>` |
| G4 | 0 silent mismatches and 0 failing (loud) verdicts | `<GATE:g4>` |
| G5 | the eval-class cases equal Node: a catchable `EvalError` | `<GATE:g5>` |
| G6 | bantamkit: 0 refusals, every module imports, every change explained | `<GATE:g6>` |
| G6b | bantamkit Node parity on a trial regeneration | `<GATE:g6b>` |
| G7 | ex-workflow library closure: 0 refusals | `<GATE:g7>` |
| G7b | ex-workflow Node parity, all scenarios | `<GATE:g7b>` |
| SILENT | 0 in every differential run | `<GATE:silent>` |
| Core runtime size | <= 455,000 B source, <= 309,000 B shipped | `<GATE:core_size>` |
| Each runtime submodule | <= 150,000 B | `<GATE:submodule_size>` |
| All runtime files | <= 1,500,000 B source, <= 1,000,000 B shipped | `<GATE:all_size>` |

### Release

- [ ] Formatting, lint, unit, integration and parity tests pass: `<GATE:tests>`
- [x] A versioning and stability page is written: [versioning](docs/release/versioning.md).
- [ ] The `crabpot-runtime` wheel and sdist build reproducibly and their hashes are recorded
      ([runtime package](docs/release/runtime-package.md)): `<GATE:wheel_sha256>`
- [ ] The owner approves the [release notes](docs/release/1.0.0-notes.md), tags `v1.0.0` and publishes.

## After 1.0.0

Not met by 1.0.0, and not promised by it:

- [ ] Freeze the supported language subset and the public CLI/API contract.
- [ ] Package binaries for Linux, macOS and Windows.
- [ ] Stabilize error messages and source locations.
- [ ] Complete the installation, usage and example documentation.
- [ ] Verify standalone installation and release artifacts on every supported platform.

## Non-goals for the initial release

- Full TypeScript compatibility without evidence.
- Automatic package publication or modification of the originating project.
