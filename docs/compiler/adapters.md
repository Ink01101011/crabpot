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

Expected output: `41`. The consumer owns adapter correctness. See `src/host.rs` for every configuration key and `tests/host.rs` for executable examples including refusal of an undeclared global. CrabPot verifies declarations, not external behavioral equivalence, unless a row carries a proof: an `[[adapter]]` row may name `proof = "file.jsonl"` and `node = "26.13.0"`, and then `crabpot dict verify --config FILE` runs its cases on Node and on the compiled Python and stamps it, and a compile loads the row only with that stamp ([dictionary.md](dictionary.md) sections 4.1 and 5.4c; `tests/fixtures/host_dictionary/` is an example). Without a proof an adapter row loads as before. The same file may hold `[[meaning]]` rows of the dictionary's host layer, guarded (`when`) or `status = "refuse"`: since J105-GE1 they are selected at their sites like core rows ([dictionary.md](dictionary.md) 5.4c, 5.4d; `tests/fixtures/host_guards/`); an `op:` row is still refused at load.

## Host subclasses of the runtime's `Map` and `Set` (J105-HP1, CPR F2)

An adapter may subclass the runtime's `_JsMap` or `_JsSet` (both are `allow_interpreted_subclasses` for mypyc) to back a
JavaScript `Map` or `Set` with its own storage, and then skip the base `__init__`. The slots a subclass must know:

| class | slots | the subclass must set | crabpot sets itself |
|---|---|---|---|
| `_JsMap` | `_entries`, `_keys`, `_watch` | `_entries` (a `dict` from each key's `_js_key` tag to its value) and `_keys` (`None`, or a `dict` from tag to the key itself) | `_watch` |
| `_JsSet` | `_items`, `_watch` | `_items` (a `dict` from each item's `_js_key` tag to the item) | `_watch` |

`_watch` is the list of the "gone" sets of the live walks now running over the collection (`_js_live_walk`, which
`for ... of`, spread and `forEach` use): `delete` and `clear` tell each of them what they removed. It is `None` when no
walk runs. Every read of it tolerates a missing slot (`getattr(x, "_watch", None)`), so a subclass that skips
`__init__` needs no `_watch` line; the first walk sets it and the last one clears it. Do not read or write `_watch`
from adapter code, and a subclass must not give it another meaning. `tests/runtime_watch.rs` holds the case with
Node's answers.

`forEach` on a subclass of `_JsMap` or `_JsSet` (with or without the base `__init__`) answers as Node does on a subclass
of Map or Set: a map's callback gets `(value, key)`, a set's `(item, item)`, over the same live walk
(`tests/runtime_watch.rs`, J105-HPX).
