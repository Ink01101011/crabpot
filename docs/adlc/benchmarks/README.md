# F2 compiler benchmark handoff

These are two bounded, historical compiler tasks, not a report of an ADLC trial.
[tasks.json](tasks.json) freezes the requirements, allowed scope, budgets, baseline and
reference commits, existing corpus fixture hashes and Node answer hashes. The tasks
reuse B3's `Object.values` and ASCII `localeCompare` probes; no workflow imports are
needed. Both fixes already exist in history, so trials must isolate the implementation
checkout from later commits, solutions and these reference reports.

Editable implementation paths are verified against the historical baseline, where
lowering lives in `src/lower.rs` (there is no `src/lower/` directory). Each task
also permits one named new public Rust regression test under the existing `tests/`
directory. `protected_oracles` remain evaluator-owned: implementations cannot edit
the frozen source/answer fixtures, runner or manifest/evidence. The validation suite
checks historical Git object metadata offline and includes a missing-path negative
control.

The baseline is `12a5014c03b0f22a9174281b4cbbe2060d3fdc47`, the B3 plan-time
compiler. The reference is `7dbf6dd3034af30ce65d2098f374a17de9679b20`.
The evaluator runs this checkout's runner and frozen fixtures against each binary;
the old checkout does not need to contain the new runner. Use separate build directories
for different commits: Cargo can reuse a same-version binary if archived sources retain
old timestamps and share a target directory.

## Reproduce the public calibration

Requirements: Rust 1.100.1, Node v26.13.0, Python 3.11 or later and already available
locked Cargo dependencies. See the [pinned dependency guide](../../release/pinned-dependency.md)
for installation and offline caches. In clean, separate checkouts at each full SHA:

```sh
cargo build --locked --offline
```

Back in the checkout containing this runner, substitute the two absolute binary paths:

```sh
python3 scripts/adlc-benchmark/run.py --compiler /path/to/baseline/target/debug/crabpot \
  --compiler-source-sha 12a5014c03b0f22a9174281b4cbbe2060d3fdc47 --mode baseline
python3 scripts/adlc-benchmark/run.py --compiler /path/to/reference/target/debug/crabpot \
  --compiler-source-sha 7dbf6dd3034af30ce65d2098f374a17de9679b20 --mode reference
F2_COMPILER=/path/to/reference/target/debug/crabpot \
  python3 -m unittest discover -s tests/adlc_benchmark -v
```

Each run stages byte-identical public source fixtures into a fresh directory, verifies
their hashes, obtains an independent live Node answer and checks it against B3's frozen
answer, invokes the supplied compiler, then runs the generated Python. Nothing rewrites
the Node answers or implements the compiler's logic in the evaluator.

The report distinguishes `compile_refusal` (exit 1), `tool_error` (other compile
failure), `runtime_error`, `semantic_mismatch`, and `match`. Invalid source containing
`import(name)` must refuse with the diagnostic and leave no output. Exit 0 means the
mode's expectations passed; 1 means a measured failure; 2 means invalid setup, changed
fixtures, wrong Node, a timeout or an unusable tool. Keep invalid trials in the ledger,
with the setup failure and reason; never drop them to improve a score. The recorded
compiler commit is a declared build input, not inferred from the executable; the report
also hashes the actual executable.

Observed on macOS arm64, Rust 1.100.1, Node v26.13.0 and Python 3.12.13:

| Task | Baseline | Reference |
|---|---|---|
| B3-VALUES | compile refusal, `Object.values` | exact Node match |
| B3-COLLATION | compile refusal, `localeCompare` | exact Node match |
| dynamic-import invalid input | exit 1, no output | exit 1, no output |

[baseline.json](baseline.json) and [reference.json](reference.json) record binary,
manifest, emitted artifact and answer hashes. Compiler binary hashes are host/build
specific. These are public calibration records, not held-out results or release gate
evidence. The wrong-answer negative control runs a real successful compile and supplies
an incorrect Python answer; the evaluator must reject it as a semantic mismatch.

## Evaluator-only oracle protocol before F3

No hidden cases are shipped here. The public fixtures are available to implementation
agents and must never be described as held out. Before a trial, a separate evaluator
must:

1. Obtain F3 acceptance of these task IDs, budgets, base commits and oracle process
   ([ex-workflow #69](https://github.com/Ink01101011/ex-workflow/issues/69)).
2. Prepare additional cases independently, before seeing a candidate implementation;
   record Node answers, source hashes, evaluator version and custody in a separate,
   access-controlled evaluator store. Do not put them in the implementation checkout,
   brief, public Git history or agent context.
3. Give the implementer only the historical base, public requirements and scope. Do
   not expose the later compiler history, reference binary, evaluator store or solutions.
4. Freeze the candidate commit before evaluating. Run the same setup/oracle commands
   for every candidate, record every refusal and mismatch separately, and retain setup
   failures as invalid trials. The evaluator checks semantic edge cases and diagnostic
   variants as well as the public cases.
5. After the trial, release minimized compiler regressions as ordinary standalone
   Crabpot tests, without introducing workflow runtime dependencies.

These isolation and custody steps are requirements for the downstream trial operator,
not enforcement provided by this public checkout. F3 acceptance and evaluator-only
holdouts remain pending. Consequently #28 is not ready to close.
