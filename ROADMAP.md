# Roadmap

CrabPot is a standalone Rust-powered TypeScript-to-Python compiler. This roadmap is prospective, not a claim about existing compiler support.

## 0.1.0 — Prepare the kitchen

- [x] Create standalone repository and MIT license.
- [x] Establish identity, README and logo.
- [x] Implement local-first CI/Husky, native matrix, staging and tarball verification.
- [x] Prepare package manager harness, registry runbook and license policy.
- [x] Complete infrastructure validation, lockfiles and release gates (see docs/release/distribution.md); 1.0.0 was released through them.
- [x] Inventory the upstream compiler's source, tests, dependencies and licenses ([migration](docs/release/compiler-import.md), [dependency licences](docs/release/dependency-licences.md)).
- [x] Import the compiler snapshot and preserve upstream attribution (full directory history remains tracked separately).
- [x] Establish a standalone root Cargo package and CLI contract; remove host-specific code and CI dependencies.
- [x] Verify the migration (69 of 69 files equal after the rename) and remove internal work identifiers from the user documents. Comments in source and tests keep them as history.
- [x] Document supported syntax and known limitations.

## 1.0.0 — First stable release

The definition (ordinary JS/TS modules compile with exact Node v26.13.0 parity, through a dictionary of meanings).
A box is ticked only where the evidence exists. The former 0.2.0 and 0.3.0 sections are folded into this one; what
they held and 1.0.0 does not meet is under *After 1.0.0*.

### Definition

- [x] ES modules and static CommonJS in `.ts`, `.js`, `.mjs` and `.cjs` are accepted in package mode. Evidence: #60, #65, #81; `tests/modules_esm.rs`, `tests/ms2_commonjs.rs`, `tests/mo1_module_forms.rs`.
- [ ] Ordinary ES2022+ JavaScript and TypeScript modules compile with exact Node v26.13.0 parity, as far as the gate below measures it (a frozen corpus, not every program): 11 of 16 frozen packages match, 737 of 909 differential cases match, 0 silent mismatches. Of the whole programs in `tests/corpus/ordinary`, written without regard to the subset, 23 of 41 compile and match Node.
- [x] A dictionary row loads as verified only with a Node proof. Evidence: #57, #63; `src/dictionary.rs` (`proof is required when status = "verified"`), `dictionary/proofs/`.
- [x] Every proof passes on the release commit, rows added after this draft included: 606 rows, 0 failed
- [x] `eval(string)`, `new Function(...)` and `Function(...)` compile with a warning and throw, at run time, the catchable error Node throws with `--disallow-code-generation-from-strings`. Tests: `tests/ev_values.rs`, `tests/corpus/cases/eval-class.jsonl`; gate G5:
      equal (15 of 15 eval cases)
- [x] The fixed phrase `Function('return this')` means `globalThis`. Evidence: #70; row `global.Function.return-this`, `tests/corpus/cases/fixed-phrase-globalthis.jsonl`.
- [x] `with` and dynamic `require(expr)` stay refused, at compile time or by a loud run-time stop. Evidence: #81; [subset](docs/compiler/subset.md).
- [x] Every other refusal belongs to a named, documented class with a reason; none is "other": gate G3, 0 as-is, 0 with the rename device
- [ ] No answer differs silently from Node. Not ticked: see *Known limits* in [subset](docs/compiler/subset.md), and the
      cases still open after the last review: 0 on the review's list of 38 programs (36 match, 2 stop loudly); eval-class code is compared with Node run with code generation from strings disallowed. The known limits in the subset document stay

### Gate (targets; measured on the release commit)

| Row | Target | Result |
|---|---|---|
| G1 | at least 8/16 frozen packages compile with 0 refusals and match Node on at least 20 cases each | 11 of 16 |
| G2 | corpus refusal lines <= 600 | 134 as-is, 490 with the rename device |
| G3 | 0 lines in class "other" | 0 as-is, 0 with the rename device |
| G4 | 0 silent mismatches and 0 failing (loud) verdicts | 0 |
| G5 | the eval-class cases equal Node: a catchable `EvalError` | equal (15 of 15 eval cases) |
| G6 | bantamkit: 0 refusals, every module imports, every change explained | 0 refusals, imports 88 of 88, 0 changes unexplained |
| G6b | bantamkit Node parity on a trial regeneration | trial verdict GREEN |
| G7 | ex-workflow library closure: 0 refusals | 0 refusal lines in 169 files |
| G7b | ex-workflow Node parity, all scenarios | B3 61 of 61, R16 72 of 72, methodology scenarios 23/26/23/26/25, Python pass |
| SILENT | 0 in every differential run | 0 |
| Core runtime size | <= 455,000 B source, <= 309,000 B shipped | 451,590 B source, 295,482 B shipped |
| Each runtime submodule | <= 150,000 B | largest 145,662 B |
| All runtime files | <= 1,500,000 B source, <= 1,000,000 B shipped | 1,390,597 B source, 999,200 B shipped |

### Release

- [x] Formatting, lint, unit, integration and parity tests pass: Python 3.11: 2,545 passed, 0 failed; Python 3.12 and 3.15: 2,540 passed, 0 failed
- [x] A versioning and stability page is written: [versioning](docs/release/versioning.md).
- [x] The `crabpot-runtime` wheel and sdist build reproducibly and their hashes are recorded
      ([runtime package](docs/release/runtime-package.md)): published wheel
      606eb32a309b4eedb7fe3637f591bc5de81cd09df7e4a1c650a640f463392b36
- [x] The npm packages for macOS and Linux (arm64 and x64) pass the release gate ([publishing](docs/release/distribution.md)): all four, built from the tagged commit.
- [x] The owner approves the [release notes](docs/release/1.0.0-notes.md), tags `v1.0.0` and publishes: tag `v1.0.0`, npm `crabpot@1.0.0`, PyPI `crabpot-runtime` 1.0.0.

## 1.1.0 — Compiled host compatibility and ADLC tooling

The [release plan](docs/adlc/plans/1.1.0-plan.md) covers concurrent runtime cache
initialization (#106), compiled-class Python subclass accessors (#107), and local
ADLC benchmark/build-guide deliverables (#28/#29). See the
[release notes](docs/release/1.1.0-notes.md) for scope and measured results.
ADLC trial acceptance and downstream artifact verification continue in ex-workflow (#68, #69).

## After 1.0.0

Not met by 1.0.0, and not promised by it:

- [ ] Freeze the supported language subset and the public CLI/API contract.
- [ ] Package binaries for Windows and for Linux with musl.
- [ ] Stabilize error messages and source locations.
- [ ] Complete the installation, usage and example documentation.
- [ ] Verify standalone installation and release artifacts on every supported platform.

## Non-goals for the initial release

- Full TypeScript compatibility without evidence.
- Automatic package publication or modification of the originating project.
