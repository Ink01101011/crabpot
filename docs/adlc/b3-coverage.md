# ADLC B3 (#27): coverage record

Scope: the pinned ex-workflow pure core (`src/core` and `src/common`) and what it reaches in ex-flow and exsorted, compiled by crabpot in one call and compared with Node 26.13.0. Spec: `docs/adlc/specs/B3-spec.md`. This is a record of evidence, not a verdict: whether B3 is GO is decided by the B3-REV review.

Everything under "Observed" below was produced by re-running the commands at crabpot HEAD `afb708c84394df4d31466feb7900358c675f847e` (re-run for the B3-REVF2 fix round, the final code commit before this document; the first record was taken at `fa2083d`, before B3-X6 changed the compiler and runtime) on branch `experimental/adlc`, with `target/debug/crabpot` built from that tree. Host tools reported by `evidence`: node v26.13.0, Python 3.15.2 (`python3.15`), rustc 1.100.1. Numbers that the script pins (manifest hash, counts) were observed equal to the pins.

## Pins

| Input | Pin | Checked as |
|---|---|---|
| ex-workflow | `1a3b7111915c6624479da74483bbbf41be04f196` | `evidence` prints it under `pins` |
| ex-flow | `5490108745ecc0ce4a084fbd9211f28ede507955` (tag 1.1.1) | same |
| exsorted | `a32224305b41141693f9c8cbc55a02b53d0534bc` (tag 1.2.3) | same |

Inputs are staged with `git archive` at these commits, never from a working tree, so a checkout may sit anywhere but must hold the pinned commit. The input list is `tests/fixtures/b3_closure/inputs.sha256`: **83 files** (ex-workflow 41, ex-flow 11, exsorted 31), manifest sha256 `92ba7bf12696f6a7796361eafda42a5bcfe32d7f2974b084017f3fc41b8f1906` (`manifest_sha256` and `manifest_files: 83` in the evidence output).

## Observed at HEAD

Re-recorded at the DR (#48) fix round HEAD (DR-T12F1): DR changed the emitted regex form (every regex literal is now a run-time RegExp object), so the reproducibility sha256, the compiler sha256 and the runtime sha256 below are new; parity (61/61, same output sha256), refusals (0) and the import count are unchanged.

| Check | Result |
|---|---|
| compile (one call, exit status) | 0 |
| refusals | **0** (baseline at plan time: 115, `docs/adlc/b3-baseline-refusals.txt`) |
| modules imported on Python 3.15.2 | **67**, import failures **0** |
| output files | 68 = 67 modules + `_crabpot_runtime.py` |
| barrel-skipped inputs | **16** (83 = 67 + 16), listed below |
| `async` functions in the closure | 0 (`async_count`) |
| reproducibility (3 compiles, different hash seed, `TZ`, clock, staging path) | identical, 68 files, outputs sha256 `cc946fbfada2ca16e92b03943892c9db7c8f81acbb2091de5ce31b18fcd97172` |
| fail-closed (`refuse`: a loose-equality line appended to a copy) | exit 1, refused at `src/common/compare-runs.ts:309:50` (`unsupported loose equality other than == null`), output directory empty |
| parity, Node 26.13.0 vs Python 3.15.2 | **61/61** scenarios matched, 0 mismatched |
| Node output sha256 | `362a43a623a9ce901732a2a70e6b2fd1325a2585f809750d9503c219b3b37dc7` |
| Python output sha256 | `362a43a623a9ce901732a2a70e6b2fd1325a2585f809750d9503c219b3b37dc7` (equal; the Python run is repeated under two hash seeds and must not differ) |
| non-ASCII ids under `id-asc` | raise `TypeError: crabpot: localeCompare of text outside ASCII is outside the subset` (the pinned ruling) |
| `python3.15 tests/adlc_b3_closure_script.py` | 15 tests, OK (about 22 s) |
| cargo gates | fmt and clippy clean, 491 passed, 0 failed (DR-T12F1) |

Also reported by `evidence`: compiler sha256 `6751c727084a50e105bb6aa6d119fb06117e6520f99729a63c5edb0f6b591d7b` (a debug build on this host; it will differ on another), `runtime_py_sha256` `97c9c174a9ff1b4c29bbff1f44c86752dd21840bc1cb6377117ae71685cc870b`, `Cargo.lock` sha256 `37f3b17363948297dc1d6e6ace6f4ede2d2dcaee0d538a69b0df41c12e90d638`.

## How to run it

Needs: the three local checkouts (each holding its pinned commit), Python 3.15 (`python3.15`), Node 26.13.0, and a built compiler. Nothing runs these automatically (they are not part of `cargo test`), and without the local pinned checkouts they cannot run.

```
export PATH=$HOME/.cargo/bin:$PATH CRABPOT_PYTHON=python3.15
cargo build --locked            # target/debug/crabpot; then: git checkout Cargo.lock
python3.15 scripts/adlc-b3-closure.py \
  --ex-workflow <ex-workflow checkout> --ex-flow <ex-flow checkout> --exsorted <exsorted checkout> \
  --compiler target/debug/crabpot evidence
python3.15 scripts/adlc-b3-closure.py \
  --ex-workflow <ex-workflow checkout> --ex-flow <ex-flow checkout> --exsorted <exsorted checkout> \
  --compiler target/debug/crabpot parity
```

Each command prints one JSON object (`"result": "PASS"` for `evidence`, `"parity": "PASS"` for `parity`) and exits 0; on any failure it prints `FAIL: <reason>` on stderr and exits non-zero. `evidence` runs `compile`, `repro` and `refuse` itself; they can also be run alone (`compile`, `repro`, `refuse`). Add `--keep <fresh dir>` to keep the scratch output. The `parity` command compiles the driver `tests/fixtures/b3_closure/driver.ts` (its 61 scenarios are pinned by name, and the file by sha256, in the script, so a weakened or edited driver fails) with the closure, runs it under Node (through an ESM resolver hook that maps the bare package names) and under Python, and compares the two outputs line by line.

The script's own negative tests (forged header, extra or changed input, a skipped emitted module and similar) are run by hand:

```
CRABPOT_PYTHON=python3.15 python3.15 tests/adlc_b3_closure_script.py
```

It needs the same checkouts and `target/debug/crabpot`. By default it looks for ex-workflow at `/Users/kktest/Documents/Codex/adlc-wt/ex-workflow` and for ex-flow and exsorted under `~/Documents/Projects/`; set `B3_EX_WORKFLOW`, `B3_EX_FLOW` and `B3_EXSORTED` to use other checkouts.

The compile call the script makes passes `--runtime-module ._crabpot_runtime` (one shared runtime, so an instance of one module's class is an object of every module), `--package-root src`, `--package ex-flow=../ex-flow/src`, `--package exsorted=../exsorted/src`, `--package exsorted/base=../exsorted/src/sorted/base` and `--package exsorted/non-compare=../exsorted/src/sorted/non-compare`.

## How outputs map to inputs

One Python module per compiled input, named from the input's path relative to its package root, with `-` turned into `_` and `.ts` into `.py`; a directory with an `index.ts` becomes `__init__.py`. `--package-root src` roots ex-workflow's `src/core/*` and `src/common/*` at `core/` and `common/`; each `--package name=path` makes a bare specifier a package. In the output directory (examples from the observed compile):

| Input (at the pin) | Output |
|---|---|
| `ex-workflow/src/common/compare-runs.ts` | `common/compare_runs.py` |
| `ex-workflow/src/core/accounting.ts` | `core/accounting.py` |
| `ex-flow/src/core/ex-flow.ts` | `ex_flow/core/ex_flow.py` (package `ex-flow`) |
| `ex-flow/src/index.ts` | `ex_flow/__init__.py` |
| `exsorted/src/sorted/base/merge/mergeSort.ts` | `exsorted/sorted/base/merge/merge_sort.py` (package `exsorted`) |
| `exsorted/src/sorted/non-compare/radix/radixSort.ts` | `exsorted/sorted/non_compare/radix/radix_sort.py` (package `exsorted`, sub-path `exsorted/non-compare`) |
| (runtime) | `_crabpot_runtime.py` |

Each module carries a header naming its source; the script cross-checks every emitted file against the manifest and fails if a manifest input has neither a module nor a pinned barrel skip.

## Not compiled

**Barrel-skipped inputs (16)**: modules the compiler leaves out because they only load other modules and no kept module needs them (the pinned set, `BARREL_SKIPPED` in the script; the script fails if one of them is written or if another input silently disappears):

- `exsorted/src/sorted/base/bubble/bubbleSort.ts`
- `exsorted/src/sorted/base/bubble/index.ts`
- `exsorted/src/sorted/base/heap/heapSort.ts`
- `exsorted/src/sorted/base/heap/index.ts`
- `exsorted/src/sorted/base/insertion/index.ts`
- `exsorted/src/sorted/base/insertion/insertionSort.ts`
- `exsorted/src/sorted/base/quick/index.ts`
- `exsorted/src/sorted/base/quick/quickSort.ts`
- `exsorted/src/sorted/base/selection/index.ts`
- `exsorted/src/sorted/base/selection/selectionSort.ts`
- `exsorted/src/sorted/non-compare/bucket/bucketSort.ts`
- `exsorted/src/sorted/non-compare/bucket/index.ts`
- `exsorted/src/sorted/non-compare/counting/countingSort.ts`
- `exsorted/src/sorted/non-compare/counting/index.ts`
- `exsorted/src/sorted/non-compare/pigeonhole/index.ts`
- `exsorted/src/sorted/non-compare/pigeonhole/pigeonholeSort.ts`

**Dependencies outside the closure** (not inputs at all; measured by listing `src/**/*.ts` at each pin, so reasons are as the spec states them, not re-derived here):

- ex-workflow: everything outside `src/core` and `src/common`. At the pin that is `src/` (top-level files), `src/adapters`, `src/cli`, `src/interface`, `src/methodologies/{experimentation,investigation,kanban,scrum,waterfall}`, `src/policies` and `src/schema`. Reason: the entry points of the closure are the non-test `.ts` files of `src/core` and `src/common` only; the spec measures what that pure core reaches. Test files under `src/core` and `src/common` are not entry points either.
- ex-flow: `src/react/` (with `hooks/` and `types/`), `src/playground.ts` and `src/__test__/` (all three exist at the pin). Reason: the closure enters ex-flow through `src/index.ts` only; that these three are not reached was taken from the spec's measurement (11 files), not re-derived here, so it is unverified beyond the file count.
- exsorted: the sorts ex-flow does not import through `exsorted/base` and `exsorted/non-compare`: `src/sorted/meme`, `src/sorted/parallel`, `src/sorted/standard`, `src/playground` and the parts of `src/utils` that no compiled module imports. Reason: outside the import closure.

**Adapters and Node builtins used: none.** The closure imports one bare package (`ex-flow`, and through it `exsorted`) and no Node builtin; there is no I/O module and no `async` (spec, and `async_count: 0` above).

## Run-time refusal points

Refusals that remain are `TypeError("crabpot: ... is outside the subset")` at run time, never a different answer. The ones the closure's plan named, with their rulings (details and the full construct list: `docs/compiler/subset.md`, section *ADLC B3 (#27)* and *Known limits*):

| Point | Ruling |
|---|---|
| `localeCompare` with a non-ASCII operand | refuse; the parity driver pins the refusal text (`id-asc`, above). ASCII follows ICU root collation; the default-locale limit is stated in *Known limits* |
| `structuredClone` of a class instance or a function | refuse (owner ruling for class instances); also nesting past 1000 levels |
| `Date.parse` of a non-ISO string, of a local date-time (no `Z` or offset), or of a non-string | refuse |
| writes to a frozen value on a compiled fast path | **not a refusal**: each emitted inline write is guarded and throws Node's TypeError (B3-T2 ruling, 2026-12-18; the plan's earlier "known limit" wording was superseded). `Object.freeze` of a Map, Set or function is refused |

Cases where Node answers and crabpot refuses (WeakMap and WeakSet stringification, `.size` and `Object.keys`; further `Date.parse` forms; date-only strings Node answers `NaN`; the default-locale limit; `structuredClone` of class instances; nesting deeper than 1000; the `__proto__` key) are listed under *Known limits* in `docs/compiler/subset.md`.

## From 115 refusals to 0

The plan-time compiler refused 115 constructs in this closure (`docs/adlc/b3-baseline-refusals.txt`); a wave-2 re-measure listed one more (`docs/adlc/b3-wave2-refusals.txt`). Each R2 row of the spec (24 rows, R2.1 to R2.24) was implemented as a generic construct with a Node-pinned fixture `tests/fixtures/b3/tNN_*.ts` and a test `tests/b3_*.rs`; none of the compiler's source names a project. The final compile refuses 0 inputs (observed above).

## What this record does not show

- Parity is 61 scenarios of one pinned driver at the ex-workflow pin; it is not a proof for other inputs or other programs.
- The reports of the fix rounds and reviews list minor carry-over items (for example unpinned edge cases in `b3_array_methods` and `b3_member_data`, the `t20_round_parse.ts` duplicate case, closure-script hardening) that are left to the B3-REV review; they are not listed here.
- Node v26.13.0 and Python 3.15.2 are the only versions observed. Runs under another Node default locale were not observed (see the `localeCompare` limit).
- The B2 report-direct fixtures exist only on ex-workflow `feat/adlc`, not at the pin; replaying them is a separate step after crabpot B3 (ledger, B3-T25).
