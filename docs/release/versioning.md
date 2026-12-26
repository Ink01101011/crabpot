# Versioning and stability

crabpot, its npm packages and the `crabpot-runtime` package carry one version, read from `Cargo.toml`
(`tests/runtime_package.rs`, `tests/distribution/`).

## What 1.0.0 promises

- **The dictionary rows as gated.** A row marked verified has a proof recorded on Node v26.13.0, and `crabpot dict
  verify` runs every proof (`tests/dict_verify.rs`). Rows and failures on the release commit: 606 rows, 0 failed.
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
  review: 0 on the review's list of 38 programs (36 match, 2 stop loudly); eval-class code is compared with Node run with code generation from strings disallowed. The known limits in the subset document stay.
- A frozen language subset, command line or Rust API. Any release may accept more, refuse something it accepted
  before when its answer was wrong, or change the emitted Python.
- That modules compiled by one version work with the runtime of another: recompile all modules on every upgrade.
- Verified behaviour on platforms other than the one the gate ran on (macOS arm64), or a Node other than
  v26.13.0 as the reference.
- Python below 3.11.
- Ready-made binaries beyond the npm package's four: macOS and Linux with glibc, arm64 and x64. Elsewhere the compiler is
  built with `cargo install`; Windows is not tested.
