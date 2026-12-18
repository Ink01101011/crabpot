# B3 spec — portable dependency compilation and generic adapter boundaries

Issue: [crabpot #27](https://github.com/Ink01101011/crabpot/issues/27) (ADLC B3). Charter:
[ex-workflow #59](https://github.com/Ink01101011/ex-workflow/issues/59). Branch: `experimental/adlc`.
Plan: [`docs/adlc/plans/B3-plan.md`](../plans/B3-plan.md). This spec is the binding authority for every B3 task:
each task names the requirement it serves, and B3 is done only when every requirement below has passing proof.

## Measured closure (plan time, crabpot 12a5014)

The closure is what ex-workflow's pure core reaches, measured as `.shiftwork/harness/closure.py` does (relative
`import`/`export ... from` specifiers resolved to `<x>.ts` or `<x>/index.ts`, transitively):

| Input | Pin | Files | Entry points |
|---|---|---|---|
| ex-workflow | commit `1a3b7111915c6624479da74483bbbf41be04f196` (`main`, = `feat/adlc` source) | 41 | every non-test `.ts` under `src/core` and `src/common` |
| ex-flow | tag `1.1.1` = `5490108745ecc0ce4a084fbd9211f28ede507955` | 11 | `src/index.ts` (ex-workflow imports the bare `ex-flow`) |
| exsorted | tag `1.2.3` = `a32224305b41141693f9c8cbc55a02b53d0534bc` | 31 | what ex-flow imports through `exsorted/base` and `exsorted/non-compare` |

The 83 files and their SHA-256 are listed in `tests/fixtures/b3_closure/inputs.sha256`. ex-workflow's core closure
imports one bare package (`ex-flow`) and nothing else outside itself: no Node builtin, no I/O module. It contains no
`async`, `await` or `Promise`. Compiled in one call (`--package-root src --package ex-flow=../ex-flow/src --package
exsorted=../exsorted/src --package exsorted/base=... --package exsorted/non-compare=...`), the plan-time compiler
refuses **115** constructs; the full list is `docs/adlc/b3-baseline-refusals.txt`. Refusals nested inside a refused
construct are not reported, so more may surface as these are fixed (the plan re-measures after wave 1).

## Requirements

Each requirement is observable and has one proof. "Answers as Node" means: the generated Python, run on CPython
3.15, prints byte-identical output to Node 26.13.0 running the same TypeScript.

### R1 — Zero refusals across the measured closure
The 83 pinned files compile in one call with exit status 0, writing one Python module per input.
Proof: `python3 scripts/adlc-b3-closure.py compile --ex-workflow <ckout> --ex-flow <ckout> --exsorted <ckout>
--compiler target/debug/crabpot` prints `"refusals": 0` and exits 0 (task T24).

### R2 — Each construct the closure needs is supported generically, answering as Node
Every refusal class in the baseline is resolved by a general compiler or runtime rule, proven on a generic
fixture under `tests/fixtures/b3/` (no project names), with the pinned Node output beside it. Where JS semantics
cannot be matched, the construct is refused at compile time or at run time, never approximated.

| Id | Construct | Baseline sites | Proof (cargo test target) |
|---|---|---|---|
| R2.1 | `Object.values` | 13 + cascades | `b3_object_values` |
| R2.2 | `Object.freeze` / `Object.isFrozen` of a plain object or array | 1 + module-level freezes | `b3_freeze` |
| R2.3 | `Array.prototype.at` / `findIndex` / `flat`, `String.prototype.at` | 3 | `b3_array_methods` |
| R2.4 | A data property whose name is a builtin method's (`ev.at`) read as a value | 4 | `b3_member_data` |
| R2.5 | A call of a function held in a property (`this.options.tieBreaker(a, b)`) | 15 | `b3_field_call` |
| R2.6 | Optional call (`m.hook?.(x)`, `f?.(x)`) | 2 | `b3_optional_call` |
| R2.7 | Object-literal method shorthand without `this` / `super` / `arguments` | 2 | `b3_object_method` |
| R2.8 | Computed property keys of a primitive value | 3 | `b3_computed_key` |
| R2.9 | A function defined inside a loop, capturing per-iteration bindings | 3 | `b3_loop_closure` |
| R2.10 | `++` / `--` / compound assignment on a property of a side-effect-free chain, as a statement or a value | 8 | `b3_prop_update` |
| R2.11 | Assignment and logical assignment (`=`, `??=`, `\|\|=`, `&&=`) to a local used as a value | 4 | `b3_assign_expr` |
| R2.12 | Object rest in a destructuring declaration (`const { a: _x, ...rest } = o`) | 6 | `b3_object_rest` |
| R2.13 | Destructuring parameters (array; object, with rest) | 2 | `b3_pattern_params` |
| R2.14 | Rest parameters and spread arguments | 3 + cascades | `b3_rest_params` |
| R2.15 | A `switch` case whose body is a block ending in `break` or an exit; a last clause that runs off the end | 3 | `b3_switch_block` |
| R2.16 | The comma operator in a value | 1 | `b3_comma` |
| R2.17 | `do ... while` with no `continue` to it | 1 | `b3_do_while` |
| R2.18 | An Error subclass constructor with statements before `super(...)` that touch no `this` | 1 | `b3_error_prologue` |
| R2.19 | `new WeakMap()` / `new WeakSet()` | 2 | `b3_weak` |
| R2.20 | `Math.round`; `Date.parse` of an ISO date-time string | 2 | `b3_round_parse` |
| R2.21 | `localeCompare` per the owner ruling | 2 | `b3_locale_compare` |
| R2.22 | `globalThis.structuredClone` / `structuredClone` per the owner ruling | 2 | `b3_structured_clone` |
| R2.23 | `export { default as X } from "./m"`, and a class imported through such a re-export (`new`, `instanceof`) | 3 + cascades | `b3_reexport_default` |
| R2.24 | An object-literal method whose comments (not its code) name `this` / `super` / `arguments` / `new.target` (B3-RM re-measure) | 1 | `b3_method_comment` |

Owner rulings (binding, 2026-12-18):
- **localeCompare**: ICU root collation for ASCII (what Node's default `en-US` gives for ASCII): C0 controls and DEL
  ignorable, primary order `\t \n \v \f \r` space `_ - , ; : ! ? . ' " ( ) [ ] { } @ * / \ & # % ` ^ + < = > | ~ $`
  digits letters, case compared only on ties (lower first); a non-ASCII operand raises TypeError (outside the
  subset) at run time. Locales/options arguments stay refused at compile time.
- **structuredClone**: `typeof globalThis.structuredClone === "function"`; a deep clone of subset values (plain
  object, array including holes, Map, Set, primitives) that keeps cycles and shared references; a class instance or
  a function raises TypeError (outside the subset) at run time.

### R3 — The compiled closure answers as Node (semantic oracle)
A driver (TypeScript, test-only, generic: it calls the closure's public functions and prints JSON) compiled together
with the closure prints on Python 3.15 byte-for-byte what Node 26.13.0 prints running the pinned TypeScript sources
through `tests/fixtures/b3_closure/node-hooks.mjs` (a resolve/load hook: extensionless specifiers, the bare packages,
and type-only names imported without `type`). The scenarios cover, each as its own JSON line:
- R3.a scheduler tie-breaks: priority ascending and descending, deadline strategy, weight strategy, a custom
  `tieBreaker`, `tieFallbackPolicy` `insertion` / `id-asc` / `id-desc`, level and throughput modes, resource and
  concurrency caps with deferrals and metrics;
- R3.b negative cases: a dependency cycle (error class, `code`, `message`, diagnostics, cycle path), a missing
  dependency, a duplicate id, an invalid option;
- R3.c sorting reached through the closure: stable batch order on equal keys, `-0` / `NaN` keys where reachable;
- R3.d error classes: `WorkflowError` and `ExFlowRuntimeError` — `instanceof Error`, `name`, `message`, `code`,
  `toJSON()`;
- R3.e JSON and `undefined`: `JSON.stringify` of plans, briefs and errors with `undefined` fields (omitted) and
  array slots (`null`);
- R3.f Unicode: non-ASCII and astral ids under the `insertion` policy and in JSON output; non-ASCII ids under
  `id-asc` raise TypeError in Python (the ruling) — proven as a Python-only assertion, not a parity line;
- R3.g async boundary: not reachable — proof is `grep -cE '\basync\b|\bawait\b|Promise' <closure files>` = 0,
  recorded by the closure script.

Proof: `python3 scripts/adlc-b3-closure.py parity ...` exits 0 and prints `"parity": "PASS"` with the scenario
count (task T25).

### R4 — Byte-identical output from the same inputs
The same pinned inputs, compiler binary and options give the same output tree: same file names and the same
SHA-256 per file across two runs, and across two different checkout locations of the inputs.
Proof: `python3 scripts/adlc-b3-closure.py repro ...` exits 0 (T24). Every `tests/b3_*.rs` also compiles its
fixture twice and requires identical bytes (`tests/b3_support/mod.rs`).

### R5 — Unsupported syntax fails loudly with no partial output
A refused construct anywhere in a multi-module call exits 1, prints `path:line:col: unsupported ...` for each
refusal on stderr, and writes no file (the output directory is absent or empty).
Proof: `python3 scripts/adlc-b3-closure.py refuse ...` (T24) injects one refused construct into a copy of the closure
and checks all three; existing `tests/refusals.rs` stays green.

### R6 — Pinned inputs, runtime versions and checksums
The closure script verifies the three pins (commit SHAs above) and every input's SHA-256 against
`tests/fixtures/b3_closure/inputs.sha256`, refusing to run on any mismatch, and records in its evidence JSON: crabpot
commit, compiler binary SHA-256, `crabpot --version`, `Cargo.lock` SHA-256, `rustc -V`, `node --version` (26.13.x),
CPython version (3.15.x), runtime (`python/crabpot/runtime.py`) SHA-256, output-tree SHA-256 list.
Proof: `python3 scripts/adlc-b3-closure.py evidence ...` (T24).

### R7 — Coverage record
`docs/adlc/b3-coverage.md` lists: the 83 compiled files; what is not compiled and why (ex-workflow outside
`src/core` + `src/common`, ex-flow `react/` and `playground.ts`, exsorted modules ex-flow does not reach); adapters
and Node builtins used (none expected); every run-time refusal point the closure can reach (non-ASCII
`localeCompare`, `structuredClone` of an instance or function, `Date.parse` of a non-ISO or local date-time)
 with the ruling behind each; the baseline and final refusal counts.
Proof: the file exists, and the reviewer checks each list against `scripts/adlc-b3-closure.py evidence` (T26).

### R8 — Diagnostics and source mapping documented
`docs/compiler/subset.md` documents every construct R2 adds (what is accepted, what stays refused, the run-time
refusals) and the diagnostic format `path:line:col: unsupported <construct>: <source excerpt>`; the coverage record
states how an output module maps back to its input (package layout, `--package` names).
Proof: one `subset.md` entry per R2 row, checked by the reviewer (T26).

### R9 — Generic compiler, no hand-ported logic
No compiler source names a project: `grep -nE '"[^"]*(ex-flow|exFlow|exsorted|ex-workflow|exwf)[^"]*"' src/*.rs`
prints nothing. No Python domain logic is written by hand: the closure's Python is only crabpot output plus the
shipped runtime. Fixtures under `tests/fixtures/b3/` are generic. Consumer repos are not modified or renamed.
Proof: the grep (every reviewer), and B3-REV's read of the diff.

### R10 — Gates stay green
`cargo fmt --all -- --check && cargo clippy --locked --all-targets --all-features -- -D warnings &&
CRABPOT_PYTHON=python3.15 cargo test --locked --all-features` passes at every task commit (baseline 274 passed,
0 failed). Proof: each task's report; B3-REV reruns at the final SHA.

### R11 — Evidence handoff
B3-REV drafts the #27 evidence comment (pins, test logs, coverage, rulings, go/no-go) in
`.shiftwork/reports/B3-REV-comment.md`. Posting it, and closing #27, are the coordinator's and owner's actions.

## Out of scope (copied from #27)

No production rollout, package publish, automatic user-state migration, second workflow authority, or duplicate
hand-written Python domain logic. Record newly discovered prerequisites on the charter.

## Evidence list the issue's Handoff asks for

- implementation: the B3 commits on `experimental/adlc` (one per task) and `docs/compiler/subset.md`;
- pinned inputs: `tests/fixtures/b3_closure/inputs.sha256` and the evidence JSON of `scripts/adlc-b3-closure.py`;
- test logs: the gate output at the final SHA and the `parity` / `repro` / `refuse` runs;
- coverage and uncompiled dependencies: `docs/adlc/b3-coverage.md`;
- failure / no-go: stated explicitly in the #27 comment if any requirement lacks proof.
