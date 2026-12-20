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

Every case cites where it comes from in `src` (`file:line` in the package's README or tests; the clones are the pinned
SHAs of each `SOURCE.toml`). A case whose expected value is not clear from the package's own documentation is left
out; crabpot's output is never the source of an expected value. Optional `doc` (the documented answer, in canonical
text), `doc_json` (the same as JSON, when the source does not say in which order an object's keys come), `doc_by_tz`
and `doc_throws` make Node's answer prove the case against that documentation (`doc-mismatch` otherwise).

**Canonical text** (one grammar, printed by `node_driver.mjs` and `py_driver.py`): `undefined null true false NaN
Infinity -Infinity -0 1.5 12n`; strings in double quotes with every UTF-16 unit outside 0x20-0x7e written `\uxxxx`
(so lone surrogates and astral characters are exact); `[a,b,<hole>]`; `{"k":v}` in key order; `Name{"k":v}` for a class
instance; `Map[[k,v]]`, `Set[v]`, `Date(iso)`, `RegExp("/x/g")`; `Error("Name","message")`; `<function>`;
`throw("Name","message")` for an exception. Python numbers print as JavaScript's `Number#toString`, so `1` and `1.0`
are the same answer. A shape the printer does not know prints `<unknown:Type>`, which never equals Node's text.
Both sides run with the same `FORCE_COLOR`, `TERM` and locale and without `NO_COLOR`.

**Verdicts.** `match`; `refused` (the package did not compile, Python was not run); `mismatch` (both ran and differ,
or the two Python hash seeds, 0 and 4242, differ: a silent mismatch); `node-error-only` and `python-error-only` (one
side threw); and the harness's own `no-golden`, `golden-stale` (Node no longer prints the recorded answer) and
`doc-mismatch`. Everything except `match` and `refused` fails the run (exit 1). At the base where nothing but the
self-test compiles, every other case is `refused`: expected.
