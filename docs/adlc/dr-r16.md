# DR R16: replay of the ADLC contract (DR-T5 early run, DR-T17 final run)

The early run (DR-T5) is the first section; the final run (DR-T17) is the last. Crabpot compiles the ex-workflow ADLC contract, including `src/schema/validate.ts` (`new RegExp(schema.pattern, "u")`),
and every one of the 72 fixture cases answers as Node 26.13.0 does. No refusal.

- crabpot: `595ae9163ec1f63a1dc254bce9fa4cf0cb54e114` (branch `feat/dynamic-regexp`, `cargo build` debug)
- ex-workflow: `4c787ac3c0a68f29fffd6c1f8c30766985545e5c` (staged with `git archive 4c787ac src test/fixtures`; never modified)
- Node: v26.13.0; Python: 3.15

## Commands (both runs)

One command, from a crabpot checkout (paths resolve against the current directory; `--ex-workflow`, `--ex-flow`
and `--exsorted` default to `../ex-workflow`, `../ex-flow` and `../exsorted`, which exist only if those checkouts sit beside this
one, so pass them explicitly otherwise; the script stops with the flag to set when a path is missing; the compiler
defaults to `target/debug/crabpot`):

```
cargo build --locked
scripts/dr-r16/run.sh --ex-workflow ../ex-workflow --ex-flow ~/Documents/Projects/ex-flow \
  --exsorted ~/Documents/Projects/exsorted --compiler target/debug/crabpot --rev 4c787ac --scratch <fresh dir>
```

The runner stages ex-workflow with `git archive 4c787ac src test/fixtures` (never modified), builds the file list
from `src/schema/*.ts` and `src/common/adlc/*.ts` minus every `*.test.ts`, adds `src/common/independence.ts` and
`src/core/errors.ts`, and passes each file as a separate argument (bash arrays, no word splitting). It runs
`crabpot --out-dir ... --runtime-module ._crabpot_runtime --package-root src --package ex-flow=... --package
exsorted=... --package exsorted/base=... --package exsorted/non-compare=...`, copies the output to `pkg/ex_workflow`
beside `crabpot --emit-runtime`, runs `scripts/dr-r16/node_driver.mjs` under Node and `scripts/dr-r16/py_driver.py` under
`PYTHONHASHSEED` 0 and 4242, runs `scripts/dr-r16/import_scan.py` on the package without the runtime, and prints the
table, the three output hashes and `R16 PASS` (exit 0) or `R16 FAIL`. The Python driver formats a non-integer number as
JavaScript's `Number#toString` does (`1e-7`, not `1e-07`; checked against Node on 24 values).

## Result of the early run (DR-T5, crabpot 595ae91)

| kind | cases | matched | mismatched | refused |
| --- | ---: | ---: | ---: | ---: |
| document | 7 | 7 | 0 | 0 |
| report | 20 | 20 | 0 | 0 |
| ledger | 10 | 10 | 0 | 0 |
| grant | 14 | 14 | 0 | 0 |
| negotiate | 4 | 4 | 0 | 0 |
| report-direct | 17 | 17 | 0 | 0 |
| **total** | **72** | **72** | **0** | **0** |

The Node and Python outputs are byte-identical at both `PYTHONHASHSEED` 0 and 4242.

Fingerprint: `FINGERPRINT f27a5f160a54e0a2566f939ea1267a90fde892b86a26d56046df0105f810c390 bytes=16175`
(`FINGERPRINT_SER` is the same hash).

Import scan (20 files, runtime excluded): 0 violations; relative-import targets only
`_crabpot_runtime`, `common.adlc.{checked,version}`, `core.errors`, `independence`, and sibling modules.

sha256:

- `node_out.jsonl`: `7ddb8b1bb2692e180b3e6c861532b5aa6348472f5b22e17804374f409cd928ad`
- `py_out.jsonl` (seed 0): `7ddb8b1bb2692e180b3e6c861532b5aa6348472f5b22e17804374f409cd928ad`
- `py_out.jsonl` (seed 4242): `7ddb8b1bb2692e180b3e6c861532b5aa6348472f5b22e17804374f409cd928ad`

## Final run (DR-T17)

- crabpot code: `94822b82140a28398954896ba6ddb70de4cc637b` (branch `feat/dynamic-regexp`, `cargo build --locked`, debug; the commit that records this run changes documents and `scripts/dr-r16/` only)
- ex-workflow: `4c787ac3c0a68f29fffd6c1f8c30766985545e5c` (`git archive`, never modified); Node v26.13.0; Python 3.15.2
- Compile: exit 0, no refusal; 16 inputs, 16 modules, 13 sidecars (`*.crabpot-src.json`, DR20)

| kind | cases | matched | mismatched | refused |
| --- | ---: | ---: | ---: | ---: |
| document | 7 | 7 | 0 | 0 |
| report | 20 | 20 | 0 | 0 |
| ledger | 10 | 10 | 0 | 0 |
| grant | 14 | 14 | 0 | 0 |
| negotiate | 4 | 4 | 0 | 0 |
| report-direct | 17 | 17 | 0 | 0 |
| **total** | **72** | **72** | **0** | **0** |

Node, Python seed 0 and Python seed 4242 outputs are byte-identical, sha256 `7ddb8b1bb2692e180b3e6c861532b5aa6348472f5b22e17804374f409cd928ad` (the same as the early run, so DR20, DR19 and the function-source reader changed no answer).
Fingerprint: `FINGERPRINT f27a5f160a54e0a2566f939ea1267a90fde892b86a26d56046df0105f810c390 bytes=16175` on Node and on Python (`FINGERPRINT_SER` equal).
Import scan (20 files, runtime excluded): 0 violations; relative-import targets only `_crabpot_runtime`, `common.adlc.{checked,version}`, `core.errors`, `independence` and sibling modules.

### B3 closure, DR16 byte-identity against 00e5936

The 83-file closure was compiled with `scripts/adlc-b3-closure.py compile` by a compiler built from 00e5936 (scratch worktree, own target dir) and by the one built at 94822b8, and `diff -r` was run on the emitted trees.

- Runtime `_crabpot_runtime.py`: excluded as the brief orders (it differs by design).
- Sidecars: 51 `*.crabpot-src.json` files exist only at HEAD (DR20 added them).
- `.py` modules: 67 each; **65 are byte-identical**; **2 differ**: `common/context/snapshot.py` and `core/errors.py`.
- Cause of both: the DR requirement that every regex literal is a run-time RegExp object (spec DR17, *Amended by DR-T12F1*: "byte-identity with 00e5936 is retired, because DR changed the emitted regex form"). In each, `_JS_RE_<n>: _Final = _js_re.compile("...", _js_re.ASCII)` became `_JS_REP_<n>: _Final = _js_regexp_program_literal("...", "<flags>")`, each use `X.search(...) is not None` became `_js_m_test(_js_regexp_fresh(_JS_REP_<n>), s)` (or `_js_m_test(_DEVICE, s)` for the module-level `_DEVICE`), and the imports changed to match (`_js_code_units` and `_js_re` out, `_js_m_test`, `_js_regexp_fresh` and `_js_regexp_program_literal` in). The pattern text is the JavaScript source (`(\.|$)` and the `i` flag instead of Python's `(?i)` and `\Z`). No other line of any module differs, and no module that holds no regex literal differs.
- Every one of the 67 module hashes equals the list DR-T21 recorded at its base (only the runtime differs, from DR-T22).
- B3 `parity`: 61/61 matched, 0 mismatched, Node and Python output sha256 `362a43a623a9ce901732a2a70e6b2fd1325a2585f809750d9503c219b3b37dc7`; `evidence`: `"result": "PASS"`, 0 refusals, 67 modules imported, 0 import failures, 3 identical compiles (119 files). Details: `docs/adlc/b3-coverage.md`.

### Budgets (`scripts/dr-bench.py`)

`scripts/dr-bench.py` at 94822b8: RUNTIME 452,216 B (limit 455,000), shipped 306,984 B (limit 309,000), import time +0.78 ms over 00e5936 (limit 5.0), fast path X1 to X4 0.73 to 0.97 us (limit 10.0), forced engine X3 3.28 us (limit 400.0), `/^a*$/s` on 1,000,000 a 0.015 s (limit 3.0), `/(?:a|b)*c/s` on 100,000 ab + c 0.121 s (limit 5.0): 10 lines, 0 over. With `--extras --baseline-runtime <393e503 emit>`: 49 lines, 0 over (B19.1: `(a*)*b` 0.002x, `(a|a)*b` 0.857x, `(a+)+b` 0.003x, `(a|aa)+$` 0.017x, `(a|a)*b` forced to the engine 0.002x of Node, limit 1.0x; B19.2 at n=100,000 0.44 to 1.00 s with doubling ratios 1.99 to 2.01, limits 2.0 s and 2.5; B19.3 peak 21.4 to 43.4 MB, limit 128; B19.4 1.021x, 0.992x, 1.097x and 1.029x, limit 1.25).
