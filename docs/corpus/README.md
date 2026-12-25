# The corpus: crabpot measured on real code

The corpus is how "crabpot compiles ordinary JS/TS" becomes a number. It has two parts:

- **Frozen packages** (`tests/corpus/vendor/<slug>/`): 16 real npm packages, the file sets of the generality
  research (crabpot-generality-research section 3: 426 files, 46,725 LOC, 1,494,411 bytes; 2,696 KB on disk).
  Sources are vendored byte for byte with their original paths and extensions, their `package.json` and licence
  file. Each `SOURCE.toml` records the repository and commit (or, for lodash-es, the npm tarball and its sha512
  integrity), the licence, the compile root (`package_root`), and every compiled file with its research name
  (`compile_as`), size and sha256. A package's production dependencies are vendored with it (`[[dependency]]`
  rows; today only qs has any: 18 npm packages under `qs-old-cjs/deps/`). `complete = false` would mark a package
  whose dependencies could not be frozen; such a package is not a gate candidate.
- **Members** (`tests/corpus/members/<name>.toml`): projects that move, pinned by SHA instead of vendored:
  bantamkit (`runtime-ts/src` with its host file, the five regenerate commands; gate row G6) and ex-workflow's whole
  library closure with ex-flow and exsorted (169 files; gate row G7). `<name>.sha256` is the manifest of the staged
  inputs. `scripts/corpus/stage.py` extracts each pin with `git archive` from a local clone (never a working tree)
  or, in CI, from the GitHub tarball of that SHA, then checks every manifest entry.

The vendored sources are third-party code under their own licences (MIT, ISC, BSD-3-Clause; listed in
`THIRD_PARTY_NOTICES.md`, "Test corpus (not distributed)"). They are excluded from the Cargo package and from every
npm artifact. Never edit a vendored file: a change is a re-pin.

## Running it

Build the compiler, then compile the corpus into a fresh work directory (Python 3.11+, stdlib only; `-I` is safe):

```sh
cargo build --locked
python3 -I scripts/corpus/run.py --crabpot target/debug/crabpot --work "$SCRATCH/corpus" \
  --repo bantamkit=../bantamkit --repo ex-workflow=../ex-workflow \
  --repo ex-flow=../ex-flow --repo exsorted=../exsorted
python3 -I scripts/corpus/classify.py "$SCRATCH/corpus/result.json"            # the package table
python3 -I scripts/corpus/classify.py "$SCRATCH/corpus/result.json" --members  # bantamkit, ex-workflow
```

- `run.py` writes one JSON result: per package and member the files, LOC, compiler exit code, refusal lines and the
  outputs written. It checks every vendored file's sha256 before compiling. A member runs only when every repo it
  pins is given with `--repo` (or with `--from-github`, which needs the network); `--no-members` skips them.
- **Modes.** The default `as-is` compiles the files as they are. `--rename-js` is the research's measuring device:
  copies named `.js` / `.mjs` / `.cjs` are renamed `.ts` so that constructs behind the file-type refusal show. It is
  a measurement, never a proposed workaround.
- `classify.py` sorts refusal lines into the research's classes C00-C14 (rules unchanged from the research) and
  prints its table. `--raw-dir DIR` on `run.py` also writes the research's raw layout, which `classify.py` reads.

At crabpot c99a8147 (debug build) the corpus reproduces the research exactly: `--rename-js` gives the research table
byte for byte (3,005 refusal lines, 0 of 16 packages compile), `as-is` gives one refusal per `.js`/`.mjs` file
(Finding 0), and ex-workflow gives 40 refusals. The published per-package table and the gate (`gate.py`,
`baseline.json`) come with job CG3.

`cargo test --test corpus_classify` pins the classifier on the research's raw lines (`tests/corpus/fixtures/`) and
every vendored file on its recorded sha256.

## Re-pinning

A re-pin is one pull request that changes the pin and re-baselines, nothing else:

- **A member** (a new bantamkit or ex-workflow SHA): edit the `sha` in `tests/corpus/members/<name>.toml`, rewrite
  the manifest from a fresh stage (`python3 -I scripts/corpus/stage.py <name> "$SCRATCH/stage" --repo ...
  --write-manifest`; for ex-workflow it recomputes the import closure from the entry points), run the corpus, and
  update the baseline in the same PR. The PR says which refusals appeared or went away and why.
- **A frozen package** (a new upstream version): replace its directory under `tests/corpus/vendor/` with the new
  sources and dependencies, the new `SOURCE.toml` (pin, file list, sha256) and licence; update
  `THIRD_PARTY_NOTICES.md`; re-baseline. A package's file set changes only with a written reason.

## The differential harness

The harness answers "does the compiled Python answer like the original?" case by case. For every case it runs the
vendored JavaScript or TypeScript on Node and, when crabpot compiles the package, the compiled Python on the same
inputs, prints both answers in one canonical typed text and gives one verdict per case and time zone.

```sh
cargo build --locked
python3 -I scripts/corpus/diff.py --crabpot target/debug/crabpot --work "$SCRATCH/diff" [--only NAME ...]
python3 -I scripts/corpus/diff.py ... --update-expected   # rewrite the golden Node answers; review the diff
```

`--python` names the interpreter that runs the compiled code (default: the one running `diff.py`), `--node` the Node
binary (golden answers are recorded with Node v26.13.0; each golden file starts with a `_meta` line saying so).
`--cases-dir` and `--expected-dir` point at scratch copies (the red proof in `tests/corpus_harness.rs` uses them).
The report (`--out`) lists every case with both answers and, per package, the compile exit, the refusal lines and the
seconds spent on each side. `cargo test --test corpus_harness` runs the self-test and the red proof.

**Case files.** `tests/corpus/cases/<name>.jsonl`, one JSON object per line. An optional first line
`{"_options": {...}}` sets, for the file: `package` (default: the file stem; `-` means no package, programs only),
`tz` (default `["UTC"]`; every case runs once per zone, on both sides, and the date-fns file uses `UTC` and
`America/New_York`) and `node_flags` (default none; `eval-class.jsonl` runs Node with
`--disallow-code-generation-from-strings`, `fixed-phrase-globalthis.jsonl` without). A case is one of:

- `{"id", "module", "call", "args"}`: call an export of the package file whose research name (`compile_as` in its
  `SOURCE.toml`) is `module`. `call` is a dotted path (`default.isMatch`); `new: true` constructs instead; `py_call` and
  `py_module` give the Python names when they are not the snake case of the JavaScript ones. Arguments are JSON; the
  tags `{"$":"undefined"}`, `{"$":"num","v":"-0"|"NaN"|"Infinity"|"-Infinity"}`, `{"$":"date","v":ms|"NaN"}` and
  `{"$":"local","v":[y,m,d,h,mi,s,ms]}` (a local-time Date) write what JSON cannot.
- `{"id", "program"}`: `program` is a TypeScript module that imports the package by relative path and exports
  `main()`. It is written next to the package files, runs on Node as it is and is compiled with the package.

Every case cites where it comes from in `src` (`file:line` in the vendored package, or its README or tests where those are available; the clones are the pinned
SHAs of each `SOURCE.toml`). A case whose expected value is not clear from the package's own documentation is left
out; crabpot's output is never the source of an expected value. Optional `doc` (the documented answer, in canonical
text), `doc_json` (the same as JSON, when the source does not say in which order an object's keys come), `doc_by_tz`
and `doc_throws` make Node's answer prove the case against that documentation (`doc-mismatch` otherwise).
`src` names a vendored file and line (or an `@example` block in a vendored file); a README or upstream-test citation needs a `note` saying the
source is not vendored. `async` marks a program whose `main()` is async; today it is a marker only (Node awaits it, `py_driver.py` does not yet).

**Canonical text** (one grammar, printed by `node_driver.mjs` and `py_driver.py`): `undefined null true false NaN
Infinity -Infinity -0 1.5 12n`; strings in double quotes with every UTF-16 unit outside 0x20-0x7e written `\uxxxx`
(so lone surrogates and astral characters are exact); `[a,b,<hole>]`; `{"k":v}` in key order; `Name{"k":v}` for a class
instance; `Map[[k,v]]`, `Set[v]`, `Date(iso)`, `RegExp("/x/g")`; `Error("Name","message")`; `<function>`;
`throw("Name","message")` for an exception. Python numbers print as JavaScript's `Number#toString`, except that the text
tells the two Python number types apart (a caller sees `1.0` and `1` differently, and crabpot returns an int for an integral
result): an `int` prints exactly (so a Python `2**53+1` is `9007199254740993` and does NOT equal Node's `9007199254740992`),
and an integral `float` within 2^53 prints `float:1.0`, which never equals Node's `1`; `-0`, `NaN` and the infinities print as
in JS. A key whose value is `undefined` is printed (`{"a":undefined}`), never dropped, on both sides. A shape the printer
does not know prints `<unknown:Type>`, which never equals Node's text.
Both sides run with the same `FORCE_COLOR`, `TERM` and locale and without `NO_COLOR`.

**Verdicts.** `match`; `refused` (the package did not compile, Python was not run); `mismatch` (both ran and differ,
or the two Python hash seeds, 0 and 4242, differ: a silent mismatch); `node-error-only` and `python-error-only` (one
side threw); and the harness's own `no-golden`, `golden-stale` (Node no longer prints the recorded answer) and
`doc-mismatch`. Everything except `match` and `refused` fails the run (exit 1). At the base where nothing but the
self-test compiles, every other case is `refused`: expected.

## The gate (`scripts/corpus/gate.py`) and the ratchet

One command measures the per-PR rows and compares them with `tests/corpus/baseline.json`:

```sh
cargo build --locked --release
CRABPOT_PYTHON=/path/to/python3.12.13 \
CRABPOT_CORPUS_REPOS=bantamkit=../bantamkit,ex-workflow=../ex-workflow,ex-flow=../ex-flow,exsorted=../exsorted \
python3 -I scripts/corpus/gate.py --crabpot target/release/crabpot --work "$SCRATCH/gate" --members require
```

| Row | Script | Gate |
|---|---|---|
| `corpus` | `run.py` as-is and `--rename-js`, `classify.py` | G2 refusal lines, G3 C14, the compile flag of each package (G1 with `diff`) |
| `diff` | `diff.py` | G1, G4 (silent mismatches), G5 (the eval-class and fixed-phrase case files) |
| `g6` | `member_bantamkit.py` | bantamkit at the pin: 0 refusals, every generated module imports, every changed file explained |
| `g7` | `member_exworkflow.py` | ex-workflow closure at the pin (G7) and Node parity (G7b: B3, DR-R16, the methodology driver) |
| `parse` | `parse_row.py` | every output is Python the floor (3.11) compiles: each source under `tests/` alone, each fixture directory as a package, and what the rows above wrote; 0 failures, whatever the baseline says |

The baseline records, per package and member, whether it compiles, the cases matched out of total, the refusal lines per
class (as-is and the rename device), the runtime sizes and the state of each member row. The gate FAILS when a package or
member that compiled stops compiling; a case that matched stops matching; there is ANY silent mismatch (always, whatever the
baseline says); the C14 "other" lines of ANY package rise (after job MA the baseline holds 0); a package or case file of the
baseline is missing, or a case file loses cases or matches (a deleted case line fails); the eval row differs once it matched;
a G7b part that passed stops passing or Node's methodology answers differ from their golden file; or the published table
below is not the one the baseline gives. The comparison is per package (refusal lines as-is and with the rename device, C14,
compile flag) and per case file, never only the corpus totals: a rise in one package does not hide behind a fall in another. A
rise in the refusal lines of a package (new code became visible) is allowed only with `--update --unmasked "<reason>"`, which
records the reason in the baseline's `unmasked` list; `--unmasked` without `--update` is rejected (exit 2). `--update` rewrites the baseline
and the table from a full run and refuses a measurement that would lower anything else; the baseline diff is reviewed in the PR.
`--members auto` (the default, `npm run check`) skips a member whose clone is missing with a warning; `--members require` (the
CI job) fails instead. Known red items that are not rows (the 13 DR tests on Python 3.12.13, owned by job PY; the hand-written
bantamkit modules that read `.pattern`) are listed under `known` in the baseline.

**Python.** The gate Python is 3.12.13 (imports in G6 and G7, the differential run, `dr-r16`). `scripts/adlc-b3-closure.py`
insists on Python 3.15.x, so G7b's B3 part runs on `CRABPOT_B3_PYTHON` (default `python3.15` on `PATH`). The `parse` row
needs the floor itself, `CRABPOT_FLOOR_PYTHON` (default `python3.11` on `PATH`): a later Python takes more syntax.

**G7b reads ex-workflow at its own pins, not the member pin.** G7 compiles ex-workflow at the member pin (`96f2ac0`, in
`members/ex-workflow.toml`). G7b's B3 part (`scripts/adlc-b3-closure.py`) reads ex-workflow at `1a3b711` (and ex-flow and
exsorted at their tags `1.1.1` and `1.2.3`), and its R16 part (`scripts/dr-r16/run.sh`) reads it at `4c787ac`: both are older
pinned, read-only `git archive` snapshots written before the member existed. Moving them is a deliberate re-pin in the PR that
re-bases those scripts; the gate does not do it silently.

**G6 (`member_bantamkit.py`).** The bantamkit member is staged with its committed `runtime-py/src/bantamkit/_generated/` (the
reference, in the manifest) and compiled with the five commands of `members/bantamkit.toml`: 69 modules, the two module flags
of the bantamkit switch. Every module is imported in ONE fresh interpreter as `_generated.<module>` (only the generated
modules are staged: bantamkit's hand-written `memory/store.py:83` and `touch/refs.py:34-35`, which read `.pattern`, are not
met; the trial row G6b meets them). Each output is classified against the committed file: `identical`, or `changed` with
every changed LINE (not hunk: a flipped comparison next to an allowed change must not pass) explained by a class of
`members/bantamkit-allow.toml`: `runtime-emission`, `sidecar` (`.crabpot-src.json`), `regex-engine`, `typed-twin`,
`b3-lowering`, `import-order`. `import-order` (J105-MSX2) is checked on the file's own lines before the per-line rule: when
the top-level one-line import lines are the same multiset on both sides (and the binding lines of imported aliases, each after
its import in the imports' order), the output's imports are put back in the reference's order in the slots they occupy, and
the rest is classified as before; an import whose text changed, an added or dropped import or a moved non-import line still
fails. A file that is identical once its import order is undone is listed as `order_only_files`; it is the only change a file
identical in the baseline may make. `weak-claim` (J105-LM8c, `weak_claim.py`) also comes before the per-line rule: where the
output reads a value through a general helper because its receiver is not proven a builtin's, the reference's text is put
back, for a fixed list of pairs, at the same receiver, name and arguments, never from careful to plain. A name of the compiler
that an output binds nowhere is an unexplained line. The tokens a class names (wrapper calls such as `_js_bounded(...)`, regex helper names, `__typed` twin names)
are rewritten to one form on both sides of a hunk; a line is explained when it then pairs with a line of the other side, or
when a `line` rule names it as a pure addition or deletion (an emitted guard, a regex definition). Any other changed line is
UNEXPLAINED and fails with `file:line`; so does a class used by more files than its `files` count. `member_bantamkit.py
--selftest` is the red proof (cargo test `g6_allow_list_explains_each_line_not_each_hunk`). A new kind of change adds a rule
or class by name, with its count and reason, in the PR that causes it. Under the compiler before job
CP the member refuses (46 refusal lines, 3 of 69 outputs); the row then says `refused` and the baseline records it.

**G6b (`bantamkit_trial.sh`).** Not per PR: run it at milestones (the 0.2.0 candidate, after a compiler change that moves
bantamkit's output). It makes a DETACHED bantamkit worktree under a scratch directory at the pin, builds its offline
environment (wheelhouse and npm cache from `~/.cache/bantamkit-offline`, HOME in the scratch directory), regenerates
`_generated/` with the compiler under test, optionally applies an `--overlay` patch (the bantamkit-side fixes; never
committed), then runs job103's gates 3 (`--suite ts2py`), 4 (`--all`), 5 (pytest `runtime-py tools`) and 8
(`test_ts2py_fresh.py`), then 3 and 8 again with crabpot as the suites' own compiler (`g3self`, `g8self`: a `cargo` in the
scratch directory answers their `cargo run` of ts2py, so `committed/*` compares crabpot with crabpot), one after another
under their timeouts with a PID file, a `summary.txt` and a `done` sentinel, and removes the worktree without `--force`.
`--dry-run` prints the plan and changes nothing.

**Reading the verdict.** The plain gates are red by design while the committed `_generated/` is ts2py's, so no gate's own
exit code is the result. `trial_verdict.py` compares every failing test name of every gate with `bantamkit-expected.toml`
(class, owner, reason; exact names per gate, no prefix or wildcard), prints a class / count / reason table (also in
`gates/verdict.txt`) and ends with `VERDICT: GREEN` (exit 0) or `VERDICT: RED` (exit 1). Red rows are `UNLISTED` (a failure
nobody has explained: read that gate's log; a listed name is also `UNLISTED` when its failure no longer says the entry's
`needs` text) and `BROKEN` (a gate gave no verdict, a regenerate command reported refusals, or a gate ran 0 cases or
passed fewer than `[passed]` records; the line names the gate and both numbers). Passing more is a `NOTE`; skipped tests
are counted and shown per gate, and a test that became skipped is not passed. A lost test is hidden if as many new ones
pass in the same gate. Refresh `[passed]` from a full run you have read, never by hand:
`trial_verdict.py --record --expected scripts/corpus/bantamkit-expected.toml --gates <scratch>/gates`. `STALE` names are listed but no longer fail: take them off the list; they do not turn it red. A crabpot defect
is never listed. The pass line: `VERDICT: GREEN`, and a listed answer is one explained above, never one that moved away
from Node. `trial_verdict.py --selftest` (cargo test `trial_verdict_is_red_on_an_unlisted_name_and_reports_a_stale_one`)
is the red proof.

**G7 and G7b (`member_exworkflow.py`).** G7 compiles the 169-file closure and requires 0 refusals and every module
importing (refusals are counted per class). G7b runs `scripts/adlc-b3-closure.py parity` (61 scenarios) and `refuse` (an appended line must still be refused) and
`scripts/dr-r16/run.sh` (72 cases and the R22 fingerprint) as they are, and the methodology driver:
`members/exwf_methodologies.ts` replays scenarios (`members/exwf_methodologies_data.ts`) through ex-workflow's own
`init`, `addItem`, `next`, `complete`, ceremonies and rules, for scrum, kanban, waterfall, investigation and
experimentation, and prints one JSON line per scenario. Every scenario is taken from ex-workflow's own tests at 96f2ac0
and cites the test file and line; `expect` / `expectCode` are what that test asserts, so Node's answer is checked against
the test (`ok: false` is a data defect, reported as a doc-mismatch; the other assertions a step can carry are `expectMatch`,
`expectRule`, `expectMessage`, `expectError`, `expectIncludes`, `expectExcludes` and `expectDistinct`). The driver's operations
mirror the helpers the tests build on (kanban's fairness `Board`: `replenish`, `round`; investigation's `harness`: `invCall`,
`invRun`, `invFinish`; experimentation's `call`: `expCall`), plus read-only probes (`get`, `report`, `metrics`, `rule`,
`candidates`, `eventsOf`) and state marks (`mark`, `unchanged`, `stateIsMark`). Each methodology has at least 20 scenarios
(the gate reports a shortfall). The whole output is checked against
`tests/corpus/expected/exwf_methodologies.jsonl` (`member_exworkflow.py --update-expected` rewrites it; review the diff). The
TypeScript runs on Node through `scripts/corpus/node_hooks.mjs` (strip-only types, as B3 does). On the Python side the closure
is compiled together with the driver and `members/exwf_methodologies.py` prints `main()` under two hash seeds; it must equal
Node's text. That side is `refused` until the closure compiles.

## The published table

Generated from `tests/corpus/baseline.json` by `python3 -I scripts/corpus/gate.py --table --write`; `--table --check`
(and every full gate run) fails when this section is not the one the baseline gives. The "0.2.0 target" column is the
gate of PLAN-P1 section 1b as ruled by the owner (QUESTIONS-P1 Q5).

<!-- corpus-table:start (generated by scripts/corpus/gate.py --table --write; do not edit) -->

| Gate | What | Now | 0.2.0 target |
|---|---|---|---|
| G1 | packages compiling with 0 refusals and matching Node on their case file | 11 / 16 | >= 8 / 16 packages |
| G2 | corpus refusal lines (as-is; rename device) | 135; 491 | <= 600 lines |
| G3 | lines classified C14 "other" (as-is; rename device) | 0; 0 | 0 |
| G4 | silent mismatches | 0 | 0 |
| G5 | eval-class row (15 cases + 2 fixed-phrase) | equal (15/15 match) | equal to Node |
| G6 | bantamkit `runtime-ts/src` at the pin | 0 refusals; imports 88/88; 5 identical, 64 changed, 0 unexplained | 0 refusals, every module imports, every change explained |
| G7 | ex-workflow library closure at the pin | compiles: 0 refusal lines in 169 files | 0 refusals |
| G7b | B3 parity; DR-R16; methodology scenarios (scrum/kanban/waterfall/investigation/experimentation) | B3 61/61; R16 72/72; 23/26/23/26/25 scenarios, Python pass | B3 61/61, R16 72/72, methodologies all match |

| Package | Files | LOC | Compiles | Refusal lines as-is | Refusal lines rename device | Cases matched |
|---|---:|---:|---|---:|---:|---|
| ms | 1 | 244 | yes | 0 | 0 | 33 / 33 |
| semver | 48 | 2,917 | yes | 0 | 181 | 54 / 54 |
| uuid | 23 | 1,241 | yes | 0 | 0 | 95 / 95 |
| nanoid | 3 | 211 | yes | 0 | 0 | 26 / 26 |
| zod-v4-core | 21 | 17,253 | no | 5 | 5 | 66 / 66 |
| date-fns(10 fns) | 22 | 2,301 | yes | 0 | 0 | 32 / 32 |
| lodash-es(10 fns) | 212 | 6,082 | yes | 0 | 0 | 106 / 109 |
| yaml | 76 | 10,587 | no | 8 | 8 | 0 / 118 |
| picomatch | 6 | 2,471 | yes | 0 | 27 | 21 / 21 |
| kleur | 2 | 163 | yes | 0 | 0 | 43 / 43 |
| dequal | 2 | 113 | yes | 0 | 0 | 33 / 33 |
| p-limit+yocto-queue | 2 | 238 | yes | 0 | 0 | 45 / 57 |
| mitt | 1 | 123 | yes | 0 | 0 | 22 / 22 |
| events (old, prototype) | 1 | 497 | yes | 0 | 2 | 47 / 47 |
| qs (old, CJS) | 61 | 4,173 | no | 122 | 267 | 0 / 40 |
| minimist (old, CJS) | 1 | 271 | yes | 0 | 1 | 35 / 35 |

| Class | Lines as-is | Lines rename device |
|---|---:|---:|
| C01 | 2 | 351 |
| C02 | 1 | 1 |
| C03 | 1 | 2 |
| C06 | 17 | 17 |
| C08 | 5 | 5 |
| C09 | 0 | 11 |
| C11 | 2 | 2 |
| C12a | 32 | 32 |
| C12b | 24 | 21 |
| C12c | 39 | 37 |
| C13 | 7 | 7 |

Runtime sizes: RUNTIME (the core) 452,573 B of 455,000, shipped 291,920 B of 309,000, largest submodule 148,826 B of 150,000, core and submodules 1,388,989 B of 1,500,000, shipped in all 994,913 B of 1,000,000. Gate Python 3.12.13.

Unmasked (refusal lines that rose because new code became visible): corpus as_is 1489 -> 2712: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; corpus as_is C14 20 -> 28: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package semver as_is 48 -> 550: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package nanoid as_is 3 -> 19: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package nanoid as_is C14 0 -> 3: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package zod-v4-core as_is C14 12 -> 13: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package lodash-es-10-fns as_is 212 -> 644: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package lodash-es-10-fns as_is C14 0 -> 3: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package picomatch as_is 6 -> 117: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package kleur as_is 2 -> 38: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package dequal as_is 2 -> 26: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package p-limit-yocto-queue as_is 2 -> 30: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package p-limit-yocto-queue as_is C14 0 -> 1: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package events-old-prototype as_is 1 -> 63: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package qs-old-cjs as_is 5 -> 112: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package minimist-old-cjs as_is 1 -> 4: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; corpus rename C14 25 -> 28: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package zod-v4-core rename C14 12 -> 13: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package lodash-es-10-fns rename C14 2 -> 3: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package p-limit-yocto-queue rename 5 -> 30: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package p-limit-yocto-queue rename C14 0 -> 1: MA1: .js accepted in package mode, the lines Finding 0 hid are now measured; package nanoid as_is 15 -> 17: J105-MS1 lifted nanoid's two 'module-level let bound to a function' refusals (non-secure/index.js:5 and :19); the bodies they hid now report non-secure/index.js:11 and :24 (C07 update expression used as a value) and :13 and :26 (C12c Math.random); package nanoid rename 15 -> 17: J105-MS1 lifted nanoid's two 'module-level let bound to a function' refusals (non-secure/index.js:5 and :19); the bodies they hid now report non-secure/index.js:11 and :24 (C07 update expression used as a value) and :13 and :26 (C12c Math.random); package dequal as_is 15 -> 16: J105-CF1 lowers for-in and for-of into an existing binding (C10); after main a4f632d (FX3, DT) was taken in, dequal's 5 C10 lines are gone (index.js:4, :28, :43 for-of; index.js:75 and lite.js:20 for-in) and the loop bodies show six lines the refusals masked: has.call(foo, ctor), has.call(bar, ctor) (unsupported builtin method .call, FM lane) and ++len used as a value (OP lane) at pkg/index.js:76 and pkg/lite.js:21 (re-checked line by line against main's binary, J105-CFX2); package dequal rename 15 -> 16: J105-CF1 lowers for-in and for-of into an existing binding (C10); after main a4f632d (FX3, DT) was taken in, dequal's 5 C10 lines are gone (index.js:4, :28, :43 for-of; index.js:75 and lite.js:20 for-in) and the loop bodies show six lines the refusals masked: has.call(foo, ctor), has.call(bar, ctor) (unsupported builtin method .call, FM lane) and ++len used as a value (OP lane) at pkg/index.js:76 and pkg/lite.js:21 (re-checked line by line against main's binary, J105-CFX2); corpus as_is 1213 -> 1473: J105-MO1/MOX: CommonJS module forms let qs's require closure compile; refusal lines in the newly reached qs files (es-errors/get-intrinsic/object-inspect family) were unmeasured before, not new failures. MOX/MOR verified no unnamed (C14 0) and every lifted line matches Node.; package qs-old-cjs as_is 89 -> 394: J105-MO1/MOX: CommonJS module forms let qs's require closure compile; refusal lines in the newly reached qs files (es-errors/get-intrinsic/object-inspect family) were unmeasured before, not new failures. MOX/MOR verified no unnamed (C14 0) and every lifted line matches Node.; corpus rename 1464 -> 1807: J105-MO1/MOX: CommonJS module forms let qs's require closure compile; refusal lines in the newly reached qs files (es-errors/get-intrinsic/object-inspect family) were unmeasured before, not new failures. MOX/MOR verified no unnamed (C14 0) and every lifted line matches Node.; package qs-old-cjs rename 97 -> 485: J105-MO1/MOX: CommonJS module forms let qs's require closure compile; refusal lines in the newly reached qs files (es-errors/get-intrinsic/object-inspect family) were unmeasured before, not new failures. MOX/MOR verified no unnamed (C14 0) and every lifted line matches Node.; package qs-old-cjs as_is 198 -> 211: J105-NGX B5: an object literal's __proto__: key (get-intrinsic, object-inspect, picomatch constants, qs parse/utils) was a silent own key; now refused C06b until PM; package picomatch rename 28 -> 29: J105-NGX B5: an object literal's __proto__: key (get-intrinsic, object-inspect, picomatch constants, qs parse/utils) was a silent own key; now refused C06b until PM; package qs-old-cjs rename 308 -> 321: J105-NGX B5: an object literal's __proto__: key (get-intrinsic, object-inspect, picomatch constants, qs parse/utils) was a silent own key; now refused C06b until PM

<!-- corpus-table:end -->
