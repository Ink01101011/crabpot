# DR test262 differential and V8 tier agreement (#48, DR-T14)

test262 `test/built-ins/RegExp` (all 1,897 test files) through the runtime, and through Node 26.13.0, with the
runtime's answer required to be Node's or a loud refusal. The V8 tier check runs beside it.

- test262: `2d7b22ad527737bf5017469aacffb5fa7ba19c60` (a read-only shallow, sparse clone in a scratch directory; nothing of
  it is vendored)
- Node: v26.13.0; Python 3.15
- Driver: `scripts/dr-test262.py` (stages below), harvester `scripts/dr-test262-harvest.mjs`
- Result: `docs/adlc/dr-test262-summary.json` (counts), `docs/adlc/dr-test262-manifest.jsonl` (one line per test file:
  status and reason). `tests/dr_test262.rs` re-derives the summary's counts from the manifest and, with Node 26.13, pins the
  selected corpus (`t262_ops.json`, `t262_new.json`) afresh and replays it, without a checkout.

```
git clone --depth 1 --filter=blob:none --sparse https://github.com/tc39/test262.git $SCRATCH/test262
git -C $SCRATCH/test262 sparse-checkout set test/built-ins/RegExp harness test/language/literals/regexp
cargo build
python3.15 scripts/dr-test262.py --test262 $SCRATCH/test262 --work $SCRATCH/work --out docs/adlc \
  --extra core=tests/fixtures/dr/engine_core.json ... (the parity corpora, see "Corpora" below)
```

## What "through crabpot" means here

A test262 test is a script on top of an assertion harness. Most of it is outside the subset (property descriptors,
`Symbol.*`, subclassing, `Proxy`), and crabpot compiles none of the harness. So each test file runs in its own `vm`
context under test262's harness with the regexp entry points wrapped (`exec`, `test`, `match`, `matchAll`, `replace`,
`replaceAll`, `split`, `search`, the `Symbol.*` methods and the `RegExp` constructor). Every operation on a plain
regexp (default prototype, only an own writable `lastIndex`, an untouched `RegExp.prototype`, string arguments) is
recorded as a case. A direct call of a protocol method, `re[Symbol.replace](s, t)`, is recorded as the string-method
call it equals, `s.replace(re, t)` (DR-T14F1 I2; likewise `match`, `matchAll` on a global regexp, `search`, and `split` without a
limit; a primitive subject is converted as the method does). Only what the subset cannot express stays outside: a custom `exec`, a
subclass, a `split` limit, a function replacer built by the test, an object subject. Every other operation is counted
under its reason as **outside the subset**, and is never counted as a pass.

The cases (69,448 distinct operations, 5,436 distinct constructions) are then pinned by Node 26.13.0 in fresh processes
(`tests/fixtures/dr/pin_ops.mjs`, `pin.mjs`, 300 cases per process) and run through the runtime (`ops_cases.py`,
`exec_cases.py`: the planned path and the forced engine). The 192 parse-phase `negative` tests go through the
compiler (`crabpot lit.ts`) as the literal they hold.

A case is a **pass** when the runtime's line is Node's (both paths), a **loud refusal** when the runtime refuses
(`crabpot: ... is outside the subset`), and a **silent mismatch** when it answers and Node's line differs. A test file's status
comes from its cases: silent mismatch if any case is one, else loud refusal if any case refused, else **pass** if at least one
*operation* ran and answered as Node, else **construction only** if only `new RegExp(...)` calls ran (no behaviour was compared),
else outside subset. A negative test the compiler rejects is **negative parse rejected**: a compiler check, not a behaviour pass.

## Result

| | test files | |
| --- | ---: | --- |
| **pass** (at least one operation, all answer as Node) | 455 | 67,437 operations in these files (the run has 69,448 operations in all) |
| construction only | 197 | `new RegExp(...)` accepted or rejected as Node does; no operation ran, so nothing is compared |
| negative parse rejected | 172 | a `negative` parse-phase test the compiler rejects as a syntax error: a compile-time check |
| loud refusal | 636 | at least one operation refuses (a `\p{..}` or `v` pattern, a tier disagreement, a non-number `lastIndex`...) |
| outside subset | 437 | no operation of the subset in the test (reasons below) |
| **silent mismatch** | **0** | |
| tier disagreements the runtime answered | **0** | |
| tier-disagreement cases the runtime refused | 222 | across all corpora; 5 of them are test262's own |

The earlier "779 pass" counted the 197 construction-only and the 172 negative-parse files as passes; behaviour was compared in 455 files
(DR-T14F1 I2). Of the 189 files that call a `Symbol.*` method directly, the calls the subset can express now run as the string method
(these added 45 passing files and 82 operations over the run before); 40 files keep an operation outside for the reasons below.

Negative (parse-phase `SyntaxError`) tests: 192 files are counted in the rows above. 172 are rejected by the compiler as a syntax error
as Node's parser does, and 20 refuse loudly (a flag `v` or `\p` literal oxc parses and the subset refuses). None compiles.

Refusals (cases, all corpora): `\p{..}`/`\P{..}` 5,164; modifier group that changes `i` (below) 125,320; flag `v` 436;
non-number `lastIndex` 1,432; `u` class/`\w` after a modifier group 1,241 (DR-T8F1); `u` class and `$` on a surrogate subject 243
(DR-T7F1); nesting over 256 groups 1.

### Outside the subset, by reason (test files)

| files | reason |
| ---: | --- |
| 118 | property descriptors, name and length of built-in functions (`verifyProperty`, `.name`, `.length`) |
| 67 | no regexp operation of the subset in the test (constructor or prototype object checks) |
| 23 | the `Symbol.*` protocol of the regexp is the thing tested (a custom `exec`, a `Symbol.replace` own property) |
| 17 | a direct `Symbol.*` call the subset cannot express: a function replacer the test builds (6), an object subject (7), a non-string replacement (2), a `Symbol.matchAll` on a non-global regexp is outside too (the string method throws, the Symbol method does not) |
| 38 | `exec`/`test` with a non-string or missing argument (the subset types the subject as `string`) |
| 15 | user objects with custom conversions or accessors |
| 54 + 15 | not a RegExp, not an object (the test passes a plain object where a regexp goes) |
| 62 | a regexp with own properties besides `lastIndex` |
| 5 | subclassing or `Symbol.species` of RegExp |
| 3 | a regexp with another prototype (`setPrototypeOf`) |
| 6 + 8 | `lastIndex` holds an object, symbol or `false`; `lastIndex` not writable |
| 4 | `split` with a limit |
| 1 | cross-realm (`$262.createRealm`) |

The manifest has the reason of each file (`outside_ops` counts what a test did outside the subset beside what it ran inside).
A test file that ran 3 operations inside the subset and 3 outside counts as `pass` for the 3, and the 3 are in `outside_ops`.

## V8's tiers

`--regexp-interpret-all`, `--regexp-tier-up-ticks=0`, `--no-regexp-optimization`, `--no-regexp-optimization
--regexp-interpret-all`, `--no-regexp-quick-check`, `--no-regexp-unroll`, `--regexp-interpret-all
--no-regexp-peephole-optimization`, the default, and the default again after a case ran 4 times (V8 tiers it up). Every
case of every corpus is pinned in each, and a case whose answers differ is a tier disagreement.

**Finding: V8 answers a modifier group that changes `i` differently in different tiers.** `(?i:` while `i` is off, or `(?-i:` while it is on,
over anything but plain literal characters. For example `/(?i:\b)(.)\1/u.exec("aA")` is `null` by default and `["aA","a"]`
under `--no-regexp-optimization` (the spec says `null`: the match after the group is case sensitive).
`/(?i:s{2}\w??)/u.exec("sſ")` is `null` by default and a match in the interpreter. test262's own
`regexp-modifiers/nesting-*` patterns, `a|(?-i:b|(?i:c)|d|(?-i:e)|f)|g|(?i:h)|k`, are such cases. V8 chooses a tier by the
pattern's size (source over 20 kB turns the optimizer off) and by age: in a process that ran other patterns, 11 of 60 sampled
cases disagreed that were stable when run alone (`tests/fixtures/dr/tier_aging.json`). It is the "answer changes as the
process ages" of DR-T8F1R Minor 1. Node has no single answer, so the runtime refuses at construction:
`crabpot: a RegExp modifier group that changes the flag i around anything but literal characters (V8's regexp tiers answer it differently) is outside the subset`.

How the class was found and bounded: 456 of 80,480 random patterns with such a group disagreed, with every feature in play
(`\b`, classes, quantifiers, captures, lookarounds, alternation, backreferences, `$`, non-ASCII folds) and in every flag set
(`u`, `iu`, `um`, no `u`), always in a modifier group that changes `i`. No other disagreement was found (the evidence is empirical, not a proof): 1.68 million cases with no
modifier group, 66,620 patterns with modifier groups that leave `i` alone, and, for the groups that are still answered (a
modifier group that changes `i` around a run of literal characters, nothing nested), the earlier generated cases; they are not
counted again here: the "8.3 million cases" this document first gave included nested groups, which were not safe, and the
nested share was never separated, so no count of the un-nested ones is claimed beyond the re-run below).
A group with a class (`[a-z]`, `\w`, `.`) disagreed in 1 pattern of 640,000 (`(?<!a)(?i-ms:[^a]K)a*`/`us` on `kk`), so it stays refused.
**A modifier group nested in a modifier group that changes `i` disagrees** (DR-T14F1 I1; the first rule let it through): `/(?!b)(?i:a(?i:a))/.exec("aA")`
is `["aA"]` by default and `null` under `--no-regexp-optimization`; `/(?!b)(?-i:a(?-i:a))/i.exec("aA")` is `null` by default and `["aA"]`
under it; `(?!b)(?i:A(?i:A))` on `"aa"`. They refuse now (`tier_disagree.json` holds the three). The rule was re-run: the
`gen_tier.py` grid, 190,080 cases in 7 V8 settings: 250 disagree and the runtime refuses all 250, answers none that disagrees; and 160,000
random nested modifier-group patterns (`gen_tier.py out.json nested 40000 <seed>`, seeds 1-4, over literals `aAbB`, flags `i`, `u`, `iu`, `g`
and none, lookahead prefixes): 4 disagree, all refused, none answered. These counts bound what was generated; they do not prove
V8's tiers agree on any other pattern, which is why only a run of bare literal characters is answered.
Cost: `(?i:[a-z])`, `(?i:\w)`, `(?-i:a$)`, `(?i:a(?-i:b)c)` (a group inside an `i`-changing group) and the like refuse, and Node answers them. `(?i:a)`, `(?i:abc)d` answer.
Seventeen lines of `engine_fold.json` and one of `engine_groups.json` that answered before now say `"expect": "refused"`; their Node pins are unchanged.
`tests/dr_test262.rs::v8_tiers_still_disagree_on_those_patterns` fails when V8 mends this, and the refusal (`_js_re_tiers`) can be lifted.

## Corpora run in the tier check

The run of this document: the test262 cases above; the committed corpora (`engine_core`, `engine_annexb`, `engine_fold`,
`engine_groups`, `engine_indices`, `syntax_corpus`, `object_cases`, `ops_cases`); `gen_fuzz.py` 20 kinds × 3,000 (seed 1414);
`gen_ops.py` 6,000 (seed 1414); `gen_tier.py` stride 3 (63,360 cases around `\b`, flag-scoped groups, back references and
folds); a random corpus of 343,456 cases of modifier groups. Per-corpus counts are in the summary. The parity probes of
`tests/dr_parity.rs` and `tests/dr_rows.rs` are pinned from fresh Node processes, and `tests/fixtures/dr/pin_rows.mjs` takes node flags
(`node pin_rows.mjs out.json --regexp-interpret-all`): R1-R22 answer the same under the three flag sets.
