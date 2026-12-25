# Versioning and stability

crabpot and the `crabpot-runtime` package carry one version, read from `Cargo.toml` (`tests/runtime_package.rs`).

## What 1.0.0 promises

- **The dictionary rows as gated.** A row marked verified has a proof recorded on Node v26.13.0, and `crabpot dict
  verify` runs every proof (`tests/dict_verify.rs`). Rows and failures on the release commit: 605 rows, 0 failed.
- **The refusals as gated.** A refusal on the gate's corpus is in a named class with a reason
  ([refusal classes left](../compiler/subset.md#refusal-classes-left-for-100)); refusal lines outside a named class
  there: 0 as-is, 0 with the rename device.
- **The measured corpus result** on the release commit: frozen packages matching Node 11 of 16, silent mismatches
  0. It covers that corpus and those inputs, nothing wider.
- **One runtime per compiler.** In package mode a module stops at import when the installed runtime's version or
  checksum is not the one it was compiled with (`tests/runtime_package.rs`).

## What it does not promise

- That no program answers differently from Node. See
  [known limits](../compiler/subset.md#known-limits-documented-not-refused) and the cases still open after the last
  review: 4: `new Function(x)` throws before it reads `x.toString()`; the text of one `is not a function` error and of one `RangeError`; `eval` of a value that is no string (or of none) throws `EvalError`, Node answers the value.
- A frozen language subset, command line or Rust API. Any release may accept more, refuse something it accepted
  before when its answer was wrong, or change the emitted Python.
- That modules compiled by one version work with the runtime of another: recompile all modules on every upgrade.
- Verified behaviour on platforms other than the one the gate ran on (macOS arm64), or a Node other than
  v26.13.0 as the reference.
- Python below 3.11.
- Published binaries. Publishing is a separate step the owner takes.
