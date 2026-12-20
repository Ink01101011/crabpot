# DR-T23: documentation for DR19 and DR20 (sonnet, claude-sonnet-5-5)

Status: DONE. Base 8836522. Docs only: no code, test or budget changed. The commit SHA is in the hand-off.

## What changed
- `docs/compiler/subset.md`
  - Engine section: a *Memoization (DR19)* paragraph: scope (no backreference, no lookaround), late start (`4*(n+1)+64` pops), "answers unchanged", B19 numbers from DR-T19, and that patterns out of scope (backreference, lookaround, patterns on Python `re`'s fast path) keep V8-like exponential cost.
  - New section *Function to string (ADLC DR, #48, DR20)*: the row, the sidecar and each layout, "ship beside the `.py`", the mypyc limit (ship `.py` and sidecar beside the `.so`), identification, trust on the header sha (a same-line hand edit is outside the contract), per-process table cache (no reread on reload), `export default function`, `declare`, `abstract`, async-as-value as compile-time refusals (not stripped forms), object-literal method shorthand (no entry, refuses at run time), refusal text, cost. A matching row in the run-time refusal table.
  - `+` bullet: the old "a function operand is still refused at run time" is replaced.
  - Budgets: DR21.1 `(|a){huge}` with its refusal and reason; the catastrophic-pattern bullet rewritten; sizes RUNTIME 455,000 / shipped 309,000 (was 450,000 / 305,000), with measured 452,216 / 306,984.
  - Modifier-group refusal: the run-time text quoted in full, with DR21.2.
- `docs/adlc/specs/DR-spec.md`: E20.1 amended ("Amended by DR-T23"): `export default function`, `declare`, `abstract` and async-as-value are compile-time refusals, so the pinned probe cannot hold them.
- Not done, as ordered: size-raise tightening (note 4).

## Grep check (src/ and python/crabpot/runtime.py, exact text): 12/12 found, 0 missing
`String() of a function whose source text is not known is outside the subset`; `a RegExp that backtracks this deep`; `a RegExp modifier group that changes the flag i around anything but literal characters`; `(V8's regexp tiers answer it differently)`; `a RegExp repeat count that is not an integer in 0..65535`; `async function used as a value (it may only be called, as the operand of await)`; `async arrow function (declare an async function instead)`; `export default of anything but a class, function or const this module declares`; `function overload signature`; `abstract class`; `crabpot-src.json`; `source-sha256`.
Compiler probes (scratch t23): `export default function` -> `unsupported export default of anything but a class, function or const this module declares`; `declare function` -> `unsupported function overload signature`; `abstract class` -> `unsupported abstract class`; async fn as value -> `unsupported async function used as a value ...`; `String(o.m)` of `{ m() {} }` compiles, run time refuses with the DR20.1 text.

## Gates
fmt, clippy -D warnings OK. Plain (python3.15): 556 passed, 0 failed, 1 ignored. Mypyc leg: 556 passed, 0 failed, 1 ignored. `git checkout Cargo.lock` done.
B3 parity 61 matched / 0 mismatched; evidence `"result": "PASS"`.
R16 (ex-workflow 4c787ac via git archive): 72 cases; node, py seed 0, py seed 4242 all sha256 7ddb8b1b...28ad; fingerprint f27a5f160a54e0a2566f939ea1267a90fde892b86a26d56046df0105f810c390.
Red-then-green: n/a (docs only).

## Rulings
- Ruling: the spec is amended only at E20.1 (a fact two reports proved wrong); the cache, trust and mypyc points are documented in subset.md, not in the spec — they follow DR20.5 as written — cost if wrong: none.
- Ruling: the "foreign file at the sidecar path is overwritten when the module has entries" is stated in subset.md as is (T22R minor 5) — cost if wrong: none.

## Concerns
- Carried, not touched: T20R minors 1/3/4; T19R M1/M2 owner items; T17 b3-coverage sha re-record; size raise generous (+5,000/+4,000 vs +2,216/+2,350 used).
