# Generic adapter contract

The compiler has no application-specific adapters. A project can compile modules together or declare an optional TOML host configuration giving a reason for every externally implemented function.

## Working example

[examples/adapter](../../examples/adapter/) contains a TypeScript module importing `twice`, its TypeScript reference, a hand-written equivalent Python adapter and a minimal `crabpot.toml`.

From the repository root:

```sh
mkdir -p generated
cargo run --locked -- examples/adapter/app.ts -o generated/app.py --config examples/adapter/crabpot.toml --runtime-module ._crabpot_runtime
cargo run --locked -- --emit-runtime generated/_crabpot_runtime.py
cargo run --locked -- --emit-adapters generated/_crabpot_adapters.py --config examples/adapter/crabpot.toml --runtime-module ._crabpot_runtime
python3 -c 'from generated.app import make; print(make(20))'
```

Expected output: `41`. The consumer owns adapter correctness. See `src/host.rs` for every configuration key and `tests/host.rs` for executable examples including refusal of an undeclared global. CrabPot verifies declarations, not external behavioral equivalence.
