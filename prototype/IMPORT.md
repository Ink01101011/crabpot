# Compiler prototype import

Upstream: [Ink01101011/bantamkit](https://github.com/Ink01101011/bantamkit), `release/1.0.0` commit [`7a760ea689482f8617cdd3a682abbf2ce8a418be`](https://github.com/Ink01101011/bantamkit/commit/7a760ea689482f8617cdd3a682abbf2ce8a418be).

- `tools/ts2py/` → `prototype/` (standalone Rust compiler, Python runtime and compiler fixtures).
- `tools/ts2py-bantamkit/` → `tools/ts2py-bantamkit/` (host adapters, configuration and integration fixtures). Its Cargo dependency path is adjusted to `../../prototype`.
- The original MIT notice is retained in `prototype/LICENSE`. The root CrabPot license remains unchanged.

The host crate expects the Bantamkit repository's `runtime-ts`, `runtime-py`, and other inputs; those are not part of this import. Its full integration tests are not a standalone CrabPot gate. No compiler semantics or package names are changed in this import.
