# DR R16: early replay of the ADLC contract (DR-T5)

Crabpot compiles the ex-workflow ADLC contract, including `src/schema/validate.ts` (`new RegExp(schema.pattern, "u")`),
and every one of the 72 fixture cases answers as Node 26.13.0 does. No refusal.

- crabpot: `595ae9163ec1f63a1dc254bce9fa4cf0cb54e114` (branch `feat/dynamic-regexp`, `cargo build` debug)
- ex-workflow: `4c787ac3c0a68f29fffd6c1f8c30766985545e5c` (staged with `git archive 4c787ac src test/fixtures`; never modified)
- Node: v26.13.0; Python: 3.15

## Commands

```
S=<scratch>; mkdir -p $S/ew $S/out
git -C ../ex-workflow archive 4c787ac src test/fixtures | tar -x -C $S/ew
cd $S/ew
crabpot --out-dir $S/out --runtime-module ._crabpot_runtime --package-root src \
  --package ex-flow=$HOME/Documents/Projects/ex-flow/src --package exsorted=$HOME/Documents/Projects/exsorted/src \
  --package exsorted/base=$HOME/Documents/Projects/exsorted/src/sorted/base \
  --package exsorted/non-compare=$HOME/Documents/Projects/exsorted/src/sorted/non-compare \
  src/schema/*.ts src/common/adlc/*.ts src/common/independence.ts src/core/errors.ts   # non-test files only
cp -R $S/out $S/pkg/ex_workflow; crabpot --emit-runtime $S/pkg/ex_workflow/_crabpot_runtime.py   # plus __init__.py files
node .shiftwork/dynre/harness/node_driver.mjs /abs/path/to/ex-workflow > node_out.jsonl
PYTHONHASHSEED={0,4242} python3.15 .shiftwork/dynre/harness/py_driver.py $S/pkg $S/ew > py_out.jsonl
python3.15 .shiftwork/dynre/harness/import_scan.py <pkg/ex_workflow without _crabpot_runtime.py>
```

The compile printed no refusal and exited 0 (16 modules).

## Result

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
