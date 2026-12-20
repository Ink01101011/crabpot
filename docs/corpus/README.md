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
